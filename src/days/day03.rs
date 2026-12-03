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

    fn has_square_below(&self, r: usize, t1: usize, t2: usize) -> bool {
        let l = t1.abs_diff(t2);
        self.is_tree((t1, r + l)) && self.is_tree((t2, r + l))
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

pub fn part2(_input: Forest) -> i32 {
    0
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
        .map(|e| {
            (
                e.0.lines()
                    .skip(1)
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join("\n"),
                e.1,
            )
        })
        .collect()
    }

    #[test]
    fn part1_example() {
        for (i, (wp, val)) in get_examples().iter().enumerate() {
            assert_eq!(part1(parse(wp.as_str())), *val, "#{}\n{}", i, wp);
        }
    }

    #[test]
    #[ignore]
    fn part2_example() {
        for (wp, val) in get_examples() {
            assert_eq!(part2(parse(wp.as_str())), val, "{}", wp);
        }
    }
}
