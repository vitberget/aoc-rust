use aoc_procmacros::aoc_profile;
use itertools::Itertools as _;

use crate::part1;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let mut current_letter: char = 'r';
    let mut total_distance: usize = 0;

    let mut letters = text.chars().counts();

    while !letters.is_empty() {
        let (next_letter, distance) = letters.keys()
            .map(|l| (l, part1::get_distance((current_letter, *l))))
            .sorted_by(|a,b| Ord::cmp(&b.1, &a.1))
            .next()
            .unwrap();
       
        current_letter = *next_letter;
        total_distance += distance;

        let cnt = letters.get_mut(&current_letter).unwrap();
        if *cnt > 1 {
            *cnt -= 1;
        } else {
            letters.remove(&current_letter);
        }
    }
    
    Ok(total_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    // So, the program rybryb could be rearranged into rrbbyy, giving a total distance of 32.
    #[test]
    fn test_example_1() -> anyhow::Result<()> {
        const EXAMPLE: &str = "rybryb";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 32);
        Ok(())
    }

    // The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = "vrvbvg";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 33);
        Ok(())
    }

    // The program groovyyoyo could be rearranged for a total distance of 55.
    #[test]
    fn test_example_3() -> anyhow::Result<()> {
        const EXAMPLE: &str = "groovyyoyo";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 55);
        Ok(())
    }

    // The program roygbvroygbvroygbv could be rearranged for a total distance of 103.
    #[test]
    fn test_example_4() -> anyhow::Result<()> {
        const EXAMPLE: &str = "roygbvroygbvroygbv";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 103);
        Ok(())
    }
}
