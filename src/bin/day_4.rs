use anyhow::Result;
use std::io::{BufRead, stdin};

pub fn main() -> Result<()> {
    let mut stdin = stdin().lock();
    let mut barcode = String::new();

    while stdin.read_line(&mut barcode)? != 0 {}

    barcode = barcode.replace("\n", "");

    println!("{}", shortest_match(&barcode));

    Ok(())
}

pub fn shortest_match(barcode: &str) -> usize {
    for i in 1..barcode.len() {
        if matches(&barcode[0..i], barcode) {
            return i;
        }
    }
    return barcode.len();
}

pub fn matches(pattern: &str, barcode: &str) -> bool {
    let mut pattern: Vec<char> = pattern.chars().collect();

    let mut index = 0;
    for letter in barcode.chars().skip(pattern.len()) {
        if pattern[index] == '?' {
            pattern[index] = letter;
        } else if letter != '?' && pattern[index] != letter {
            return false;
        }
        index = (index + 1) % pattern.len();
    }

    true
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_cases(#[case] barcode: &str, #[case] expected_size: usize) {
        assert_eq!(shortest_match(barcode), expected_size);
    }
}
