use std::collections::HashSet;

const PATTERN: &str = "roygbv";

fn main() {
    let program = load_data();
    print!("Distance: {}", total_distance(&program));
    println!(", Max Distance: {}", max_distance(&program));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

fn pattern_index(color: char) -> usize {
    PATTERN
        .chars()
        .position(|candidate| candidate == color)
        .expect("Color not found in pattern")
}

fn total_distance(program: &str) -> usize {
    let mut distance = 0;
    let mut current_index = pattern_index('r');

    for command in program.chars() {
        let next_index = pattern_index(command);
        let steps = (next_index + PATTERN.len() - current_index) % PATTERN.len();
        distance += if steps == 0 { PATTERN.len() } else { steps };
        current_index = next_index;
    }

    distance
}

fn max_distance(program: &str) -> usize {
    let mut seen = HashSet::new();
    program
        .chars()
        .map(|command| if seen.insert(command) { 5 } else { 6 })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::total_distance;

    #[test]
    fn matches_example_programs() {
        assert_eq!(total_distance("obbvb"), 16);
        assert_eq!(total_distance("roygbv"), 11);
        assert_eq!(total_distance("vbgyor"), 30);
        assert_eq!(total_distance("vvvvvv"), 35);
    }
}
