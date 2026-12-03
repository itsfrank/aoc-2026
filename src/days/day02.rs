#[allow(unused_imports)]
use crate::common::*;
/*
    r - 0: r->6 o->5
    o - 1: r->1, o->6
    y - 2  o->5: cur = 1, tgt = 2
    g - 3
    b - 4
    v - 5
*/

pub fn parse(input: &str) -> String {
    input.trim().to_string()
}

fn char_to_num(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => {
            panic!("unexpected chaer: {c}")
        }
    }
}

fn num_to_char(n: i32) -> char {
    match n {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => {
            panic!("unexpected num: {n}")
        }
    }
}

pub fn part1(input: String) -> i32 {
    let mut pos = 0;
    for c in input.chars() {
        let tgt: i32 = char_to_num(c);
        let cur: i32 = pos % 6;

        if tgt > cur {
            pos += tgt - cur
        } else {
            pos += 6 - (cur - tgt)
        }
    }
    pos
}

pub fn part2(input: String) -> i32 {
    let mut nums: Vec<i32> = input
        .chars()
        .map(char_to_num)
        .fold(vec![0; 6], |mut vec, val| {
            vec[val as usize] += 1;
            vec
        });

    let mut curr: usize = 0;
    let mut dist = 0;

    for _i in 0..5 {
        if nums[curr] > 0 {
            dist += nums[curr] * 6;
            nums[curr] = 0;
        }
        let mut next = curr;
        for j in 0..5 {
            let skip = 5 - j;
            next = (curr + skip) % 6;
            if nums[next] > 0 {
                dist += skip as i32;
                nums[next] -= 1;
                break;
            }
        }
        if curr == next {
            break;
        }
        curr = next;
    }
    if nums[curr] > 0 {
        dist += nums[curr] * 6;
    }
    dist
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn part1_example() {
        const EXAMPLES: [(&str, i32); 4] = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for (wp, val) in EXAMPLES {
            assert_eq!(part1(parse(wp)), val);
        }
    }

    #[test]
    fn part2_example() {
        /*
            roygbv
            the program rybryb could be rearranged into rrbbyy, giving a total distance of 32.
            The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
            The program groovyyoyo could be rearranged for a total distance of 55.
            The program roygbvroygbvroygbv could be rearranged for a total distance of 103.
        */
        const EXAMPLES: [(&str, i32); 1] = [
            // ("rybryb", 32),
            // ("vrvbvg", 33),
            // ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (wp, val) in EXAMPLES {
            let mut sorted : Vec<char> = wp.chars().collect(); 
            sorted.sort_unstable();
            assert_eq!(part2(parse(wp)), val, "{}", wp);
        }
    }
}
