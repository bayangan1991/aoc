use std::collections::HashMap;

pub fn exec(input: &str) -> (String, String) {
    let instructions = input.lines().map(parse).collect::<Vec<_>>();

    let part_1 = apply_instructions(2026, &instructions);

    let part_2 = narrow_inf(2026, &instructions);

    (part_1.to_string(), part_2.to_string())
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

fn narrow_inf(target: i64, instructions: &[Instruction]) -> i64 {
    // Let's assume we can fit the correct numbers in an i64
    let mut ranges = HashMap::from([((i64::MIN, i64::MAX), 1)]);

    // For each instruction count what ranges survive
    for instruction in instructions {
        let mut new_ranges = HashMap::new();

        let mut maybes;
        for ((low, high), count) in &ranges {
            // Range splits if we have a condition
            if let Some((cond, op)) = instruction.condition {
                match cond {
                    '<' => {
                        maybes = vec![
                            (*low, *high.min(&(op - 1)), true),
                            (*low.max(&op), *high, false),
                        ]
                    }
                    _ => {
                        maybes = vec![
                            (*low.max(&(op + 1)), *high, true),
                            (*low, *high.min(&op), false),
                        ]
                    }
                }
            } else {
                maybes = vec![(*low, *high, true)]
            }

            for (min, max, passed) in maybes {
                if min > max {
                    continue;
                }

                let (min, max) = if passed {
                    if instruction.sub {
                        (
                            instruction.op.checked_sub(max).unwrap_or(i64::MIN),
                            instruction.op.checked_sub(min).unwrap_or(i64::MAX),
                        )
                    } else {
                        (
                            instruction.op.checked_add(min).unwrap_or(i64::MIN),
                            instruction.op.checked_add(max).unwrap_or(i64::MAX),
                        )
                    }
                } else {
                    (min, max)
                };

                *new_ranges.entry((min, max)).or_insert(0) += count;
            }
        }

        ranges = new_ranges;
    }

    // Sum how many times the final range finds the target
    ranges
        .iter()
        .map(|((low, high), count)| {
            if low <= &target && &target <= high {
                *count
            } else {
                0
            }
        })
        .sum()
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
        assert_eq!(result, ("3545".to_string(), "40".to_string()));
    }
}
