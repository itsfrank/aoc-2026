use std::fs::read_to_string;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;

pub type Part = fn(&str) -> String;

pub fn run_part<I, R: std::fmt::Display>(
    parse: fn(&str) -> I,
    part: fn(I) -> R,
    path: &str,
) -> String {
    let input = read_to_string(path).unwrap();
    format!("{}", part(parse(&input)))
}

macro_rules! day {
    ($d:ident) => {
        (
            |p| run_part($d::parse, $d::part1, p),
            |p| run_part($d::parse, $d::part2, p),
        )
    };
}

/// Index 0 = day 1.
pub const DAYS: &[(Part, Part)] = &[day!(day01), day!(day02), day!(day03), day!(day04)];
