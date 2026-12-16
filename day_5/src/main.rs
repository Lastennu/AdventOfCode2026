use std::collections::HashSet;

const MAX_VALUE: usize = 9999;

fn main() {
    let data = load_data();
    println!("{}", task_one(&data));
    println!("{}", task_two(&data));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

fn parse_commands(data: &str) -> Vec<&str> {
    data.split_whitespace()
        .map(|command| command.trim_matches(|c| c == '[' || c == ']'))
        .collect()
}

/// Sum of all distinct results of running exactly three commands in any order (repeats allowed).
fn task_one(data: &str) -> usize {
    let commands = parse_commands(data);
    let mut results = HashSet::new();
    for first in &commands {
        for second in &commands {
            for third in &commands {
                let result = [first, second, third]
                    .into_iter()
                    .fold(0, |acc, command| apply_command(acc, command));
                results.insert(result);
            }
        }
    }
    results.iter().sum()
}

/// Sum of all distinct values reachable by running any number of commands.
fn task_two(data: &str) -> usize {
    let commands = parse_commands(data);
    let mut results = HashSet::new();
    find_all_results(&commands, 0, &mut results);
    results.iter().sum()
}

fn find_all_results(commands: &[&str], acc: usize, results: &mut HashSet<usize>) {
    for command in commands {
        let new_acc = apply_command(acc, command);
        if results.insert(new_acc) {
            find_all_results(commands, new_acc, results);
        }
    }
}

/// Returns `value` if it fits on the display, otherwise the unchanged `acc`.
fn limited(acc: usize, value: usize) -> usize {
    if value > MAX_VALUE { acc } else { value }
}

fn apply_command(acc: usize, command: &str) -> usize {
    match command {
        "bksp" => acc / 10,
        "oct" => limited(acc, to_octal_digits(acc)),
        "1->9" => replace_digit(acc, "1", "9"),
        "0->4" => replace_digit(acc, "0", "4"),
        "/2" => acc / 2,
        "*9" => limited(acc, acc * 9),
        "*6" => limited(acc, acc * 6),
        "2" => limited(acc, acc * 10 + 2),
        "9" => limited(acc, acc * 10 + 9),
        _ => acc + command.parse::<usize>().unwrap_or(0),
    }
}

/// Writes `value` in base 8 and reads the digits as a decimal number.
fn to_octal_digits(mut value: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while value != 0 {
        result += value % 8 * place;
        value /= 8;
        place *= 10;
    }
    result
}

fn replace_digit(value: usize, from: &str, to: &str) -> usize {
    value.to_string().replace(from, to).parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn matches_example_programs() {
        assert_eq!(task_one("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
        assert_eq!(task_two("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
        assert_eq!(apply_command(12, "2"), 122);
    }
}
