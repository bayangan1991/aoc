const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn exec(input: &str) -> (String, String) {
    let mut input = input
        .chars()
        .map(|c| ORDER.iter().position(|&c2| c == c2).unwrap())
        .collect::<Vec<_>>();

    let part_1 = solve(&input);

    input.sort();

    let zeros = input
        .iter()
        .map(|c| if c == &0 { 1 } else { 0 })
        .sum::<usize>();

    input = input[zeros..].to_vec();

    input.reverse();

    let part_2 = solve(&input) + (6 * zeros);

    (part_1.to_string(), part_2.to_string())
}

fn solve(input: &Vec<usize>) -> usize {
    let mut result = 0;
    let mut pos: usize = 0;

    for &inst in input {
        if inst == pos {
            result += 6;
        } else {
            let dist = match pos < inst {
                true => inst - pos,
                false => (6 + inst - pos) % 6,
            };
            result += dist;
            pos = inst;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::days::day_02::exec;

    #[test]
    fn example_1() {
        let input = String::from("obbvb");
        let result = exec(&input);
        assert_eq!(result.0, "16".to_string());
    }
    #[test]
    fn example_2() {
        let input = String::from("roygbv");
        let result = exec(&input);
        assert_eq!(result.0, "11".to_string());
    }
    #[test]
    fn example_3() {
        let input = String::from("vbgyor");
        let result = exec(&input);
        assert_eq!(result.0, "30".to_string());
    }
    #[test]
    fn example_4() {
        let input = String::from("vvvvvv");
        let result = exec(&input);
        assert_eq!(result.0, "35".to_string());
    }
    #[test]
    fn example_5() {
        let input = String::from("vrvbvg");
        let result = exec(&input);
        assert_eq!(result.1, "33".to_string());
    }
    #[test]
    fn example_6() {
        let input = String::from("groovyyoyo");
        let result = exec(&input);
        assert_eq!(result.1, "55".to_string());
    }
    #[test]
    fn example_7() {
        let input = String::from("roygbvroygbvroygbv");
        let result = exec(&input);
        assert_eq!(result.1, "103".to_string());
    }
}
