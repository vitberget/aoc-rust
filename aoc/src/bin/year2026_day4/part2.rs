use aoc_procmacros::aoc_profile;
use itertools::Itertools;

use crate::part1::instructions;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let long = text.lines()
        .map(|line| line.trim())
        .join("");

    Ok(instructions(&long))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";

        assert_eq!(part2(EXAMPLE)?, 16);
        Ok(())
    }
}
