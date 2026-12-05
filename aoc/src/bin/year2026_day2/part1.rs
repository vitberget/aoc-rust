use aoc_procmacros::aoc_profile;

use itertools::Itertools;


pub fn get_distance((l1, l2): (char,char)) -> usize {
    const PATTERN: [char; 12] = ['r','o','y','g','b','v','r','o','y','g','b','v'];
    if let Some((i1, _)) = PATTERN.iter().find_position(|c| **c == l1) {
        if let Some((i2, _)) = PATTERN[(i1+1)..].iter().find_position(|c| **c == l2) {
            i2 + 1
        } else {
            0
        }
    } else {
        0
    }
}

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    let first = get_distance(('r', text.chars().next().unwrap()));

    let rest: usize= text.chars()
        .tuple_windows::<(_,_)>()
        .map(get_distance)
        .sum();

    Ok(first + rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A robot with program roygbv would travel a total distance of 11.
    #[test]
    fn test_example_1() -> anyhow::Result<()> {
        const EXAMPLE: &str = "roygbv";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 11);
        Ok(())
    }

    // A robot with program vbgyor would travel a total distance of 30.
    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = "vbgyor";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 30);
        Ok(())
    }

    // A robot with program vvvvvv would travel a total distance of 35.
    #[test]
    fn test_example_3() -> anyhow::Result<()> {
        const EXAMPLE: &str = "vvvvvv";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 35);
        Ok(())
    }
}
