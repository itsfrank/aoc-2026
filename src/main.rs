use aoc_2026::days::DAYS;
use std::time::Instant;

fn run(day: usize) {
    let path = format!("inputs/day{day:02}/input.txt");
    let (p1, p2) = DAYS[day - 1];
    for (n, part) in [(1, p1), (2, p2)] {
        let t = Instant::now();
        let ans = part(&path);
        println!("day {day:02} part {n}: {ans}  ({:?})", t.elapsed());
    }
}

fn main() {
    match std::env::args().nth(1) {
        Some(arg) => {
            let day: usize = arg.parse().expect("day must be a number");
            assert!((1..=DAYS.len()).contains(&day), "day {day} not implemented");
            run(day);
        }
        None => (1..=DAYS.len()).for_each(run),
    }
}
