const LIMIT: usize = 10_000;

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
    let mut level = vec![0];
    let mut part_1_values = Vec::new();
    for _ in 0..3 {
        level = level
            .iter()
            .flat_map(|&x| OPERATIONS.map(|op| op(x)))
            .collect();
        level.sort_unstable();
        level.dedup();
        part_1_values.extend_from_slice(&level);
    }
    part_1_values.sort_unstable();
    part_1_values.dedup();
    let part_1: usize = part_1_values.iter().sum();

    let mut seen = vec![false; LIMIT];
    seen[0] = true;
    let mut stack = vec![0];
    let mut part_2 = 0;
    while let Some(x) = stack.pop() {
        part_2 += x;
        for op in OPERATIONS {
            let y = op(x);
            if y < LIMIT && !seen[y] {
                seen[y] = true;
                stack.push(y);
            }
        }
    }

    (part_1.to_string(), part_2.to_string())
}

fn sub_ab(mut x: usize, a: usize, b: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    loop {
        let digit = x % 10;
        result += if digit == a { b } else { digit } * place;
        x /= 10;
        place *= 10;
        if x == 0 {
            return result;
        }
    }
}

fn as_oct(mut x: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while x != 0 {
        result += (x % 8) * place;
        x /= 8;
        place *= 10;
    }
    result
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
