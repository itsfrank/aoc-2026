use std::collections::HashMap;

#[allow(unused_imports)]
use crate::common::*;

fn parse(input: &str) -> Vec<i32> {
    get_input_lines(input)
        .iter()
        .map(|v| v.parse::<i32>().unwrap())
        .collect()
}

pub fn part1(input: &str) -> String {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    parse(input)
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

    (one.0 * two.0 * three.0).to_string()
}

pub fn part2(input: &str) -> String {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    parse(input)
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

    (one.0 * two.0 * three.0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "inputs/day01/example.txt";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
