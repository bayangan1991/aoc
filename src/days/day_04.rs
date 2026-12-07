pub fn exec(input: &str) -> (String, String) {
    let part_1: usize = input.lines().map(substring_length).sum();

    let part_2 = substring_length(&input.lines().collect::<Vec<_>>().join(""));

    (part_1.to_string(), part_2.to_string())
}

fn substring_length(line: &str) -> usize {
    for length in 1..line.len() {
        let mut code = vec!['?'].repeat(length);
        let mut possible = true;

        for (index, ch) in line.chars().enumerate() {
            if ch == '?' {
                continue;
            }

            let pos = index % length;
            if code[pos] == '?' || code[pos] == ch {
                code[pos] = ch;
            } else {
                possible = false;
                break;
            }
        }

        if possible {
            return length;
        }
    }
    line.len()
}

#[cfg(test)]
mod tests {
    use crate::days::day_04::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("04_sample");
        let result = exec(&input);
        assert_eq!(result, ("16".to_string(), "29".to_string()));
    }
}
