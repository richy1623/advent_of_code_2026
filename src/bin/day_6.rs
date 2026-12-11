use std::{collections::HashMap, fmt::Display, io::stdin, str::FromStr};

use anyhow::Result;

fn main() -> Result<()> {
    let input = std::io::read_to_string(stdin())?;
    let lights = Lights::from_str(&input.trim())?;

    println!("{}", lights.find_center());
    Ok(())
}

struct Lights {
    grid: Vec<Vec<Option<u32>>>,
}

impl FromStr for Lights {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut links = build_links(s)?;
        let grid_length = links.len().isqrt();
        let mut grid = vec![vec![None; grid_length]; grid_length];

        let (&corner, neighbors) = links
            .iter()
            .filter(|entry| entry.1.len() == 2)
            .next()
            .ok_or_else(|| anyhow::anyhow!("No corner pieces found"))?;
        let (top, left) = (neighbors[0], neighbors[1]);

        grid[0][0] = Some(corner);
        grid[0][1] = Some(top);
        remove_link(&mut links, top, corner);
        grid[1][0] = Some(left);
        remove_link(&mut links, left, corner);
        // Intentionally leave this link

        let mut row = 0;
        let mut col = 1;
        loop {
            let t = grid.clone();
            println!("{}", Self { grid: t });
            // Insert center
            let top = grid[row][col].unwrap();
            dbg!(top);
            dbg!(&links[&top]);
            let left = grid[row + 1][col - 1].unwrap();
            dbg!(left);
            dbg!(&links[&left]);
            let center = *links[&top]
                .iter()
                .filter(|t| links[&left].contains(t))
                .next()
                .unwrap();
            grid[row + 1][col] = Some(center);
            remove_link(&mut links, left, center);
            remove_link(&mut links, top, center);

            // Insert next item
            if let Some(&next) = links.get(&top).unwrap().first() {
                grid[row][col + 1] = Some(next);
                remove_link(&mut links, top, next);
                col += 1;
                // Issue: we do the first row, then we now need to switch stratergy
            } else if let Some(&next) = links.get(&grid[row + 1][0].unwrap()).unwrap().first() {
                grid[row + 2][0] = Some(next);
                remove_link(&mut links, left, next);
                row += 1;
                col = 1;
            } else {
                break;
            }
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
                    .map(|c| {
                        match c {
                            Some(c) => c.to_string(),
                            None => "-".to_string(),
                        }
                    })
                    .collect::<String>()
            )?;
        }

        Ok(())
    }
}

impl Lights {
    fn find_center(&self) -> u32 {
        let half_grid_length = self.grid.len() / 2;
        self.grid[half_grid_length][half_grid_length].unwrap()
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
