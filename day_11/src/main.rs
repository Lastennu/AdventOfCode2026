fn main() {
    let data = load_data();
    println!("{:?}", task_one(&data));
    println!("{:?}", task_two(&data));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

#[derive(Clone, Copy)]
enum Operator {
    /// `acc = acc + delta`
    Add,
    /// `acc = delta - acc`
    SubtractFrom,
}

enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

struct Instruction {
    delta: i64,
    operator: Operator,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        let applies = match self.condition {
            Some(Condition::LessThan(value)) => acc < value,
            Some(Condition::GreaterThan(value)) => acc > value,
            None => true,
        };
        match (applies, self.operator) {
            (false, _) => acc,
            (true, Operator::Add) => acc + self.delta,
            (true, Operator::SubtractFrom) => self.delta - acc,
        }
    }
}

fn task_one(data: &str) -> i64 {
    parse_data(data)
        .expect("Invalid instruction data")
        .iter()
        .fold(2026, |acc, instruction| instruction.execute(acc))
}

fn parse_data(data: &str) -> Result<Vec<Instruction>, String> {
    data.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(line_number, line)| {
            parse_instruction(line).map_err(|error| format!("line {}: {error}", line_number + 1))
        })
        .collect()
}

fn parse_instruction(line: &str) -> Result<Instruction, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 5 && parts.len() != 9 {
        return Err("expected an instruction with an optional condition".to_string());
    }
    if parts[0] != "acc" || parts[1] != "=" {
        return Err("expected instruction to start with `acc =`".to_string());
    }

    let (delta, operator) = match (parts[2], parts[3], parts[4]) {
        ("acc", "+", delta) => (delta, Operator::Add),
        (delta, "-", "acc") => (delta, Operator::SubtractFrom),
        _ => return Err("expected `acc + value` or `value - acc`".to_string()),
    };
    let delta = delta
        .parse::<i64>()
        .map_err(|error| format!("invalid instruction value: {error}"))?;

    let condition = if parts.len() == 9 {
        if parts[5] != "if" || parts[6] != "acc" {
            return Err("expected condition in the form `if acc < value`".to_string());
        }
        let value = parts[8]
            .parse::<i64>()
            .map_err(|error| format!("invalid condition value: {error}"))?;
        match parts[7] {
            "<" => Some(Condition::LessThan(value)),
            ">" => Some(Condition::GreaterThan(value)),
            _ => return Err("condition operator must be `<` or `>`".to_string()),
        }
    } else {
        None
    };

    Ok(Instruction {
        delta,
        operator,
        condition,
    })
}

/// Counts how many starting values end up as 2026, by running the program backwards
/// over sets of intervals.
fn task_two(data: &str) -> i128 {
    let instructions = parse_data(data).expect("Invalid instruction data");
    let mut possible = vec![Interval {
        start: 2026,
        end: 2027,
    }];

    for instruction in instructions.iter().rev() {
        let mut previous = Vec::new();
        for target in possible {
            match &instruction.condition {
                Some(condition) => {
                    previous.extend(target.intersection(condition.no_op_domain()));
                    previous.extend(
                        target
                            .inverse(instruction)
                            .intersection(condition.execution_domain()),
                    );
                }
                None => previous.push(target.inverse(instruction)),
            }
        }
        possible = merge_intervals(previous);
    }

    possible
        .iter()
        .map(|interval| interval.end - interval.start)
        .sum()
}

/// Half-open interval `start..end`.
#[derive(Clone, Copy)]
struct Interval {
    start: i128,
    end: i128,
}

impl Interval {
    fn intersection(self, other: Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        (start < end).then_some(Self { start, end })
    }

    /// The values that the instruction (ignoring its condition) maps into this interval.
    fn inverse(self, instruction: &Instruction) -> Self {
        let delta = i128::from(instruction.delta);
        match instruction.operator {
            Operator::Add => Self {
                start: self.start - delta,
                end: self.end - delta,
            },
            Operator::SubtractFrom => Self {
                start: delta - self.end + 1,
                end: delta - self.start + 1,
            },
        }
    }
}

impl Condition {
    /// Values for which the instruction is executed.
    fn execution_domain(&self) -> Interval {
        match *self {
            Self::LessThan(value) => Interval {
                start: i128::MIN,
                end: i128::from(value),
            },
            Self::GreaterThan(value) => Interval {
                start: i128::from(value) + 1,
                end: i128::MAX,
            },
        }
    }

    /// Values for which the instruction is skipped.
    fn no_op_domain(&self) -> Interval {
        match *self {
            Self::LessThan(value) => Interval {
                start: i128::from(value),
                end: i128::MAX,
            },
            Self::GreaterThan(value) => Interval {
                start: i128::MIN,
                end: i128::from(value) + 1,
            },
        }
    }
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable_by_key(|interval| interval.start);
    let mut merged: Vec<Interval> = Vec::new();
    for interval in intervals {
        match merged.last_mut() {
            Some(last) if interval.start <= last.end => last.end = last.end.max(interval.end),
            _ => merged.push(interval),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use crate::*;

    const EXAMPLE_DATA: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_task_one() {
        assert_eq!(task_one(EXAMPLE_DATA), 3545);
    }

    #[test]
    fn test_task_two() {
        assert_eq!(task_two(EXAMPLE_DATA), 40);
    }
}
