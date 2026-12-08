use std::collections::HashSet;

use aoc_procmacros::aoc_profile;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    // 2867 to high
    // 2496 to high
    Ok(map.iter()
        .map(|pos| count_squares_at(pos, &map))
        .sum())

}

fn count_squares_at((x, y): &(isize, isize), map: &HashSet<(isize, isize)>) -> usize {
    const MAX_SEARCH: isize = 200;

    let mut squares = 0;

    for dx in 1..MAX_SEARCH {
        for dy in 0..MAX_SEARCH {
            if dx !=0 || dy!= 0 {
                let p1 = ((x+dx), (y+dy));
                if map.get(&p1).is_some() {
                    let p2 = ((p1.0 - dy), (p1.1 - dx));
                    if map.get(&p2).is_some() {
                        let p3 = ((p2.0 - dx), (p2.1 - dy));
                        if map.get(&p3).is_some() {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    squares 
}

fn text_to_map(text: &str) -> HashSet<(isize, isize)> {
    text.lines()
        .enumerate()
        .flat_map(|(y, line)| line_to_map(line, y as isize))
        .collect()
}

fn line_to_map(line: &str, y: isize) -> HashSet<(isize, isize)> {
    line.chars()
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(|(x, _)| (x as isize,y))
        .collect()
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
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 1);
        Ok(())
    }
    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 6);
        Ok(())
    }
    #[test]
    fn test_example_3() -> anyhow::Result<()> {
        const EXAMPLE: &str = "#######
#######
#######
#######
#######
#######
#######";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 196);
        Ok(())
    }
}
