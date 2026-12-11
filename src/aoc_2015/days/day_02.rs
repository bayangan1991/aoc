use itertools::Itertools;

pub fn exec(input: &str) -> (String, String) {
    let boxes = input
        .lines()
        .map(|l| {
            let (l, w, h) = l
                .split('x')
                .map(|c| c.parse().unwrap())
                .collect_tuple()
                .unwrap();

            Box { l, w, h }
        })
        .collect::<Vec<_>>();

    let part_1 = &boxes.iter().map(|b| b.area()).sum::<usize>();

    let part_2 = &boxes.iter().map(|b| b.ribbon_length()).sum::<usize>();

    (part_1.to_string(), part_2.to_string())
}

struct Box {
    l: usize,
    w: usize,
    h: usize,
}

impl Box {
    fn area(&self) -> usize {
        let (l, w, h) = (self.l, self.w, self.h);
        let sides = [l * w, w * h, h * l];
        (2 * sides.iter().sum::<usize>()) + sides.iter().min().unwrap()
    }

    fn ribbon_length(&self) -> usize {
        let mut sides = [self.l, self.w, self.h];
        sides.sort_unstable();

        (2 * (sides[0] + sides[1])) + sides.iter().product::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc_2015::util::read_2015;

    #[test]
    fn example_1() {
        let input = read_2015("02_sample");
        let result = exec(&input);
        assert_eq!(result, ("58".to_string(), "34".to_string()));
    }
}
