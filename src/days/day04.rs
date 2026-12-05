use std::ops::ControlFlow;

#[allow(unused_imports)]
use crate::common::*;

pub fn parse(input: &str) -> Vec<String> {
    input.lines().map(|s| s.to_string()).collect()
}

fn match_ins(str: &str, ins: &str) -> bool {
    let mut ins_clone = ins.to_string();
    str.chars()
        .skip(ins.len())
        .try_fold(0, |i, c| {
            let ins_c = ins_clone.chars().nth(i).unwrap();
            if ins_c == '?' && c != '?' {
                ins_clone.replace_range(i..i + 1, c.to_string().as_str());
                return Some((i + 1) % ins.len());
            }
            if c == '?' || c == ins_c {
                return Some((i + 1) % ins.len());
            }
            None
        })
        .is_some()
}
pub fn part1(input: Vec<String>) -> i32 {
    input
        .iter()
        .map(|s| {
            // here
            match s.chars().try_fold("".to_string(), |ins, c| {
                if !ins.is_empty() && match_ins(s, &ins) {
                    return ControlFlow::Break(ins);
                }
                ControlFlow::Continue(format!("{ins}{c}"))
            }) {
                ControlFlow::Continue(v) => v.len() as i32,
                ControlFlow::Break(v) => v.len() as i32,
            }
        })
        .sum()
}

pub fn part2(input: Vec<String>) -> i32 {
    part1(vec![input.join("")])
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1_example() {
        let examples = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (i, (str, exp)) in examples.iter().enumerate() {
            assert_eq!(part1(vec![str.to_string()]), *exp, "{i}: {str}");
        }

        assert_eq!(
            part1(parse(
                examples
                    .iter()
                    .map(|(s, _)| s.to_string())
                    .fold("".to_string(), |str: String, s| str + "\n" + s.as_str())
                    .as_str()
            )),
            16
        );
    }

    #[test]
    fn part2_example() {
        let example = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(parse(example)), 16);
    }
}
