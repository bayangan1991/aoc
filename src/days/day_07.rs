use crate::utils::vector::Vec2;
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

    let part_b = solve_linear(&all_instructions, "X")
        .map(|p| format!("{},{}", p.x, p.y))
        .unwrap_or_default();

    (format!("{},{}", part_a.x, part_a.y), part_b)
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

const EPS: f64 = 1e-9; // Signal value ~0

fn solve_linear(lines: &[(String, Instruction)], target: &str) -> Option<Vec2<i64>> {
    // Create a column index lookup. ie (SHOVEL, 1), (X, 2), etc
    let mut columns: HashMap<&str, usize> = HashMap::new();
    for (name, instruction) in lines {
        let names = [
            Some(name.as_str()),
            instruction.other_a.as_deref(),
            instruction.other_b.as_deref(),
        ];
        for n in names.into_iter().flatten() {
            let next = columns.len();
            columns.entry(n).or_insert(next);
        }
    }

    // Create the matrix that stores each equation
    // [ 1  0  0 ... 10 20 ] A is at 10,20
    // [ 1  0 -1 ...  5 10 ] A is +5,+10 from C
    // [ 1 -1 -1 ...  0  0 ] A is between B and C
    let n = columns.len();
    let rhs_x = n;
    let rhs_y = n + 1;
    let mut matrix: Vec<Vec<f64>> = lines
        .iter()
        .map(|(name, instruction)| {
            let mut row = vec![0.0; n + 2];
            match instruction.instruction_type {
                InstructionType::POS => {
                    // FOO is at X,Y
                    // Add one to the pivot value of FOO
                    // Then set the rhs to the loc
                    let loc = instruction.loc.unwrap();
                    row[columns[name.as_str()]] += 1.0;
                    row[rhs_x] = loc.x as f64;
                    row[rhs_y] = loc.y as f64;
                }
                InstructionType::OFFSET => {
                    // FOO is X,Y from BAR
                    // Add one to the pivot of FOO
                    // Minus one to pivot of BAR
                    // Set the rhs to the offset between them
                    let offset = instruction.offset.unwrap();
                    row[columns[name.as_str()]] += 1.0;
                    row[columns[instruction.other_a.as_deref().unwrap()]] -= 1.0;
                    row[rhs_x] = offset.x as f64;
                    row[rhs_y] = offset.y as f64;
                }
                InstructionType::BETWEEN => {
                    // FOO is between BAR and BAZ
                    // We add 2 to FOO and subtract
                    // 1 from BAR and BAZ
                    // the rhs remains zero
                    row[columns[name.as_str()]] += 2.0;
                    row[columns[instruction.other_a.as_deref().unwrap()]] -= 1.0;
                    row[columns[instruction.other_b.as_deref().unwrap()]] -= 1.0;
                }
            };
            row
        })
        .collect();

    let mut pivot_row_for_column: Vec<Option<usize>> = vec![None; n];
    let mut next_row = 0;

    for col in 0..n {
        if next_row == matrix.len() {
            break; // Every row is already a pivot
        }

        // Step 1: Pick a pivot: start with the unused row with the biggest value in this column
        let Some(best) = (next_row..matrix.len())
            .filter(|&r| matrix[r][col].abs() > EPS)
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
        else {
            continue; // no row has this variable left; it's a free variable
        };

        // Step 2: Move it up into place.
        matrix.swap(next_row, best);

        // Step 3: Scale so the pivot is exactly 1.
        let pivot_value = matrix[next_row][col];
        for value in matrix[next_row].iter_mut() {
            *value /= pivot_value;
        }

        // Step 4: Clear this column from every other row
        let pivot_row = matrix[next_row].clone();
        for (r, row) in matrix.iter_mut().enumerate() {
            let factor = row[col];
            if r == next_row || factor.abs() <= EPS {
                continue;
            }
            for (value, p) in row.iter_mut().zip(&pivot_row) {
                *value -= factor * p;
            }
        }

        pivot_row_for_column[col] = Some(next_row);
        next_row += 1;
    }

    let col = *columns.get(target)?; // name doesn't exist -> None
    let row = &matrix[pivot_row_for_column[col]?]; // no pivot -> free -> None

    let depends_on_free = (0..n).any(|c| c != col && row[c].abs() > EPS);
    if depends_on_free {
        None
    } else {
        Some(Vec2 {
            x: row[rhs_x].round() as i64,
            y: row[rhs_y].round() as i64,
        })
    }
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
