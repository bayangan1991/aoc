use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;

pub fn exec(input: &str) -> (String, String) {
    let mut grid = Grid::parse(&input);
    let total = grid.data.iter().flatten().filter(|&&c| c != '#').count();

    // Fill the grid with everything with only a single option
    let unknowns = grid.find_all('.').collect();
    propagate(&mut grid, total, unknowns, &mut Vec::new());
    let part_1 = value_grid(&grid).to_string();

    // Test each grid to see if the loop covers the grid - obstructions
    let part_2 = if search(&mut grid, total, 0) {
        value_grid(&grid).to_string()
    } else {
        String::new()
    };

    (part_1, part_2)
}

/// Fills `grid` in place. Returns true (grid solved) or false (grid unchanged).
fn search(grid: &mut Grid<char>, total: usize, from: usize) -> bool {
    // Everything before `from` is already filled in, so don't rescan it.
    let width = grid.get_size().x;
    let cells = width * grid.get_size().y;
    let Some(pos) = (from..cells)
        .map(|i| Vec2 {
            x: i % width,
            y: i / width,
        })
        .find(|pos| grid.get(pos) == Some('.'))
    else {
        return loop_len(grid, Vec2 { x: 0, y: 0 }) == Some(total);
    };

    for trace in possible_traces(grid, &pos) {
        // Remember every cell this guess fills, so we can undo it if it fails.
        let mut placed = vec![pos];
        grid.data[pos.y][pos.x] = trace;

        let todo = neighbours(pos, grid.get_size());
        if !closes_early(grid, pos, total)
            && propagate(grid, total, todo, &mut placed)
            && search(grid, total, pos.y * width + pos.x)
        {
            return true;
        }

        // Undo
        for p in placed {
            grid.data[p.y][p.x] = '.';
        }
    }

    false
}

fn propagate(
    grid: &mut Grid<char>,
    total: usize,
    mut todo: Vec<Vec2>,
    placed: &mut Vec<Vec2>,
) -> bool {
    // `todo` holds cells that might have become decidable
    while let Some(pos) = todo.pop() {
        if grid.get(&pos) != Some('.') {
            continue;
        }
        let mut options = possible_traces(grid, &pos);
        match (options.next(), options.next()) {
            (None, _) => return false,
            (Some(trace), None) => {
                grid.data[pos.y][pos.x] = trace;
                placed.push(pos);
                if closes_early(grid, pos, total) {
                    return false;
                }
                // Placing a tile only changes what its 4 neighbours can be
                todo.extend(neighbours(pos, grid.get_size()));
            }
            _ => {}
        }
    }
    true
}

fn neighbours(pos: Vec2, size: Vec2) -> Vec<Vec2> {
    (0..4)
        .filter_map(|facing| step(pos, facing, size))
        .collect()
}

fn closes_early(grid: &Grid<char>, pos: Vec2, total: usize) -> bool {
    // A tile can only close a loop if *both* of its ends are already joined to something.
    // If either end faces a '.', skip the (potentially very long) walk.
    let (up, right, down, left) = grid.neighbours(pos);
    let sides = sides(grid.get(&pos).unwrap());
    for (neighbour, side) in [(up, UP), (right, RIGHT), (down, DOWN), (left, LEFT)] {
        if sides & side != 0 && neighbour == Some('.') {
            return false;
        }
    }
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

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

/// Which sides of the cell a trace connects to.
fn sides(trace: char) -> u8 {
    match trace {
        '|' => UP | DOWN,
        '-' => LEFT | RIGHT,
        'F' => RIGHT | DOWN,
        '7' => LEFT | DOWN,
        'L' => UP | RIGHT,
        'J' => UP | LEFT,
        _ => 0, // '#', '.'
    }
}

fn possible_traces(grid: &Grid<char>, pos: &Vec2) -> impl Iterator<Item = char> + use<> {
    let (up, right, down, left) = grid.neighbours(*pos);
    let mut must = 0; // sides we have to connect on
    let mut cant = 0; // sides we must not connect on

    for (neighbour, side, back) in [
        (up, UP, DOWN),
        (right, RIGHT, LEFT),
        (down, DOWN, UP),
        (left, LEFT, RIGHT),
    ] {
        match neighbour {
            Some('.') => {}                                  // unknown: no constraint yet
            Some(t) if sides(t) & back != 0 => must |= side, // it points at us
            _ => cant |= side,                               // edge, '#', or facing away
        }
    }

    ['|', '-', 'F', '7', 'L', 'J']
        .into_iter()
        .filter(move |&t| sides(t) & must == must && sides(t) & cant == 0)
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
