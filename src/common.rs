use std::fs::read_to_string;

pub fn get_input_lines(path: &str) -> Vec<String> {
    let mut result = Vec::new();
    for line in read_to_string(path).unwrap().lines() {
        result.push(line.to_string())
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name() {
        let lines = get_input_lines("inputs/day01/example.txt");
        println!("{:?}", lines);
        assert!(lines.len() != 0);
    }
}
