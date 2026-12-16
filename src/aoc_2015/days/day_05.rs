use itertools::Itertools;
use std::collections::HashMap;

const NAUGHTY: [&str; 4] = ["ab", "cd", "pq", "xy"];
const NICE: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

pub fn exec(input: &str) -> (String, String) {
    let doubles = "abcdefghijklmnopqrstuvwxyz"
        .chars()
        .map(|c| format!("{c}{c}"))
        .collect_array::<26>()
        .unwrap();

    let part_1 = input
        .lines()
        .map(|l| {
            if NAUGHTY.iter().any(|n| l.contains(n)) {
                0
            } else if doubles.iter().any(|d| l.contains(d)) {
                let counts = l.chars().counts();
                let nice_count: usize = NICE.iter().map(|n| counts.get(n).unwrap_or(&0)).sum();
                if nice_count >= 3 { 1 } else { 0 }
            } else {
                0
            }
        })
        .sum::<usize>();

    let part_2 = input
        .lines()
        .map(|l| {
            let l = l.chars().collect_vec();
            let mut found_skip = false;
            let mut first_seen = HashMap::new();
            let mut found_pair = false;

            for start in 0..l.len() - 1 {
                if start + 2 < l.len() && l[start] == l[start + 2] {
                    found_skip = true;
                }
                let first = *first_seen.entry((l[start], l[start + 1])).or_insert(start);
                if start - first >= 2 {
                    found_pair = true;
                }
            }

            if found_skip && found_pair { 1 } else { 0 }
        })
        .sum::<usize>();

    (part_1.to_string(), part_2.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2015::util::read_2015;

    #[test]
    fn example_1() {
        let input = read_2015("05_sample");
        let result = exec(&input);
        assert_eq!(result, ("2".to_string(), "2".to_string()));
    }
}
