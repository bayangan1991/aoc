use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

pub fn exec(input: &str) -> (String, String) {
    let regions = input
        .split("\n\n")
        .map(|region| Grid::parse(region))
        .collect::<Vec<_>>();

    let part_1: usize = regions
        .iter()
        .map(|grid| {
            let robots = grid.find_all('@').collect::<Vec<_>>();
            let shelters = grid.find_all('S').collect::<Vec<_>>();

            robots
                .iter()
                .flat_map(|robot| {
                    shelters
                        .iter()
                        .filter_map(|shelter| {
                            grid.a_star(*robot, *shelter, &['#'])
                                .and_then(|p| Some(p.len() - 1))
                        })
                        .min()
                })
                .sum::<usize>()
        })
        .product();

    let part_2: usize = regions
        .iter()
        .map(|region| {
            let mazes = region
                .find_all('@')
                .map(|s| Maze::new(region, s))
                .collect::<Vec<_>>();

            a_star(&mazes).expect("No path to shelters")
        })
        .product();

    (part_1.to_string(), part_2.to_string())
}

struct Maze {
    next: [Vec<usize>; 4],
    prev: [Vec<Vec<usize>>; 4],
    start: usize,
    shelter: usize,
}

impl Maze {
    fn new(grid: &Grid<char>, start: Vec2) -> Self {
        let mut cells = vec![start];
        let mut index = HashMap::from([(start, 0)]);
        let mut i = 0;
        while i < cells.len() {
            let here = cells[i];
            for dir in 0..4 {
                if let Some(n) = &here.step(dir)
                    && grid.get(&n).is_some_and(|c| c != '#')
                    && !index.contains_key(&n)
                {
                    index.insert(*n, cells.len());
                    cells.push(*n);
                }
            }
            i += 1;
        }

        let next: [Vec<usize>; 4] = std::array::from_fn(|dir| {
            (0..cells.len())
                .map(|c| {
                    cells[c]
                        .step(dir)
                        .and_then(|n| index.get(&n).copied())
                        .unwrap_or(c)
                })
                .collect()
        });

        let mut prev = std::array::from_fn(|_| vec![Vec::new(); cells.len()]);
        for dir in 0..4 {
            for c in 0..cells.len() {
                prev[dir][next[dir][c]].push(c);
            }
        }

        let shelter = cells
            .iter()
            .position(|&p| grid.get(&p) == Some('S'))
            .expect("Should be present");

        Maze {
            next,
            prev,
            start: 0,
            shelter,
        }
    }

    fn len(&self) -> usize {
        self.next[0].len()
    }
}

fn apply(mazes: &[Maze], state: &[usize], dir: usize) -> Vec<usize> {
    mazes
        .iter()
        .zip(state)
        .map(|(maze, &cell)| maze.next[dir][cell])
        .collect()
}

struct PairTable {
    i: usize,
    j: usize,
    width: usize,
    dist: Vec<Option<u32>>,
}

impl PairTable {
    fn new(mazes: &[Maze], i: usize, j: usize) -> Self {
        let (mi, mj) = (&mazes[i], &mazes[j]);
        let width = mj.len();
        let mut dist = vec![None; mi.len() * width];

        let goal = (mi.shelter, mj.shelter);
        dist[goal.0 * width + goal.1] = Some(0);
        let mut queue = VecDeque::from([goal]);

        while let Some((a, b)) = queue.pop_front() {
            let d = dist[a * width + b].unwrap();
            for dir in 0..4 {
                for &pa in &mi.prev[dir][a] {
                    for &pb in &mj.prev[dir][b] {
                        let slot = &mut dist[pa * width + pb];
                        if slot.is_none() {
                            *slot = Some(d + 1);
                            queue.push_back((pa, pb));
                        }
                    }
                }
            }
        }

        PairTable { i, j, width, dist }
    }

    fn lookup(&self, state: &[usize]) -> Option<u32> {
        self.dist[state[self.i] * self.width + state[self.j]]
    }
}

fn heuristic(pairs: &[PairTable], state: &[usize]) -> Option<usize> {
    let mut best = 0;
    for pair in pairs {
        best = best.max(pair.lookup(state)?);
    }

    Some(best as usize)
}

fn a_star(mazes: &[Maze]) -> Option<usize> {
    let pairs = (0..mazes.len())
        .array_combinations()
        .map(|[i, j]| PairTable::new(mazes, i, j))
        .collect::<Vec<_>>();

    let start = mazes.iter().map(|maze| maze.start).collect::<Vec<_>>();
    let goal = mazes.iter().map(|maze| maze.shelter).collect::<Vec<_>>();

    let mut best_g = HashMap::from([(start.clone(), 0)]);
    let mut open = BinaryHeap::new();
    open.push(Reverse((heuristic(&pairs, &start)?, 0, start)));

    while let Some(Reverse((_, g, state))) = open.pop() {
        if g > best_g[&state] {
            continue;
        }
        if state == goal {
            return Some(g);
        }
        for dir in 0..4 {
            let next = apply(mazes, &state, dir);
            let Some(h) = heuristic(&pairs, &next) else {
                continue;
            };
            if best_g.get(&next).is_none_or(|&old| g + 1 < old) {
                best_g.insert(next.clone(), g + 1);
                open.push(Reverse((g + 1 + h, g + 1, next)));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use crate::days::day_10::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("10_sample");
        let result = exec(&input);
        assert_eq!(result, ("48384".to_string(), "11424".to_string()));
    }
}
