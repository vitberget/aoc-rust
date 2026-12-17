use aoc_utils::aoc_puzzle;

use crate::challange::Challenge;

pub mod part1;
pub mod part2;
pub mod challange;


pub fn main() -> anyhow::Result<()> {
    // let text = aoc_puzzle!()?;
    let challange = Challenge {
        seed: "tqwjdmvk",
        password_start: 1622,
        password_len: 16
    };

    println!("Part 1: {}", part1::part1(&challange)?);
    println!("Part 2: {}", part2::part2(&challange, true)?);

    Ok(())
}
