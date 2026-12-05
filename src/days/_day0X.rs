#[allow(unused_imports)]
use crate::common::*;

pub fn parse(input: &str) -> Vec<String> {
    input.lines().map(|s| s.to_string()).collect()
}

pub fn part1(_input: Vec<String>) -> i32 {
    todo!()
}

pub fn part2(_input: Vec<String>) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use super::*;

    const EXAMPLE: &str = "inputs/day0X/example.txt";

    #[test]
    #[ignore]
    fn part1_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part1(parse(input.as_str())), 0);
    }

    #[test]
    #[ignore]
    fn part2_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part2(parse(input.as_str())), 0);
    }
}
