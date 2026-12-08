fn parse(input: &str) -> (String, usize, usize) {
    let mut seed: String = String::new();
    let mut start: usize = 0;
    let mut length: usize = 0;

    for (i, line) in input.lines().enumerate() {
        let (_, part) = line.split_once(": ").unwrap();
        if i == 0 {
            seed = part.to_string();
        } else if i == 1 {
            start = part.parse::<usize>().unwrap();
        } else {
            length = part.parse::<usize>().unwrap();
        }
    }

    (seed, start, length)
}

pub fn exec(input: &str) -> (String, String) {
    let (mut seed, start, length) = parse(input);

    let mut n = 0;
    while seed.len() < start + length {
        let substr = seed[n..n * 2 + 1].chars().rev().collect::<String>();
        seed += &substr;
        n += 1;
    }

    let part_a = &seed[start - 1..start + length - 1];

    (part_a.to_string(), "".to_string())
}

#[cfg(test)]
mod tests {
    use crate::days::day_08::{exec, parse};
    use crate::utils::file::read_input;

    #[test]
    fn test_parse() {
        let input = read_input("08_sample");
        let result = parse(&input);
        assert_eq!(result, ("abcde".to_string(), 60, 8));
    }

    #[test]
    fn example_1() {
        let input = read_input("08_sample");
        let result = exec(&input);
        assert_eq!(result, ("dceacbed".to_string(), "".to_string()));
    }
}
