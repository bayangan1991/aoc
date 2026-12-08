use std::collections::HashMap;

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
    let (seed, start, length) = parse(input);

    let part_a = solve(&seed, start, length);
    let part_b = solve(&seed, 100000000000000 + start, length);

    (part_a, part_b)
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();
    let mut cache = HashMap::new();

    for i in start..(start + length) {
        password += &*get_character_at(i - 1, &seed, &mut cache).to_string();
    }

    password
}

fn get_character_at(index: usize, seed: &str, cache: &mut HashMap<usize, char>) -> char {
    if let Some(cached) = cache.get(&index) {
        *cached
    } else {
        let seed_len = seed.len();

        if index < seed_len {
            let found = seed.chars().nth(index).unwrap();
            cache.insert(index, seed.chars().nth(index).unwrap());
            found
        } else {
            let step = ((1 + 8 * (index - seed_len)).isqrt() - 1) / 2;
            let step_start = seed_len + (step * (step + 1)) / 2;
            let offset = index - step_start;
            let previous_index = (2 * step) - offset;

            get_character_at(previous_index, seed, cache)
        }
    }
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
        assert_eq!(result, ("dceacbed".to_string(), "edebcaac".to_string()));
    }
}
