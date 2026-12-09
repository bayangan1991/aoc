use crate::utils::grid::Grid;
use crate::utils::vector::Vec2;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub fn exec(input: &str) -> (String, String) {
    let map: HashSet<(usize, usize)> = input
        .lines()
        .flat_map(|line| {
            let (from, tos) = line.split_once('-').unwrap();
            let from = from.parse::<usize>().unwrap();
            tos.split(',').map(move |x| {
                let x = x.parse::<usize>().unwrap();
                (from, x)
            })
        })
        .collect();

    let mut grid = create_grid(&map);

    let size = grid.get_size();

    let part_1 = grid
        .get(Vec2 {
            x: size.x / 2,
            y: size.y / 2,
        })
        .unwrap();

    let part_2 = if size.x == 3 {
        part_2_sample(&mut grid)
    } else {
        part_2_real(&mut grid)
    };

    (part_1.to_string(), format!("{},{}", part_2.x, part_2.y))
}

fn part_2_sample(grid: &mut Grid<usize>) -> Vec2 {
    find_part_2(
        grid,
        Vec2 { x: 11, y: 20 },
        Vec2 { x: 10, y: 22 },
        Vec2 { x: 12, y: 20 },
        7,
    )
}

fn part_2_real(grid: &mut Grid<usize>) -> Vec2 {
    find_part_2(
        grid,
        Vec2 { x: 47, y: 30 },
        Vec2 { x: 29, y: 59 },
        Vec2 { x: 56, y: 35 },
        2026,
    )
}

fn find_part_2(grid: &mut Grid<usize>, id_1: Vec2, id_2: Vec2, id_3: Vec2, find: usize) -> Vec2 {
    let mut offset_x = 0;
    let mut offset_y = 0;
    let mut found = false;

    'outer: for _ in 0..2 {
        for _ in 0..4 {
            let loc_1 = grid.find_one(1).unwrap();
            offset_x = id_1.x as isize - loc_1.x as isize;
            offset_y = id_1.y as isize - loc_1.y as isize;

            let expected_2 = Vec2 {
                x: (id_2.x as isize - offset_x) as usize,
                y: (id_2.y as isize - offset_y) as usize,
            };
            let expected_3 = Vec2 {
                x: (id_3.x as isize - offset_x) as usize,
                y: (id_3.y as isize - offset_y) as usize,
            };

            if expected_2 == grid.find_one(2).unwrap() && expected_3 == grid.find_one(3).unwrap() {
                found = true;
                break 'outer;
            }
            grid.rotate();
        }

        grid.transpose();
    }

    let loc = grid.find_one(find).unwrap();

    if found {
        Vec2 {
            x: (loc.x as isize + offset_x) as usize,
            y: (loc.y as isize + offset_y) as usize,
        }
    } else {
        Vec2 { x: 0, y: 0 }
    }
}

fn create_grid(map: &HashSet<(usize, usize)>) -> Grid<usize> {
    let number_count = map
        .iter()
        .flat_map(|(from, to)| vec![from, to])
        .unique()
        .count();

    let size = number_count.isqrt();

    let mut hash_count: HashMap<usize, usize> = HashMap::new();
    for entry in map.clone() {
        *hash_count.entry(entry.0).or_default() += 1;
        *hash_count.entry(entry.1).or_default() += 1;
    }

    let mut corners = HashSet::new();
    let mut edges = HashSet::new();
    for entry in &hash_count {
        if *entry.1 == 2 {
            corners.insert(*entry.0);
        } else if *entry.1 == 3 {
            edges.insert(*entry.0);
        }
    }

    let mut neighbours: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(from, to) in map {
        neighbours.entry(from).or_default().push(to);
        neighbours.entry(to).or_default().push(from);
    }
    let is_adjacent = |a: usize, b: usize| neighbours[&a].contains(&b);

    let mut grid = Grid {
        data: vec![vec![0; size]; size],
    };

    for corner in &corners {
        grid.data[0][0] = *corner;
        break;
    }
    corners.remove(&grid.data[0][0]);

    let mut used = HashSet::from([grid.data[0][0]]);

    let mut loc = Vec2 { x: 1, y: 0 };

    while !corners.is_empty() || !edges.is_empty() {
        if loc.y == size {
            break;
        };
        if edges.is_empty() && corners.len() == 1 {
            grid.data[loc.y][loc.x] = *corners.iter().next().unwrap();
            break;
        }
        let left = (loc.x > 0).then(|| grid.data[loc.y][loc.x - 1]);
        let up = (loc.y > 0).then(|| grid.data[loc.y - 1][loc.x]);
        let anchor = left.or(up).unwrap();

        let Some(new) = neighbours[&anchor].iter().copied().find(|new| {
            !used.contains(new)
                && match (left, up) {
                    (Some(left), Some(up)) => is_adjacent(*new, left) && is_adjacent(*new, up),
                    _ => corners.contains(new) || edges.contains(new),
                }
        }) else {
            break;
        };

        grid.data[loc.y][loc.x] = new;
        used.insert(new);
        let was_corner = corners.remove(&new);
        edges.remove(&new);

        let end_of_row = match (left, up) {
            (Some(_), None) => was_corner,
            (None, Some(_)) => false,
            _ => loc.x == size - 1,
        };
        if end_of_row {
            loc.x = 0;
            loc.y += 1;
        } else {
            loc.x += 1;
        }
    }
    grid
}

#[cfg(test)]
mod tests {
    use crate::days::day_06::exec;
    use crate::utils::file::read_input;

    #[test]
    fn example_1() {
        let input = read_input("06_sample");
        let result = exec(&input);
        assert_eq!(result, ("6".to_string(), "12,22".to_string()));
    }
}
