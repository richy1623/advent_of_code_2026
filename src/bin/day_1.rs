use anyhow::{Context, Ok, Result};
use std::io::{self, BufRead};

#[derive(Debug)]
struct Counts {
    counts: [i32; 1000],
}
impl Counts {
    pub fn new() -> Self {
        Self { counts: [0; 1000] }
    }

    pub fn increment(&mut self, number: usize) -> Result<()> {
        if number >= self.counts.len() {
            return Err(anyhow::format_err!("Too high!"));
        }

        self.counts[number] += 1;

        Ok(())
    }

    pub fn least_n(&self, n: usize) -> usize {
        let mut top = vec![0; n];

        for i in 0..self.counts.len() {
            let mut index_to_insert_at = None;
            for t in 0..n {
                if self.counts[i] > 0
                    && (self.counts[top[t]] == 0 || self.counts[top[t]] > self.counts[i])
                {
                    index_to_insert_at = Some(t);
                }
            }
            if let Some(index_to_insert_at) = index_to_insert_at {
                for t in 0..index_to_insert_at {
                    top[t] = top[t + 1];
                }
                top[index_to_insert_at] = i;
            }
        }

        dbg!(&top);

        top.iter().fold(1, |total, x| total * x)
    }
}

fn main() -> Result<()> {
    let mut stdin = io::stdin().lock();

    let mut counts = Counts::new();

    while let Some(number) = parse_line_as_number(&mut stdin)? {
        counts.increment(number.try_into().unwrap())?;
    }

    println!("{}", counts.least_n(3));

    Ok(())
}

fn parse_line_as_number(reader: &mut impl BufRead) -> Result<Option<i32>> {
    let mut line = String::new();

    reader.read_line(&mut line)?;

    let line = line.trim();

    if line.is_empty() {
        return Ok(None);
    }

    line.parse::<i32>()
        .map(|n| Some(n))
        .with_context(|| format!("NaN '{line}'"))
}
