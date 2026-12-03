#[allow(unused_imports)]
use crate::common::*;

pub struct Forest {
    cells: Vec<Vec<char>>,
}
impl Forest {
    fn new(cells: Vec<Vec<char>>) -> Forest {
        Forest { cells }
    }

    fn is_tree(&self, (x, y): (usize, usize)) -> bool {
        if y >= self.cells.len() || x >= self.cells[0].len() {
            return false;
        };
        self.cells[y][x] == '#'
    }

    fn row_tree_indexes(&self) -> Vec<Vec<usize>> {
        self.cells
            .iter()
            .map(|r| {
                r.iter()
                    .enumerate()
                    .filter(|(_, c)| **c == '#')
                    .map(|(x, _)| x)
                    .collect()
            })
            .collect()
    }

    fn tree_coords(&self) -> Vec<(usize, usize)> {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(y, r)| {
                r.iter()
                    .enumerate()
                    .filter(|(_, c)| **c == '#')
                    .map(|(x, _)| (x, y))
                    .collect::<Vec<(usize, usize)>>()
            })
            .collect()
    }

    fn has_square_below(&self, r: usize, t1: usize, t2: usize) -> bool {
        let l = t1.abs_diff(t2);
        self.is_tree((t1, r + l)) && self.is_tree((t2, r + l))
    }

    fn has_square(&self, (x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> bool {
        let (dx, dy) = (y2 - y1, x2 - x1);
        if dy > y1 || dy > y2 {
            return false;
        }
        let p3 = (x1 + dx, y1 - dy);
        let p4 = (x2 + dx, y2 - dy);
        self.is_tree(p3) && self.is_tree(p4)
    }
}

pub fn parse(input: &str) -> Forest {
    Forest::new(input.lines().map(|s| s.chars().collect()).collect())
}

pub fn part1(forest: Forest) -> i32 {
    let mut num_squares = 0;
    for (r, row) in forest.row_tree_indexes().iter().enumerate() {
        for (idx, i) in row.iter().enumerate() {
            for j in row.iter().skip(idx + 1) {
                if forest.has_square_below(r, *i, *j) {
                    num_squares += 1;
                }
            }
        }
    }
    num_squares
}

pub fn part2(forest: Forest) -> i32 {
    let mut num_squares = 0;
    let tree_coords = forest.tree_coords();
    for (i, t1) in tree_coords.iter().enumerate() {
        for t2 in tree_coords.iter().skip(i + 1) {
            if t2.0 <= t1.0 {
                continue; // only check right-below
            }
            if forest.has_square(*t1, *t2) {
                num_squares += 1;
            }
        }
    }
    num_squares
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn get_examples() -> Vec<(String, i32)> {
        vec![
            (
                "
                #...#
                .....
                .....
                .....
                #...#
                ",
                1,
            ),
            (
                "
                .#..#
                .....
                .....
                .#..#
                .....
                ",
                1,
            ),
            (
                "
                .....
                .....
                .##..
                .##..
                .....
                ",
                1,
            ),
            (
                "
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
                ",
                1,
            ),
            (
                "
                #..#
                .##.
                .##.
                #..#
                ",
                2,
            ),
            (
                "
                #...#
                .....
                ..#.#
                .....
                #.#.#
                ",
                2,
            ),
            (
                "
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
                ",
                2,
            ),
            (
                "
                .##..
                .##.#
                .....
                #.##.
                ..##.
                ",
                2,
            ),
            (
                "
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
                ",
                5,
            ),
            (
                "
                #####
                #####
                #####
                #####
                #####
                ",
                30,
            ),
        ]
        .iter()
        .map(normalize)
        .collect()
    }

    pub fn get_examples_part2() -> Vec<(String, i32)> {
        vec![
            (
                "
                #...#
                .....
                .....
                .....
                #...#
                ",
                1,
            ),
            (
                "
                .#...
                ....#
                .....
                #....
                ...#.
                ",
                1,
            ),
            (
                "
                ..#..
                .....
                #...#
                .....
                ..#..
                ",
                1,
            ),
            (
                "
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
                ",
                1,
            ),
            (
                "
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
                ",
                6,
            ),
            (
                "
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
                ",
                6,
            ),
            (
                "
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
                ",
                5,
            ),
            (
                "
                #######
                #######
                #######
                #######
                #######
                #######
                #######
                ",
                196,
            ),
        ]
        .iter()
        .map(normalize)
        .collect()
    }

    fn normalize(e: &(&str, i32)) -> (String, i32) {
        (
            e.0.lines()
                .skip(1)
                .map(str::trim)
                .collect::<Vec<_>>()
                .join("\n"),
            e.1,
        )
    }

    #[test]
    fn part1_example() {
        for (i, (wp, val)) in get_examples().iter().enumerate() {
            assert_eq!(part1(parse(wp.as_str())), *val, "#{}\n{}", i, wp);
        }
    }

    #[test]
    fn part2_example() {
        for (i, (wp, val)) in get_examples_part2().iter().enumerate() {
            assert_eq!(part2(parse(wp.as_str())), *val, "#{}\n{}", i, wp);
        }
    }
}
