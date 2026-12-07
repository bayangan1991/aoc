use itertools::Itertools;
use std::collections::HashMap;

const OPERATIONS: [fn(usize) -> usize; 9] = [
    |x| x / 10,          // bksp
    |x| x * 10 + 9,      // 9
    as_oct,              // oct
    |x| x * 6,           // *6
    |x| x * 10 + 8,      // 8
    |x| x / 2,           // /2
    |x| x * 7,           // *7
    |x| sub_ab(x, 1, 9), // 1->9
    |x| sub_ab(x, 0, 5), // 0->5
];

pub fn exec(_input: &str) -> (String, String) {
    let base: Vec<usize> = vec![0, 1, 2, 3, 4, 5, 6, 7, 8];

    let mut combinations: Vec<Vec<usize>> = vec![];
    for i in 1..=3 {
        combinations.extend(base.repeat(i).into_iter().permutations(i));
    }

    let part_1: usize = combinations
        .iter()
        .map(|combination| {
            let mut result = 0;
            for i in combination {
                result = OPERATIONS[*i](result);
            }

            result
        })
        .unique()
        .sum();

    let mut part_2: HashMap<(usize, usize), usize> = HashMap::from([((0, 0), 0)]);

    while let Some(new_numbers) = try_add_numbers(&part_2) {
        part_2.extend(new_numbers.into_iter());
    }

    (
        part_1.to_string(),
        part_2.values().unique().sum::<usize>().to_string(),
    )
}

fn try_add_numbers(
    current: &HashMap<(usize, usize), usize>,
) -> Option<HashMap<(usize, usize), usize>> {
    let mut new = HashMap::new();

    for (_, value) in current.iter() {
        for i in 0..9usize {
            let key = (*value, i);
            if !current.contains_key(&key) {
                let result = OPERATIONS[i](*value);

                if result < 10000 {
                    new.insert(key, result);
                }
            }
        }
    }

    if new.is_empty() { None } else { Some(new) }
}

fn sub_ab(x: usize, a: usize, b: usize) -> usize {
    as_base_vec(x, 10)
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let size = 10usize.pow(i as u32);
            if *x == size * a { size * b } else { *x }
        })
        .sum()
}

fn as_base_vec(x: usize, base: usize) -> Vec<usize> {
    let mut x = x;
    let mut i = 0;
    let mut oct = vec![0].repeat(20);

    while x != 0 {
        oct[i] = x % base;
        x /= base;
        i += 1;
    }

    oct[0..i.max(1)]
        .iter()
        .enumerate()
        .map(|(i, &x)| (10usize.pow(i as u32)) * x)
        .collect()
}

fn as_oct(x: usize) -> usize {
    as_base_vec(x, 8).iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::days::day_05::{as_oct, exec, sub_ab};
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("05_sample");
        let result = exec(&input);
        assert_eq!(result, ("27059".to_string(), "41879145".to_string()));
    }

    #[test]
    fn test_oct() {
        assert_eq!(as_oct(8), 10);
        assert_eq!(as_oct(16), 20);
        assert_eq!(as_oct(10), 12);
        assert_eq!(as_oct(33), 41);
        assert_eq!(as_oct(123), 173);
        assert_eq!(as_oct(173), 255);
    }

    #[test]
    fn test_sub_ab() {
        assert_eq!(sub_ab(0, 0, 5), 5);
        assert_eq!(sub_ab(5, 0, 2), 5);
        assert_eq!(sub_ab(50, 0, 2), 52);
        assert_eq!(sub_ab(1201, 0, 2), 1221);
        assert_eq!(sub_ab(1201, 1, 5), 5205);
        assert_eq!(sub_ab(101, 1, 8), 808);
        assert_eq!(sub_ab(0, 0, 8), 8);
    }
}
