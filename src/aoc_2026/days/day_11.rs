pub fn exec(input: &str) -> (String, String) {
    let instructions = input.lines().map(parse).collect::<Vec<_>>();

    let part_1 = apply_instructions(2026, &instructions);

    (part_1.to_string(), "".to_string())
}

fn apply_instructions(start: i64, instructions: &[Instruction]) -> i64 {
    let mut result = start;

    for instruction in instructions {
        if let Some((condition, comp)) = instruction.condition {
            match condition {
                '<' => {
                    if !(result < comp) {
                        continue;
                    }
                }
                _ => {
                    if !(result > comp) {
                        continue;
                    }
                }
            };
        }
        if instruction.sub {
            result = instruction.op - result
        } else {
            result += instruction.op
        }
    }

    result
}

struct Instruction {
    sub: bool,
    op: i64,
    condition: Option<(char, i64)>,
}

fn parse_op(op: &str) -> (bool, i64) {
    let split_char = if op.contains('+') { '+' } else { '-' };
    let split = format!(" {} ", split_char);
    let (left, right) = op.split_once(&split).unwrap();

    if left == "acc" {
        (false, right.parse::<i64>().unwrap())
    } else {
        (true, left.parse::<i64>().unwrap())
    }
}

fn parse(line: &str) -> Instruction {
    let (_, right) = line.split_once(" = ").unwrap();
    let line = right.split_once(" if ");

    if let Some((op, cond)) = line {
        let (sub, op) = parse_op(op);

        let cond = cond.split(' ').collect::<Vec<&str>>();
        let condition_char = cond[1].chars().next().unwrap();

        Instruction {
            sub,
            op,
            condition: Some((condition_char, cond[2].parse::<i64>().unwrap())),
        }
    } else {
        let (sub, op) = parse_op(right);
        Instruction {
            sub,
            op,
            condition: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2026::util::read_2026;

    #[test]
    fn example_1() {
        let input = read_2026("11_sample");
        let result = exec(&input);
        assert_eq!(result, ("3545".to_string(), "".to_string()));
    }
}
