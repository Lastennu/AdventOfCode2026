use std::cmp::Reverse;
use std::collections::HashMap;

/// Multiplies the three most frequent integers of the input, and separately the three least
/// frequent ones. Ties are broken in favour of the larger integer.
fn main() {
    let mut counts = HashMap::new();
    for number in load_data() {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    assert!(ranked.len() >= 3, "Need at least three distinct integers");
    ranked.sort_unstable_by_key(|&(number, count)| (Reverse(count), Reverse(number)));

    let most_frequent: i64 = ranked
        .iter()
        .take(3)
        .map(|&(number, _)| i64::from(number))
        .product();
    let least_frequent: i64 = ranked
        .iter()
        .rev()
        .take(3)
        .map(|&(number, _)| i64::from(number))
        .product();

    println!("{most_frequent}");
    println!("{least_frequent}");
}

fn load_data() -> Vec<i32> {
    include_str!("data.txt")
        .lines()
        .map(|line| line.parse().expect("Failed to parse number"))
        .collect()
}
