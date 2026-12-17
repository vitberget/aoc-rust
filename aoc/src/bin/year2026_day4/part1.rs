use aoc_procmacros::aoc_profile;
use itertools::Itertools;

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    Ok(text.lines()
        .map(|line| line.trim())
        .map(instructions)
        .sum())
}

pub fn instructions(line: &str) -> usize {
    for num_of_instructions in 1..(line.len()+1) {
        let mut is_ok = true;
        for instruction in 0..num_of_instructions {
            if is_ok {
                let letters = line
                    .chars()
                    .chunks(num_of_instructions)
                    .into_iter()
                    .filter_map(|mut chunk| chunk.nth(instruction))
                    .filter(|c| *c != '?')
                    .collect_vec();

                let mut iter = letters.iter();

                is_ok = match iter.next() {
                    Some(first_char) => iter.all(|char| first_char == char),
                    None => true
                };
            }
        }
        if is_ok { return num_of_instructions }
    }
    panic!("Should not happen? {line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_instruction_1() { assert_eq!(instructions("rgbrgbrgbr"), 3); }
    #[test] fn test_instruction_2() { assert_eq!(instructions("?rv"), 2); }
    #[test] fn test_instruction_3() { assert_eq!(instructions("o??v???y"), 5); }
    #[test] fn test_instruction_4() { assert_eq!(instructions("??bg?v??"), 4); }
    #[test] fn test_instruction_5() { assert_eq!(instructions("??b?????"), 1); }
    #[test] fn test_instruction_6() { assert_eq!(instructions("???"), 1); }
    #[test] fn test_instruction_7() { assert_eq!(instructions("g?v"), 3); }

    #[test]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: &str = "rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";
        assert_eq!(part1(EXAMPLE)?, 16);
        Ok(())
    }
}
