use md5::{Digest, Md5};

pub fn exec(input: &str) -> (String, String) {
    let part_1 = find(input, 282749, |r| r[0] == 0 && r[1] == 0 && r[2] < 0x10);
    let part_2 = find(input, 9962624, |r| (r[0], r[1], r[2]) == (0, 0, 0));

    (part_1.to_string(), part_2.to_string())
}

fn find(key: &str, start: u64, done: impl Fn(&[u8]) -> bool) -> u64 {
    (start..)
        .find(|n| done(&Md5::digest(format!("{key}{n}"))))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2015::util::read_2015;

    #[test]
    fn example_1() {
        let input = read_2015("04_sample");
        let result = exec(&input);
        assert_eq!(result, ("609043".to_string(), "6742839".to_string()));
    }
}
