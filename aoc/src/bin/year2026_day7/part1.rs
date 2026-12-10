use std::{str::FromStr, sync::OnceLock};

use aoc_procmacros::aoc_profile;
use regex::Regex;

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    Ok(0)
}

pub enum Location<'a> {
    At { x: isize, y: isize },
    From { dx: isize, dy: isize, location: &'a str },
    Between { location_1: &'a str, location_2: &'a str }
}

impl<'a> FromStr for Location<'a> {
    type Err=String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static AT_REGEX: OnceLock<Regex> = OnceLock::new();
        static FROM_REGEX: OnceLock<Regex> = OnceLock::new();
        static BETWEEN_REGEX: OnceLock<Regex> = OnceLock::new();

        let at_regex = AT_REGEX.get_or_init(|| Regex::new(r"(?<key>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap());
        let from_regex = FROM_REGEX.get_or_init(|| Regex::new(r"(?<key>\w+) is (?<dx>[0-9\-+]+),(?<dy>[0-9\-+]+) from (?<location>\w+)").unwrap()); 
        let between_regex = BETWEEN_REGEX.get_or_init(|| Regex::new(r"(?<key>\w+) is between (?<location_1>\w+) and (?<location_2>\w+) ").unwrap());

        if let Some(m) = at_regex.captures(s) {
            let key = m.name("key");
            let x = m.name("x");
            let y = m.name("y");
            println!("at regex {key:?} {x:?} {y:?}");
        }

        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_at() -> anyhow::Result<()> {
        let result = Location::from_str("X is at 123,456");
        assert_eq(result, Ok(Location::At { key: "X", x: 123, y: 456}));
        Ok(())
    }

    #[test]
    #[ignore]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: &str = "";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 999999);
        Ok(())
    }
}
