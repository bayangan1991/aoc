pub fn exec(input: &str) -> (usize, usize) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use crate::days::day_01::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("01_sample");
        let result = exec(&input);
        assert_eq!(result, (3, 6));
    }
}
