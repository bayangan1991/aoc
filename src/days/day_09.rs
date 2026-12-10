use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;
use std::collections::HashSet;

pub fn exec(input: &str) -> (String, String) {
    let mut grid = Grid::parse(&input);
    let total = grid.data.iter().flatten().filter(|&&c| c != '#').count();

    // Fill the grid with everything with only a single option
    propagate(&mut grid, total);
    let part_1 = value_grid(&grid).to_string();

    // Test each grid to see if the loop covers the grid - obstructions
    let part_2 = search(grid, total)
        .map(|solved| value_grid(&solved).to_string())
        .unwrap_or_default();

    (part_1, part_2)
}

fn search(mut grid: Grid<char>, total: usize) -> Option<Grid<char>> {
    if !propagate(&mut grid, total) {
        return None;
    }

    let Some(pos) = grid.find('.') else {
        return (loop_len(&grid, Vec2 { x: 0, y: 0 }) == Some(total)).then_some(grid);
    };

    for trace in possible_traces(&grid, &pos) {
        let mut guess = grid.clone();
        guess.data[pos.y][pos.x] = trace;

        if closes_early(&guess, pos, total) {
            continue;
        }
        if let Some(solved) = search(guess, total) {
            return Some(solved);
        }
    }

    None
}

fn propagate(grid: &mut Grid<char>, total: usize) -> bool {
    // For every '.' attempt to fill it with a single option
    loop {
        let mut changed = false;
        let unknowns = grid.find_all('.').collect::<Vec<_>>();
        for pos in unknowns.iter() {
            let options = possible_traces(grid, &pos);
            match options.len() {
                0 => return false,
                1 => {
                    grid.data[pos.y][pos.x] = *options.iter().next().unwrap();
                    if closes_early(grid, *pos, total) {
                        return false;
                    }
                    changed = true;
                }
                _ => {}
            }
        }
        if !changed {
            return true;
        }
    }
}

fn closes_early(grid: &Grid<char>, pos: Vec2, total: usize) -> bool {
    matches!(loop_len(grid, pos), Some(len) if len != total)
}

fn loop_len(grid: &Grid<char>, start: Vec2) -> Option<usize> {
    let size = grid.get_size();
    let mut pos = start;
    let mut facing = match grid.get(&start)? {
        '|' | 'L' | 'J' => 0,
        '-' | 'F' => 1,
        _ => 2,
    };
    let mut len = 0;
    loop {
        pos = step(pos, facing, size)?;
        len += 1;
        if pos == start {
            return Some(len);
        }
        let tile = grid.get(&pos)?;
        if tile == '.' {
            return None;
        }
        facing = turn(tile, facing)?;
    }
}

fn turn(trace: char, facing: usize) -> Option<usize> {
    // Figure out which way we turn based on what trace we are on
    match (trace, facing) {
        ('|', 0) | ('L', 3) | ('J', 1) => Some(0), // up
        ('-', 1) | ('F', 0) | ('L', 2) => Some(1), // right
        ('|', 2) | ('F', 3) | ('7', 1) => Some(2), // down
        ('-', 3) | ('7', 0) | ('J', 2) => Some(3), // left
        _ => None,
    }
}

fn step(pos: Vec2, facing: usize, size: Vec2) -> Option<Vec2> {
    // Figure out where to go based on where we are and what direction we are facing
    match facing {
        0 if pos.y > 0 => Some(Vec2 {
            x: pos.x,
            y: pos.y - 1,
        }),
        1 if pos.x + 1 < size.x => Some(Vec2 {
            x: pos.x + 1,
            y: pos.y,
        }),
        2 if pos.y + 1 < size.y => Some(Vec2 {
            x: pos.x,
            y: pos.y + 1,
        }),
        3 if pos.x > 0 => Some(Vec2 {
            x: pos.x - 1,
            y: pos.y,
        }),
        _ => None,
    }
}

fn possible_traces(grid: &Grid<char>, pos: &Vec2) -> HashSet<char> {
    let mut allowed = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
    let (up, right, down, left) = grid.neighbours(*pos);

    match up {
        None | Some('-') | Some('#') | Some('L') | Some('J') => {
            // Blocks
            allowed.remove(&'|');
            allowed.remove(&'L');
            allowed.remove(&'J');
        }
        Some('|') | Some('F') | Some('7') => {
            // Connects
            allowed.remove(&'-');
            allowed.remove(&'F');
            allowed.remove(&'7');
        }
        _ => {}
    }

    match down {
        None | Some('-') | Some('#') | Some('F') | Some('7') => {
            // Blocks
            allowed.remove(&'|');
            allowed.remove(&'F');
            allowed.remove(&'7');
        }
        Some('|') | Some('J') | Some('L') => {
            // Connects
            allowed.remove(&'-');
            allowed.remove(&'L');
            allowed.remove(&'J');
        }
        _ => {}
    }

    match right {
        None | Some('|') | Some('#') | Some('F') | Some('L') => {
            // Blocks
            allowed.remove(&'-');
            allowed.remove(&'F');
            allowed.remove(&'L');
        }
        Some('-') | Some('J') | Some('7') => {
            // Connects
            allowed.remove(&'|');
            allowed.remove(&'7');
            allowed.remove(&'J');
        }
        _ => {}
    }
    match left {
        None | Some('|') | Some('#') | Some('J') | Some('7') => {
            // Blocks
            allowed.remove(&'-');
            allowed.remove(&'7');
            allowed.remove(&'J');
        }
        Some('-') | Some('F') | Some('L') => {
            // Connects
            allowed.remove(&'|');
            allowed.remove(&'F');
            allowed.remove(&'L');
        }
        _ => {}
    }

    allowed
}

fn value_grid(grid: &Grid<char>) -> usize {
    let size = grid.get_size();

    let mut value = 0;

    for y in 0..size.x {
        for x in 0..size.y {
            let factor = 1 + y + (1000 * x);
            value += match grid.data[y][x] {
                '|' => 2 * factor,
                '-' => 3 * factor,
                'F' => 5 * factor,
                '7' => 7 * factor,
                'L' => 11 * factor,
                'J' => 13 * factor,
                _ => 0,
            }
        }
    }

    value
}

#[cfg(test)]
mod tests {
    use crate::days::day_09::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("09_sample");
        let result = exec(&input);
        assert_eq!(result, ("1853455".to_string(), "2663193".to_string()));
    }
}
