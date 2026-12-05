use std::{io, str::FromStr};

use anyhow::Result;

fn main() -> Result<()> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;

    let counts = WaypointsToTravelTo::from_str(&line)?;

    println!("{}", counts.total_distance());
    Ok(())
}

fn map_waypoint_to_index(waypoint: char) -> Result<usize> {
    match waypoint {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => anyhow::bail!("Invalid waypoint '{waypoint}'"),
    }
}

#[derive(Debug)]
struct WaypointsToTravelTo {
    counts_per_waypoint: [usize; 6],
}

impl FromStr for WaypointsToTravelTo {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let mut counts_per_waypoint = [0; 6];

        for c in s.trim().chars() {
            counts_per_waypoint[map_waypoint_to_index(c)?] += 1;
        }

        Ok(Self {
            counts_per_waypoint,
        })
    }
}

impl WaypointsToTravelTo {
    pub fn total_distance(&self) -> usize {
        let mut total = self.counts_per_waypoint[0] * 6;

        let mut last_index = 6;
        for i in (1..=5).rev() {
            if self.counts_per_waypoint[i] == 0 {
                continue;
            }
            total += self.counts_per_waypoint[i] * 6 + i - last_index;
            last_index = i;
        }

        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn waypoints(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(
            WaypointsToTravelTo::from_str(input)
                .unwrap()
                .total_distance(),
            expected
        );
    }
}
