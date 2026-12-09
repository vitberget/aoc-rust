use std::collections::HashSet;

use aoc_procmacros::aoc_profile;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    Ok(map.iter()
        .map(|pos| get_squares_at(pos, &map))
        .sum())
}

fn get_squares_at((x, y): &(i16, i16), map: &HashSet<(i16, i16)>) -> usize {
    const MAX_SEARCH: i16 = 141;

    let mut square_count:usize = 0;

    for dx in 1..(MAX_SEARCH - x) {
        for dy in 0..(MAX_SEARCH - y) {
            let corner_2 = ((x + dx), (y + dy));
            if map.contains(&corner_2) {
                let corner_3 = ((corner_2.0 - dy), (corner_2.1 + dx));
                if map.contains(&corner_3){ 
                    let corner_4 = ((corner_3.0 - dx), (corner_3.1 - dy));
                    if map.contains(&corner_4) {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn text_to_map(text: &str) -> HashSet<(i16, i16)> {
    text.lines()
        .enumerate()
        .flat_map(|(y, line)| line_to_map(line, y as i16))
        .collect()
}

fn line_to_map(line: &str, y: i16) -> HashSet<(i16, i16)> {
    line.trim()
        .char_indices()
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
