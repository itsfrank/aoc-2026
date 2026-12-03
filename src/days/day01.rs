use std::collections::HashMap;

#[allow(unused_imports)]
use crate::common::*;

pub fn parse(input: &str) -> Vec<i32> {
    input.lines().map(|v| v.parse::<i32>().unwrap()).collect()
}

pub fn part1(input: Vec<i32>) -> i32 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    input
        .iter()
        .for_each(|v| *counts.entry(*v).or_insert(0) += 1);

    let mut one = (0, 0);
    let mut two = (0, 0);
    let mut three = (0, 0);

    counts.iter().for_each(|(v, cnt)| {
        if *cnt > one.1 {
            three = two;
            two = one;
            one = (*v, *cnt);
        } else if *cnt > two.1 {
            three = two;
            two = (*v, *cnt);
        } else if *cnt > three.1 {
            three = (*v, *cnt);
        }
    });

    one.0 * two.0 * three.0
}

pub fn part2(input: Vec<i32>) -> i32 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    input
        .iter()
        .for_each(|v| *counts.entry(*v).or_insert(0) += 1);

    let mut one = (0, i32::MAX);
    let mut two = (0, i32::MAX);
    let mut three = (0, i32::MAX);

    counts.iter().for_each(|(v, cnt)| {
        if *cnt < one.1 {
            three = two;
            two = one;
            one = (*v, *cnt);
        } else if *cnt < two.1 {
            three = two;
            two = (*v, *cnt);
        } else if *cnt < three.1 {
            three = (*v, *cnt);
        }
    });

    one.0 * two.0 * three.0
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use super::*;

    const EXAMPLE: &str = "inputs/day01/example.txt";

    #[test]
    fn part1_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part1(parse(input.as_str())), 186276);
    }

    #[test]
    fn part2_example() {
        let input = read_to_string(EXAMPLE).unwrap();
        assert_eq!(part2(parse(input.as_str())), 193050);
    }
}
