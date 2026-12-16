fn main() {
    let data = load_data();
    println!("min amount of instructions: {}", barcode_printer(&data));
    let giant_barcode: String = data.lines().collect();
    println!(
        "giant barcode min amount of instructions: {}",
        minimum_pattern_size(&giant_barcode)
    );
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

fn barcode_printer(data: &str) -> usize {
    data.lines()
        .filter(|barcode| !barcode.is_empty())
        .map(minimum_pattern_size)
        .sum()
}

fn minimum_pattern_size(barcode: &str) -> usize {
    let symbols: Vec<char> = barcode.chars().collect();

    for pattern_size in 1..=symbols.len() {
        let mut pattern = vec![None; pattern_size];
        let compatible = symbols.iter().enumerate().all(|(index, &symbol)| {
            if symbol == '?' {
                return true;
            }

            let slot = &mut pattern[index % pattern_size];
            match slot {
                Some(existing) => *existing == symbol,
                None => {
                    *slot = Some(symbol);
                    true
                }
            }
        });

        if compatible {
            return pattern_size;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use crate::barcode_printer;

    #[test]
    fn matches_example_programs() {
        assert_eq!(barcode_printer("rgbrgbrgbr"), 3);
        assert_eq!(barcode_printer("o??v???y"), 5);
        assert_eq!(barcode_printer("??b?????"), 1);
        assert_eq!(barcode_printer("???????"), 1);
    }
}
