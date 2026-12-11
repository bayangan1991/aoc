pub fn exec(input: &str) -> (String, String) {
    let mut part_1 = 0;
    let mut part_2 = 0;

    for (i, c) in input.chars().enumerate() {
        part_1 += match c {
            '(' => 1,
            _ => -1,
        };
        if part_2 == 0 && part_1 == -1 {
            part_2 = i + 1;
        }
    }

    (part_1.to_string(), part_2.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2015::util::read_2015;

    #[test]
    fn example_1() {
        let input = read_2015("01_sample");
        let result = exec(&input);
        assert_eq!(result, ("-3".to_string(), "1".to_string()));
    }
}
