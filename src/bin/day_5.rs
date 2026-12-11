use anyhow::Result;
use std::{collections::HashSet, io::stdin, str::FromStr};

pub fn main() -> Result<()> {
    let mut input = String::new();

    stdin().read_line(&mut input)?;

    println!("{}", count_possibilities(&input.trim())?);

    Ok(())
}

fn count_possibilities(input: &str) -> Result<u32> {
    let buttons = input
        .split(' ')
        .map(Button::from_str)
        .collect::<Result<Vec<Button>>>()?;

    let mut possible_numbers: HashSet<u32> = HashSet::new();
    possible_numbers.insert(0);
    loop {
        let new_possible_numbers: HashSet<u32> = possible_numbers
            .iter()
            .flat_map(|number| buttons.iter().map(|b| b.apply(*number)))
            .filter(|&number| number <= 9999)
            .collect();

        if new_possible_numbers == possible_numbers {
            break;
        }

        possible_numbers = new_possible_numbers;
    }

    Ok(possible_numbers.iter().sum())
}

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Clear out the "[]" wrapper
        let s = &s[1..s.len() - 1];

        if s == "oct" {
            return Ok(Button::Octal);
        }
        if s == "bksp" {
            return Ok(Button::Backspace);
        }
        if let Some(n) = s.strip_prefix('*') {
            return Ok(Button::Multiply(n.parse()?));
        }
        if let Some(n) = s.strip_prefix('/') {
            return Ok(Button::Divide(n.parse()?));
        }
        if let Some((from, to)) = s.split_once("->") {
            return Ok(Button::Replace(from.parse()?, to.parse()?));
        }
        if let Ok(n) = s.parse() {
            return Ok(Button::Append(n));
        }
        Err(anyhow::anyhow!("{s} is not a valid button"))
    }
}

impl Button {
    pub fn apply(&self, current: u32) -> u32 {
        match self {
            Button::Append(x) => current * 10 + x,
            Button::Multiply(x) => current * x,
            Button::Divide(x) => current / x,
            Button::Replace(from, to) => current.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => Button::to_octal(current),
            Button::Backspace => current / 10,
        }
    }

    fn to_octal(mut number: u32) -> u32 {
        let mut octal = 0;
        let mut i = 1;
        while number > 0 {
            octal = octal + number % 8 * i;
            number /= 8;
            i *= 10;
        }
        octal
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("[1]", Button::Append(1))]
    #[case("[*1]", Button::Multiply(1))]
    #[case("[/1]", Button::Divide(1))]
    #[case("[1->2]", Button::Replace("1".to_string(), "2".to_string()))]
    #[case("[oct]", Button::Octal)]
    #[case("[bksp]", Button::Backspace)]
    fn parse(#[case] input: &str, #[case] expected: Button) {
        assert_eq!(Button::from_str(input).unwrap(), expected);
    }

    #[rstest]
    #[case(Button::Append(1), 0, 1)]
    #[case(Button::Multiply(2), 1, 2)]
    #[case(Button::Divide(2), 2, 1)]
    #[case(Button::Replace("1".to_string(), "2".to_string()), 131, 232)]
    #[case(Button::Octal, 2371, 4503)]
    #[case(Button::Backspace, 2371, 237)]
    fn apply(#[case] button: Button, #[case] initial: u32, #[case] expected: u32) {
        assert_eq!(button.apply(initial), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]
    fn count(#[case] input: &str, #[case] expected: u32) {
        assert_eq!(count_possibilities(input).unwrap(), expected);
    }
}
