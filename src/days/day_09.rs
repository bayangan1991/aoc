use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;
use std::collections::HashSet;

pub fn exec(input: &str) -> (String, String) {
    let mut grid = Grid::parse(&input);
    let size = grid.get_size();

    println!("Before:\n{}\n", grid);

    loop {
        let mut changes = 0;
        for y in 0..size.y {
            for x in 0..size.x {
                if grid.get(&Vec2 { x, y }) != Some('.') {
                    continue;
                }
                if let Some(new) = {
                    let allowed = possible(&grid, &Vec2 { x, y });

                    if allowed.len() == 1 {
                        allowed.iter().next().cloned()
                    } else {
                        None
                    }
                } {
                    grid.data[y][x] = new;
                    changes += 1
                }
            }
        }
        if changes == 0 {
            break;
        }
    }

    let part_1 = value_grid(&grid).to_string();

    println!("After:\n{}\n", grid);

    let part_2 = if let Some(result) = solve(
        &grid,
        &Vec2 { x: 0, y: 0 },
        &Vec2 { x: 1, y: 0 },
        1,
        &HashSet::new(),
        0,
    ) {
        for (pos, c) in result {
            grid.data[pos.y][pos.x] = c
        }

        println!("Final:\n{}\n", grid);

        value_grid(&grid).to_string()
    } else {
        "".to_string()
    };

    (part_1, part_2)
}

fn solve(
    grid: &Grid<char>,
    pos: &Vec2,
    next: &Vec2,
    facing: usize,
    seen: &HashSet<Vec2>,
    depth: usize,
) -> Option<Vec<(Vec2, char)>> {
    let mut seen = seen.clone();
    let mut current = pos.clone();
    let mut next = next.clone();
    let mut facing = facing;
    seen.insert(*pos);

    loop {
        let next_trace = grid.get(&next).unwrap();
        if next_trace != '.' {
            current = next;
        } else {
            break;
        }
        if next == (Vec2 { x: 0, y: 0 }) {
            return if grid.find_all('.').count() == 0 {
                Some(Vec::new())
            } else {
                None
            };
        } else if seen.contains(&next) {
            return None;
        }
        seen.insert(current.clone());
        // Which way we leave the tile we just stepped onto, given which way we were moving.
        facing = match (next_trace, facing) {
            ('|', 0) | ('L', 3) | ('J', 1) => 0, // up
            ('-', 1) | ('F', 0) | ('L', 2) => 1, // right
            ('|', 2) | ('F', 3) | ('7', 1) => 2, // down
            ('-', 3) | ('7', 0) | ('J', 2) => 3, // left
            _ => return None,
        };
        next = match facing {
            0 => current - Vec2 { x: 0, y: 1 },
            1 => current + Vec2 { x: 1, y: 0 },
            2 => current + Vec2 { x: 0, y: 1 },
            _ => current - Vec2 { x: 1, y: 0 },
        };
    }

    let maybes = possible(&grid, &next);
    if maybes.len() == 0 {
        return None;
    }
    for maybe in maybes {
        let mut new_grid = grid.clone();
        new_grid.data[next.y][next.x] = maybe;
        if let Some(mut path) = solve(&new_grid, &current, &next, facing, &seen, depth + 1) {
            path.push((next, maybe));
            return Some(path);
        }
    }

    None
}

fn possible(grid: &Grid<char>, pos: &Vec2) -> HashSet<char> {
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
