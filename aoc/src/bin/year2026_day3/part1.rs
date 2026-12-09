use std::collections::HashSet;

use aoc_procmacros::aoc_profile;
use itertools::Itertools;

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    let map = text_to_map(text);

    let mut squares_count: usize = 0;

    for upper_row in 0..(map.len() - 1) {
        for lower_row in (upper_row+1)..map.len() {
            squares_count += count_squares(&map, &upper_row, &lower_row);
        }
    }

    Ok(squares_count)
}

fn count_squares(map: &[HashSet<u8>], upper_row: &usize, lower_row: &usize) -> usize {
    let mut squares: usize = 0;
    let side_length = (lower_row - upper_row) as u8;

    // Columns that exists in both rows, sorted
    let columns: Vec<&u8> = map[*upper_row].intersection(&map[*lower_row])
        .sorted()
        .collect();

    if !columns.is_empty() {
        for left_column_idx in 0..(columns.len()-1) {
            for right_column_idx in (left_column_idx+1)..columns.len() {
                if columns[right_column_idx] - columns[left_column_idx] == side_length {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn text_to_map(text: &str) -> Vec<HashSet<u8>> {
    text.lines()
        .map(line_to_set)
        .collect()
}

fn line_to_set(line: &str) -> HashSet<u8> {
    line.trim()
        .char_indices()
        .filter(|(_, ch)| *ch == '#')
        .map(|(i, _)| i as u8)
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

        assert_eq!(part1(EXAMPLE)?, 1);
        Ok(())
    }

    #[test]
    fn test_example_2() -> anyhow::Result<()> {
        const EXAMPLE: &str = 
        "#.#.#
        .....
        #.#.#
        .....
        #.#.#";

        assert_eq!(part1(EXAMPLE)?, 5);
        Ok(())
    }
}
