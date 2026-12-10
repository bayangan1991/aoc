use crate::utils::vector::Vec2;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fmt::{self, Display, Formatter};

#[derive(Debug, PartialEq, Clone)]
pub struct Grid<T> {
    pub data: Vec<Vec<T>>,
}

impl Grid<char> {
    pub fn parse(input: &str) -> Self {
        Self::parse_with(input, |c| c)
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for (y, row) in self.data.iter().enumerate() {
            if y > 0 {
                writeln!(f)?;
            }
            for cell in row {
                Display::fmt(cell, f)?;
            }
        }
        Ok(())
    }
}

impl<T: PartialEq + Copy + std::fmt::Debug> Grid<T> {
    pub fn parse_with(input: &str, f: impl Fn(char) -> T) -> Self {
        Grid {
            data: input
                .lines()
                .map(|line| line.chars().map(&f).collect())
                .collect(),
        }
    }

    pub fn get_size(&self) -> Vec2 {
        Vec2 {
            x: self.data.first().map(|line| line.len()).unwrap_or(0),
            y: self.data.len(),
        }
    }

    pub fn count_adjacent(&self, point: Vec2, find: T, include_diagonals: bool) -> usize {
        let mut count = 0;
        let grid_size = self.get_size().y - 1;
        let (x, y) = point.as_tuple();

        let n = if y == 0 {
            0
        } else if self.data[y - 1][x] == find {
            1
        } else {
            0
        };
        let e = if x == grid_size {
            0
        } else if self.data[y][x + 1] == find {
            1
        } else {
            0
        };
        let s = if y == grid_size {
            0
        } else if self.data[y + 1][x] == find {
            1
        } else {
            0
        };
        let w = if x == 0 {
            0
        } else if self.data[y][x - 1] == find {
            1
        } else {
            0
        };

        count += n + e + s + w;

        if include_diagonals {
            let nw = if y == 0 || x == 0 {
                0
            } else if self.data[y - 1][x - 1] == find {
                1
            } else {
                0
            };
            let ne = if y == 0 || x == grid_size {
                0
            } else if self.data[y - 1][x + 1] == find {
                1
            } else {
                0
            };
            let se = if y == grid_size || x == grid_size {
                0
            } else if self.data[y + 1][x + 1] == find {
                1
            } else {
                0
            };
            let sw = if y == grid_size || x == 0 {
                0
            } else if self.data[y + 1][x - 1] == find {
                1
            } else {
                0
            };

            count += nw + ne + se + sw
        }

        count
    }

    pub fn neighbours(&self, point: Vec2) -> (Option<T>, Option<T>, Option<T>, Option<T>) {
        let (x, y) = self.get_size().as_tuple();
        (
            if point.y > 0 {
                self.get(&(point - Vec2 { x: 0, y: 1 }))
            } else {
                None
            },
            if point.x < x - 1 {
                self.get(&(point + Vec2 { x: 1, y: 0 }))
            } else {
                None
            },
            if point.y < y - 1 {
                self.get(&(point + Vec2 { x: 0, y: 1 }))
            } else {
                None
            },
            if point.x > 0 {
                self.get(&(point - Vec2 { x: 1, y: 0 }))
            } else {
                None
            },
        )
    }

    pub fn find(&self, find: T) -> Option<Vec2> {
        let (x_size, y_size) = self.get_size().as_tuple();

        for y in 0..y_size {
            for x in 0..x_size {
                if self.data[y][x] == find {
                    return Some(Vec2 { x, y });
                }
            }
        }

        None
    }

