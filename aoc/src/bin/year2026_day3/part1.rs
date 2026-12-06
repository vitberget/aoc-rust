use std::collections::HashSet;

use aoc_procmacros::aoc_profile;
use itertools::Itertools;

fn line_to_set(line: &str) -> HashSet<u16> {
    line.char_indices()
        .filter(|(_,ch)| *ch == '#')
        .map(|(i, _)| i as u16)
        .collect()
}

fn text_to_map(text: &str) -> Vec<HashSet<u16>> {
    text.lines()
        .map(line_to_set)
        .collect()
}

// #[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    let mut count: usize = 0;

    for i in 0..(map.len() - 1) {
        for j in (i+1)..map.len() {
            count += count_squares(&map, &i, &j);
        }
    }

    Ok(count)
}

fn count_squares(map: &[HashSet<u16>], i: &usize, j: &usize) -> usize {
    let mut squared: usize = 0;

    let size = (j - i) as u16 ;
    let m1 = &map[*i];
    let m2 = &map[*j];
    let int = m1.intersection(m2);
    let both: Vec<&u16> = int
        .sorted()
        .collect();

    if both.len() > 1 {
        for a in 0..(both.len()-1) {
            for b in (a+1)..both.len() {
                let n1 = both[a];
                let n2 = both[b];

                if n2-n1 == size {
                    squared += 1;
                }
            }
        }
    }

    squared
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() -> anyhow::Result<()> {
        const EXAMPLE: &str = "#...#
.....
.....
.....
#...#";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 1);
        Ok(())
    }

    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
        let result = part1(EXAMPLE)?;
        assert_eq!(result, 5);
        Ok(())
    }
}
