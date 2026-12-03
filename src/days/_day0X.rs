#[allow(unused_imports)]
use crate::common::*;

pub fn parse(input: &str) -> Vec<String> {
    input.lines().map(|s|s.to_string()).collect()
}

pub fn part1(_input: Vec<String>) -> String {
    todo!()
}

pub fn part2(_input: Vec<String>) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

use super::*;

    const EXAMPLE: &str = "inputs/day02/example.txt";

    #[test]
    fn part1_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part1(parse(input.as_str())), "");
    }

    #[test]
    fn part2_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part2(parse(input.as_str())), "");
    }
}