    pub fn find_all(&self, find: T) -> impl Iterator<Item = Vec2> + '_ {
        self.data.iter().enumerate().flat_map(move |(y, row)| {
            row.iter()
                .enumerate()
                .filter(move |&(_, &cell)| cell == find)
                .map(move |(x, _)| Vec2 { x, y })
        })
    }

    pub fn get(&self, point: &Vec2) -> Option<T> {
        self.data
            .get(point.y)
            .and_then(|row| row.get(point.x).copied())
    }

    /// In-bounds orthogonal neighbours of `point`, in N, E, S, W order.
    pub fn adjacent(&self, point: Vec2) -> impl Iterator<Item = Vec2> {
        let size = self.get_size();
        [
            point.y.checked_sub(1).map(|y| Vec2 { x: point.x, y }),
            (point.x + 1 < size.x).then(|| Vec2 {
                x: point.x + 1,
                y: point.y,
            }),
            (point.y + 1 < size.y).then(|| Vec2 {
                x: point.x,
                y: point.y + 1,
            }),
            point.x.checked_sub(1).map(|x| Vec2 { x, y: point.y }),
        ]
        .into_iter()
        .flatten()
    }

    /// Shortest orthogonal path from `start` to `dest`, avoiding any cell whose value is in
    /// `blockers`. The returned path includes both endpoints, so its step count is `len() - 1`.
    pub fn a_star(&self, start: Vec2, dest: Vec2, blockers: &[T]) -> Option<Vec<Vec2>> {
        if self.get(&start).is_none() || self.get(&dest).is_none() {
            return None;
        }

        let width = self.get_size().x;
        let index = |p: Vec2| p.y * width + p.x;
        let cells = width * self.data.len();

        let mut g_score = vec![usize::MAX; cells];
        let mut came_from: Vec<Option<Vec2>> = vec![None; cells];
        let mut open = BinaryHeap::new();

        g_score[index(start)] = 0;
        open.push(Reverse((start.manhattan(&dest), start)));

        while let Some(Reverse((f, current))) = open.pop() {
            if current == dest {
                let mut path = vec![current];
                let mut node = current;
                while let Some(prev) = came_from[index(node)] {
                    path.push(prev);
                    node = prev;
                }
                path.reverse();
                return Some(path);
            }

            let g = g_score[index(current)];
            // A cheaper route to `current` was found after this entry was queued.
            if f > g + current.manhattan(&dest) {
                continue;
            }

            for next in self.adjacent(current) {
                if self.get(&next).is_some_and(|cell| blockers.contains(&cell)) {
                    continue;
                }
                let tentative = g + 1;
                if tentative < g_score[index(next)] {
                    g_score[index(next)] = tentative;
                    came_from[index(next)] = Some(current);
                    open.push(Reverse((tentative + next.manhattan(&dest), next)));
                }
            }
        }

        None
    }

    pub fn rotate(&mut self) {
        let size = self.get_size();
        let mut new_data: Vec<Vec<T>> = Vec::with_capacity(size.x);
        for x in 0..size.x {
            let mut new_row: Vec<T> = Vec::with_capacity(size.y);
            for y in 0..size.y {
                new_row.push(self.data[size.y - 1 - y][x]);
            }
            new_data.push(new_row);
        }

        self.data = new_data;
    }

    pub fn transpose(&mut self) {
        for row in &mut self.data {
            row.reverse();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::grid::Grid;
    use crate::utils::vector::Vec2;

    #[test]
    fn test_a_star_routes_around_walls() {
        let grid = Grid::parse(
            "S.#....\n\
             .##.##.\n\
             ...#..E\n\
             .#...#.",
        );
        let start = grid.find('S').unwrap();
        let dest = grid.find('E').unwrap();

        let path = grid.a_star(start, dest, &['#']).unwrap();

        assert_eq!(path.first(), Some(&start));
        assert_eq!(path.last(), Some(&dest));
        assert_eq!(path.len() - 1, 10);
        for step in path.windows(2) {
            assert_eq!(step[0].manhattan(&step[1]), 1);
        }
        assert!(path.iter().all(|p| grid.get(p) != Some('#')));
    }

    #[test]
    fn test_a_star_same_start_and_dest() {
        let grid = Grid::parse("...");
        let p = Vec2 { x: 1, y: 0 };
        assert_eq!(grid.a_star(p, p, &['#']), Some(vec![p]));
    }

    #[test]
    fn test_a_star_unreachable() {
        let grid = Grid::parse("S#E\n.#.\n.#.");
        let start = grid.find('S').unwrap();
        let dest = grid.find('E').unwrap();
        assert_eq!(grid.a_star(start, dest, &['#']), None);
    }

    #[test]
    fn test_a_star_multiple_blockers() {
        let grid = Grid::parse("S.~\n#.~\n..E");
        let start = grid.find('S').unwrap();
        let dest = grid.find('E').unwrap();
        assert_eq!(
            grid.a_star(start, dest, &['#', '~']).map(|p| p.len() - 1),
            Some(4)
        );
        assert_eq!(grid.a_star(start, dest, &['.']), None);
    }

    #[test]
    fn test_rotate_clockwise() {
        let mut grid = Grid {
            data: vec![
                vec!['A', 'B', 'C'],
                vec!['D', 'E', 'F'],
                vec!['G', 'H', 'I'],
            ],
        };
        grid.rotate();
        assert_eq!(
            grid,
            Grid {
                data: vec![
                    vec!['G', 'D', 'A'],
                    vec!['H', 'E', 'B'],
                    vec!['I', 'F', 'C'],
                ]
            }
        );
        grid.rotate();
        assert_eq!(
            grid,
            Grid {
                data: vec![
                    vec!['I', 'H', 'G'],
                    vec!['F', 'E', 'D'],
                    vec!['C', 'B', 'A'],
                ]
            }
        );
    }

    #[test]
    fn test_transpose() {
        let mut grid = Grid {
            data: vec![
                vec!['A', 'B', 'C'],
                vec!['D', 'E', 'F'],
                vec!['G', 'H', 'I'],
            ],
        };
        grid.transpose();
        assert_eq!(
            grid,
            Grid {
                data: vec![
                    vec!['C', 'B', 'A'],
                    vec!['F', 'E', 'D'],
                    vec!['I', 'H', 'G'],
                ]
            }
        );
    }
}
