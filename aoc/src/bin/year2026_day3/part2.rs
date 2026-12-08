use std::collections::{BTreeSet, HashSet};

use aoc_procmacros::aoc_profile;

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    let mut squares: HashSet<BTreeSet<(isize, isize)>> = HashSet::new();

    for pos in &map {
        for square in count_squares_at(pos, &map) {
            squares.insert(square);
        }
    }

    Ok(squares.len())
}

fn count_squares_at((x, y): &(isize, isize), map: &HashSet<(isize, isize)>) -> HashSet<BTreeSet<(isize, isize)>> {
    const MAX_SEARCH: isize = 141;

    let mut squares: HashSet<BTreeSet<(isize, isize)>> = HashSet::new();

    for dx in 0..(MAX_SEARCH - x) {
        for dy in 0..(MAX_SEARCH - y) {
            if dx !=0 || dy!= 0 {

                let p1 = ((x+dx), (y+dy));
                let p2 = ((p1.0 - dy), (p1.1 + dx));
                let p3 = ((p2.0 - dx), (p2.1 - dy));

                if map.contains(&p1)
                && map.contains(&p2)
                && map.contains(&p3) {
                    let mut square: BTreeSet<(isize, isize)> = BTreeSet::new();
                    square.insert((*x,*y));
                    square.insert(p1);
                    square.insert(p2);
                    square.insert(p3);

                    squares.insert(square);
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
    #[test]
    fn test_example_4() -> anyhow::Result<()> {
        const EXAMPLE: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = part2(EXAMPLE)?;
        assert_eq!(result, 5);
        Ok(())
    }
}
