use anyhow::Result;
use std::io::{BufRead, stdin};

fn main() -> Result<()> {
    let mut input = Vec::new();
    let mut stdin = stdin().lock();
    loop {
        let mut line = String::new();
        stdin.read_line(&mut line)?;
        if line.is_empty() {
            break;
        }
        input.push(line);
    }

    let forrest: Forrest = Forrest::new(&input);
    println!("{}", forrest.count_squares());

    Ok(())
}

#[derive(Debug)]
pub struct Forrest {
    grid: Vec<Vec<bool>>,
}

impl Forrest {
    pub fn new(lines: impl IntoIterator<Item: AsRef<str>>) -> Self {
        let mut grid = Vec::new();
        for line in lines {
            let line = line.as_ref();
            let mut row = vec![false; line.len()];
            for (char_index, char) in line.chars().enumerate() {
                if char == '#' {
                    row[char_index] = true;
                }
            }
            grid.push(row);
        }
        Self { grid }
    }

    pub fn count_squares(&self) -> u32 {
        let mut count = 0;
        for (r_index, r) in self.grid.iter().enumerate() {
            for (c_index, _) in r.iter().enumerate() {
                for size in 1..(self.grid.len() - r_index).min(self.grid[0].len() - c_index) {
                    for offset in 0..size {
                        if self.is_rotated_square(r_index, c_index, size, offset) {
                            count += 1;
                        }
                    }
                }
            }
        }
        return count;
    }

    fn is_rotated_square(
        &self,
        r_index: usize,
        c_index: usize,
        size: usize,
        offset: usize,
    ) -> bool {
        self.grid[r_index][c_index + offset]
            && self.grid[r_index + offset][c_index + size]
            && self.grid[r_index + size][c_index + size - offset]
            && self.grid[r_index + size - offset][c_index]
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "#...#
        .....
        .....
        .....
        #...#",
        1
    )]
    #[case(
        ".#...
        ....#
        .....
        #....
        ...#.",
        1
    )]
    #[case(
        "..#..
        .....
        #...#
        .....
        ..#..",
        1
    )]
    #[case(
        "....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....",
        1
    )]
    #[case(
        "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#",
        6
    )]
    #[case(
        "#.###
        .##.#
        ##.##
        .#.#.
        .##.#",
        5
    )]
    #[case(
        "#######
        #######
        #######
        #######
        #######
        #######
        #######",
        196
    )]
    fn waypoints(#[case] input: &str, #[case] expected: u32) {
        let forrest = Forrest::new(input.split_ascii_whitespace());
        assert_eq!(forrest.count_squares(), expected);
    }
}
