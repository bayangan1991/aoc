use shared::vector::Vec2;
use std::collections::HashSet;

pub fn exec(input: &str) -> (String, String) {
    let mut normal_santa: Vec2<i32> = Vec2 { x: 0, y: 0 };
    let mut santa: Vec2<i32> = Vec2 { x: 0, y: 0 };
    let mut robosanta: Vec2<i32> = Vec2 { x: 0, y: 0 };
    let mut part_1_visits = HashSet::from([normal_santa]);
    let mut part_2_visits = HashSet::from([robosanta]);
    let mut robo = false;

    for d in input.chars() {
        normal_santa = match d {
            '^' => normal_santa.step(0),
            '>' => normal_santa.step(1),
            'v' => normal_santa.step(2),
            _ => normal_santa.step(3),
        }
        .unwrap();
        part_1_visits.insert(normal_santa);

        if robo {
            robosanta = match d {
                '^' => robosanta.step(0),
                '>' => robosanta.step(1),
                'v' => robosanta.step(2),
                _ => robosanta.step(3),
            }
            .unwrap();
            part_2_visits.insert(robosanta);
        } else {
            santa = match d {
                '^' => santa.step(0),
                '>' => santa.step(1),
                'v' => santa.step(2),
                _ => santa.step(3),
            }
            .unwrap();
            part_2_visits.insert(santa);
        }
        robo = !robo;
    }

    (
        part_1_visits.len().to_string(),
        part_2_visits.len().to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2015::util::read_2015;

    #[test]
    fn example_1() {
        let input = read_2015("03_sample");
        let result = exec(&input);
        assert_eq!(result, ("4".to_string(), "".to_string()));
    }
}
