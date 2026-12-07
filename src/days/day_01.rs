use std::collections::HashMap;

pub fn exec(input: &str) -> (String, String) {
    let items = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());

    let mut item_count = HashMap::new();

    for i in items {
        item_count.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut items = item_count.iter().map(|(&x, &y)| (y, x)).collect::<Vec<_>>();
    items.sort();

    let count = items.len();

    let part_1 = items[count - 1].1 * items[count - 2].1 * items[count - 3].1;
    let part_2 = items[0].1 * items[1].1 * items[2].1;

    (part_1.to_string(), part_2.to_string())
}

#[cfg(test)]
mod tests {
    use crate::days::day_01::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("01_sample");
        let result = exec(&input);
        assert_eq!(result, ("186276".to_string(), "193050".to_string()));
    }
}
