use std::collections::HashSet;
use std::str::FromStr;

use aoc_procmacros::aoc_profile;

use crate::part1::{press_button, text_to_buttons};

#[aoc_profile]
pub fn part2(text: &str) -> anyhow::Result<usize> {
    // Rather than call you every time they want to cook something in the microwave, the Elves would 
    // like to know every number that they can reach with at most three button presses (starting from 
    // the screen displaying 0).
    let mut memory: HashSet<String> = HashSet::new();

    // Sometimes, when their code is compiling, the Elves have time for more than three button presses. 
    // They'd like to know every number they can make using the buttons on the fancy microwave.
    press_buttons("0", &text_to_buttons(text), &mut memory);

    Ok(memory.iter()
        .flat_map(|s| usize::from_str(s))
        .sum())
}

fn press_buttons(current: &str, buttons: &[&str], memory: &mut HashSet<String>) {
    if memory.insert(current.to_string()) {
        for button in buttons {
            let next = press_button(current, button);

            // Of course, even fancy microwaves have limits, regardless of what the fancy salespeople 
            // want you to believe. In this case, the fancy microwave's screen can only display at 
            // most four digits. As a safety feature, if a button would cause the value displayed by 
            // the screen to exceed four digits, that button instead does nothing.
            if next.len() < 5 {
                press_buttons(&next, buttons, memory);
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
