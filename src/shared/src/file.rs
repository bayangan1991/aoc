use std::fs;

pub fn read_input(year: usize, name: &str) -> String {
    let filepath = format!("inputs/{}/{}", year, name);
    let err = format!("Unable to find '{filepath}'");
    fs::read_to_string(filepath).expect(&err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_input() {
        let input = read_input(2026, "sample");
        assert_eq!(input, "hello world!");
    }
}
