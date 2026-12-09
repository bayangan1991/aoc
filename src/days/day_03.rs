use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;

pub fn exec(input: &str) -> (String, String) {
    let map = Grid::parse_with(input, |c| c == '#');
    let points: Vec<Vec2> = map.find_all(true).collect();
    let is_set = |x, y| map.get(&Vec2 { x, y }) == Some(true);

    let mut part_1 = 0;
    let mut part_2 = 0;

    for (i, &top) in points.iter().enumerate() {
        // next would be the following top right corner
        for &next in &points[i + 1..] {
            let diff_y = next.y - top.y;

            if diff_y == 0 {
                // Alligned square
                let side = next.x - top.x;
                if is_set(top.x, top.y + side) && is_set(next.x, next.y + side) {
                    part_1 += 1;
                }
            } else if diff_y > top.x {
                // Off grid. Skip
                break;
            } else if next.x > top.x {
                // Tilted square
                let diff_x = next.x - top.x;
                if is_set(top.x - diff_y, top.y + diff_x)
                    && is_set(next.x - diff_y, next.y + diff_x)
                {
                    part_2 += 1;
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
