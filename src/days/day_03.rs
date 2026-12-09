use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;

pub fn exec(input: &str) -> (String, String) {
    let map = Grid::parse_with(input, |c| c == '#');

    let size = map.get_size();

    let mut part_1 = 0;
    let mut part_2 = 0;

    for y in 0..size.y {
        for x in 0..size.x {
            if map.get(Vec2 { x, y }) == Some(true) {
                for diff_x in 1..size.x - x {
                    let top_right = map.get(Vec2 { x: x + diff_x, y });
                    let bottom_left = map.get(Vec2 { x, y: y + diff_x });
                    let bottom_right = map.get(Vec2 {
                        x: x + diff_x,
                        y: y + diff_x,
                    });

                    match (top_right, bottom_right, bottom_left) {
                        (Some(true), Some(true), Some(true)) => {
                            part_1 += 1;
                        }
                        _ => {}
                    }

                    for diff_y in 1..size.y - y {
                        if x as isize - diff_y as isize >= 0 {
                            let top_right = map.get(Vec2 {
                                x: x + diff_x,
                                y: y + diff_y,
                            });
                            let bottom_right = map.get(Vec2 {
                                x: x + diff_x - diff_y,
                                y: y + diff_y + diff_x,
                            });
                            let bottom_left = map.get(Vec2 {
                                x: x - diff_y,
                                y: y + diff_x,
                            });

                            match (top_right, bottom_right, bottom_left) {
                                (Some(true), Some(true), Some(true)) => {
                                    part_2 += 1;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    (part_1.to_string(), (part_1 + part_2).to_string())
}

#[cfg(test)]
mod tests {
    use crate::days::day_03::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("03_sample");
        let result = exec(&input);
        assert_eq!(result, ("0".to_string(), "6".to_string()));
    }
}
