fn main() {
    println!("{:?}", task_one("thbdfwsv", 1458, 16));
    println!("{:?}", task_two("thbdfwsv", 1458, 16));
}

fn task_one(seed: &str, start: usize, length: usize) -> String {
    create_password(seed, start, length)
}

fn task_two(seed: &str, start: usize, length: usize) -> String {
    create_password(seed, start + 100000000000000, length)
}

fn create_password(seed: &str, start: usize, length: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();
    let start = start as u128 - 1;
    let mut password = String::with_capacity(length);
    for offset in 0..length {
        password.push(password_char_at(&seed, start + offset as u128));
    }
    password
}

fn password_char_at(seed: &[char], mut index: u128) -> char {
    let seed_len = seed.len() as u128;

    loop {
        if index < seed_len {
            return seed[index as usize];
        }

        let offset = index - seed_len;
        let mut low = 1;
        let mut high = offset + 1;
        while low < high {
            let mid = (low + high) / 2;
            if mid * (mid + 1) / 2 > offset {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        let block_start = seed_len + low * (low - 1) / 2;
        let position_in_block = index - block_start;
        index = 2 * low - 2 - position_in_block;
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_task_one() {
        assert_eq!(task_one("abcde", 60, 8), "dceacbed");
        assert_eq!(task_two("abcde", 60, 8), "edebcaac");
    }

    #[test]
    fn test_password_char_at_matches_expansion() {
        let seed: Vec<char> = "abcde".chars().collect();
        let mut expanded = seed.clone();
        for n in 1..20 {
            let part: Vec<char> = expanded.iter().skip(n - 1).take(n).rev().copied().collect();
            expanded.extend(part);
        }

        for (index, expected) in expanded.iter().enumerate() {
            assert_eq!(password_char_at(&seed, index as u128), *expected);
        }
    }
}
