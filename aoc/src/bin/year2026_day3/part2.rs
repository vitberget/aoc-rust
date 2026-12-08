use std::collections::{BTreeSet, HashSet};

use aoc_procmacros::aoc_profile;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    Ok(map.iter()
        .map(|pos| get_squares_at(pos, &map).len())
        .sum())
}

fn get_squares_at((x, y): &(i16, i16), map: &HashSet<(i16, i16)>) -> HashSet<BTreeSet<(i16, i16)>> {
    const MAX_SEARCH: i16 = 141;

    let mut squares: HashSet<BTreeSet<(i16, i16)>> = HashSet::new();

    for dx in 1..(MAX_SEARCH - x) {
        for dy in 0..(MAX_SEARCH - y) {
            let p1 = ((x + dx), (y + dy));
            if map.contains(&p1) {
                let p2 = ((p1.0 - dy), (p1.1 + dx));
                if map.contains(&p2){ 
                    let p3 = ((p2.0 - dx), (p2.1 - dy));
                    if map.contains(&p3) {
                        let mut square: BTreeSet<(i16, i16)> = BTreeSet::new();
                        square.insert((*x,*y));
                        square.insert(p1);
                        square.insert(p2);
                        square.insert(p3);

                        squares.insert(square);
                    }
                }
            }
        }
    }
    squares 
}

fn text_to_map(text: &str) -> HashSet<(i16, i16)> {
    text.lines()
        .enumerate()
        .flat_map(|(y, line)| line_to_map(line, y as i16))
        .collect()
}

fn line_to_map(line: &str, y: i16) -> HashSet<(i16, i16)> {
    line.trim().
        chars()
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(|(x, _)| (x as i16,y))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "#...#
        .....
        .....
        .....
        #...#";

        assert_eq!(part2(EXAMPLE)?, 1);
        Ok(())
    }

    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";

        assert_eq!(part2(EXAMPLE)?, 6);
        Ok(())
    }

    #[test]
    fn test_example_3() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "#######
        #######
        #######
        #######
        #######
        #######
        #######";

        assert_eq!(part2(EXAMPLE)?, 196);
        Ok(())
    }

    #[test]
    fn test_example_4() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        assert_eq!(part2(EXAMPLE)?, 5);
        Ok(())
    }
}
