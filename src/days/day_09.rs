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
                if grid.get(Vec2 { x, y }) != Some('.') {
                    continue;
                }
                if let Some(new) = {
                    let (up, right, down, left) = grid.neighbours(Vec2 { x, y });
                    let mut allowed = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);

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

    println!("After:\n{}\n", grid);

    (value_grid(&grid).to_string(), "".to_string())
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
        assert_eq!(result, ("1853455".to_string(), "".to_string()));
    }
}
