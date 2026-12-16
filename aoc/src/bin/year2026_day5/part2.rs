use std::collections::HashSet;
use std::str::FromStr;

use aoc_procmacros::aoc_profile;

use crate::part1::{press_button, text_to_buttons};

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    let buttons = text_to_buttons(text);

    let mut memory: HashSet<String> = HashSet::new();
    let mut results: HashSet<usize> = HashSet::new();

    press_buttons("0", &buttons, &mut memory, &mut results);

    Ok(results.iter().sum())
}


fn press_buttons(
    current: &str, 
    buttons: &[&str], 
    memory: &mut HashSet<String>, 
    results: &mut HashSet<usize>
) {
    if !memory.contains(current) { 
        memory.insert(current.to_string());
        results.insert(usize::from_str(current).unwrap());

        for button in buttons {
            let next = press_button(current, button);
            if next.len() < 5 {
                press_buttons(&next, buttons, memory, results);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]")?, 35332647);
        Ok(())
    }

    #[test]
    fn test_puzzle() -> anyhow::Result<()> {
        assert_eq!(part2("[9] [0->2] [1->9] [*7] [bksp] [/2] [*8] [4] [oct]")?, 39895704);
        Ok(())
    }
}
