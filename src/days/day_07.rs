use crate::utils::grid::Vec2;
use std::collections::HashMap;

#[derive(Debug, Copy, Clone)]
enum InstructionType {
    POS,
    OFFSET,
    BETWEEN,
}

#[derive(Clone)]
struct Instruction {
    instruction_type: InstructionType,
    loc: Option<Vec2>,
    offset: Option<Vec2<isize>>,
    other_a: Option<String>,
    other_b: Option<String>,
}

fn parse(input: &str) -> Vec<(String, Instruction)> {
    input
        .lines()
        .map(|line| {
            let mut instruction_type = InstructionType::POS;
            let mut loc = None;
            let mut offset = None;
            let mut other_a = None;
            let mut other_b = None;
            let (target, rest) = line.split_once(" is ").unwrap();

            if rest.starts_with("at") {
                let (_, pos) = rest.split_once("at ").unwrap();
                let (x, y) = pos.split_once(',').unwrap();
                loc = Some(Vec2 {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                });
            } else if rest.starts_with("between") {
                instruction_type = InstructionType::BETWEEN;
                let (_, points) = rest.split_once("between ").unwrap();
                let (a, b) = points.split_once(" and ").unwrap();
                other_a = Some(a.to_string());
                other_b = Some(b.to_string());
            } else {
                instruction_type = InstructionType::OFFSET;
                let (offset_str, a) = rest.split_once(" from ").unwrap();
                let offset_str = offset_str.to_string().replace("+", "");
                let (x, y) = offset_str.split_once(",").unwrap();

                offset = Some(Vec2 {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                });

                other_a = Some(a.to_string())
            };

            (
                target.to_string(),
                Instruction {
                    instruction_type,
                    loc,
                    offset,
                    other_a,
                    other_b,
                },
            )
        })
        .collect()
}

pub fn exec(input: &str) -> (String, String) {
    let all_instructions = parse(input);
    let instructions: HashMap<String, Instruction> = all_instructions.iter().cloned().collect();

    let mut locations = HashMap::<String, Vec2>::new();

    let part_a = solve(&mut locations, "SHOVEL", &instructions);

    //let part_b = solve(&mut locations, "X", &instructions);

    (format!("{},{}", part_a.x, part_a.y), "".to_string())
}

fn solve(
    locations: &mut HashMap<String, Vec2>,
    target: &str,
    instructions: &HashMap<String, Instruction>,
) -> Vec2 {
    let instruction = instructions.get(target).unwrap().clone();

    let loc = match instruction.instruction_type {
        InstructionType::POS => instruction.loc.unwrap(),
        InstructionType::OFFSET => {
            let other_a = instruction.other_a.unwrap().clone();
            let offset = instruction.offset.unwrap();

            let pos = if locations.contains_key(&other_a) {
                let other_pos = locations.get(&other_a).unwrap();

                Vec2 {
                    x: (other_pos.x as isize + offset.x) as usize,
                    y: (other_pos.y as isize + offset.y) as usize,
                }
            } else {
                let other_pos = solve(locations, &other_a, instructions);

                Vec2 {
                    x: (other_pos.x as isize + offset.x) as usize,
                    y: (other_pos.y as isize + offset.y) as usize,
                }
            };

            pos
        }
        InstructionType::BETWEEN => {
            let other_a = &instruction.other_a.unwrap().clone();
            let other_b = &instruction.other_b.unwrap().clone();

            let pos_a = if locations.contains_key(other_a) {
                *locations.get(other_a).unwrap()
            } else {
                solve(locations, &other_a, instructions)
            };
            let pos_b = if locations.contains_key(other_b) {
                *locations.get(other_b).unwrap()
            } else {
                solve(locations, other_b, instructions)
            };
            let min_y = pos_a.y.min(pos_b.y);
            let max_y = pos_a.y.max(pos_b.y);
            let min_x = pos_a.x.min(pos_b.x);
            let max_x = pos_a.x.max(pos_b.x);

            Vec2 {
                x: min_x + ((max_x - min_x) / 2),
                y: min_y + ((max_y - min_y) / 2),
            }
        }
    };

    locations.insert(target.parse().unwrap(), loc);

    loc
}

#[cfg(test)]
mod tests {
    use crate::days::day_07::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("07_sample");
        let result = exec(&input);
        assert_eq!(result, ("10185,13797".to_string(), "".to_string()));
    }
}
