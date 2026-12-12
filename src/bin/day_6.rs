use std::{collections::HashMap, fmt::Display, io::stdin, str::FromStr};

use anyhow::Result;

fn main() -> Result<()> {
    let input = std::io::read_to_string(stdin())?;
    let lights = Lights::from_str(&input.trim())?;

    println!("{}", lights.find_center());
    Ok(())
}

struct Lights {
    grid: Vec<Vec<u32>>,
}

impl FromStr for Lights {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut links = build_links(s)?;
        let grid_length = links.len().isqrt();
        let mut grid = Vec::with_capacity(grid_length);

        let (&corner, neighbors) = links
            .iter()
            .filter(|entry| entry.1.len() == 2)
            .next()
            .ok_or_else(|| anyhow::anyhow!("No corner pieces found"))?;
        let (top, left) = (neighbors[0], neighbors[1]);

        let mut top_row = Vec::with_capacity(grid_length);
        let mut second_row = Vec::with_capacity(grid_length);
        top_row.push(corner);
        top_row.push(top);
        remove_link(&mut links, top, corner);
        second_row.push(left);
        remove_link(&mut links, left, corner);

        for col in 1..grid_length {
            // Insert center
            let top = top_row[col];
            let left = second_row[col - 1];
            let center = *links[&top]
                .iter()
                .filter(|t| links[&left].contains(t))
                .next()
                .unwrap();
            second_row.push(center);
            remove_link(&mut links, left, center);
            remove_link(&mut links, top, center);

            // There is always only one link left
            if let Some(&value) = links[&top].first() {
                top_row.push(value);
                remove_link(&mut links, top, value);
            }
        }

        grid.push(top_row);
        grid.push(second_row);

        for row in 1..grid_length - 1 {
            // println!("{}", Self { grid: grid.clone() });
            let mut new_row = Vec::with_capacity(grid_length);
            for col in 0..grid_length {
                let top = grid[row][col];
                // There is always only one link left
                let &value = links[&top].first().unwrap();
                new_row.push(value);
                remove_link(&mut links, top, value);
                if col > 0 {
                    remove_link(&mut links, new_row[new_row.len() - 2], value);
                }
            }
            grid.push(new_row);
        }

        Ok(Self { grid })
    }
}

impl Display for Lights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            writeln!(
                f,
                "{}",
                row.into_iter()
                    .map(|c| c.to_string() + " ")
                    .collect::<String>()
            )?;
        }

        Ok(())
    }
}

impl Lights {
    fn find_center(&self) -> u32 {
        let half_grid_length = self.grid.len() / 2;
        self.grid[half_grid_length][half_grid_length]
    }
}

fn remove_link(links: &mut HashMap<u32, Vec<u32>>, link_1: u32, link_2: u32) {
    links.get_mut(&link_1).unwrap().retain(|l| *l != link_2);
    links.get_mut(&link_2).unwrap().retain(|l| *l != link_1);
}

fn build_links(s: &str) -> Result<HashMap<u32, Vec<u32>>> {
    let mut links: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in s.split_ascii_whitespace() {
        let mut split = line.split("-");
        let left = split.next().unwrap().parse()?;
        let right = split.next().unwrap();

        for r in right.split(',') {
            let r = r.parse()?;
            links.entry(r).or_default().push(left);
            links.entry(left).or_default().push(r);
        }
    }

    Ok(links)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_center() {
        let input = "7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";

        assert_eq!(Lights::from_str(input).unwrap().find_center(), 6);
    }
}
