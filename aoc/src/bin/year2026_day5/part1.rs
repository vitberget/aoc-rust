use std::collections::HashSet;
use std::str::FromStr;

use aoc_procmacros::aoc_profile;

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    // Rather than call you every time they want to cook something in the microwave, the Elves would 
    // like to know every number that they can reach with at most three button presses (starting from 
    // the screen displaying 0).
    let mut results: HashSet<String> = HashSet::new();

    // Starting from 0, you could obtain the following numbers with at most three button presses 
    // (where each number is followed by an example method to obtain it):
    press_buttons("0", &text_to_buttons(text), 3, &mut results);

    Ok(results.iter()
        .flat_map(|s| usize::from_str(s))
        .sum())
}

fn press_buttons(current: &str, buttons: &[&str], presses: usize, results: &mut HashSet<String>) {
    if presses > 0 {
        for button in buttons {
            let next = press_button(current, button);
            results.insert(next.clone());
            press_buttons(&next, buttons, presses - 1, results);
        }
    }
}

pub fn press_button(current: &str, button: &str) -> String {
    match button {
        "bksp" => press_bksp(current),
        "oct" => press_oct(current),
        button if button.starts_with("*") => press_multiply(current, button),
        button if button.starts_with("/") => press_divide(current, button),
        button if button.contains("->") => press_replace(current, button),
        button => press_number(current, button)
    }
}

fn press_bksp(current: &str) -> String {
    match &current[0..(current.len()-1)] {
        "" => "0".to_string(),
        s => s.to_string()
    }
}

fn press_oct(current: &str) -> String {
    format!("{:o}", usize::from_str(current).unwrap())
}

fn press_multiply(current: &str, button: &str) -> String {
    let current = usize::from_str(current).unwrap();
    let multiply = usize::from_str(&button[1..]).unwrap();
    format!("{}", current * multiply)
}

fn press_divide(current: &str, button: &str) -> String {
    let current = usize::from_str(current).unwrap();
    let divide = usize::from_str(&button[1..]).unwrap();
    format!("{}", current / divide)
}

fn press_replace(current: &str, button: &str) -> String {
    let mut iter  = button.split("->");
    let before = iter.next().unwrap();
    let after = iter.next().unwrap();
    current.replace(before, after)
}

fn press_number(current: &str, button: &str) -> String {
    format!("{current}{button}").trim_prefix("0").to_string()
}

pub fn text_to_buttons(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|s| s.trim_prefix("["))
        .map(|s| s.trim_suffix("]"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]")?, 4268);
        Ok(())
    }
    #[test]
    fn test_puzzle() -> anyhow::Result<()> {
        assert_eq!(part1("[9] [0->2] [1->9] [*7] [bksp] [/2] [*8] [4] [oct]")?, 21013);
        Ok(())
    }

    // [bksp]: When pressed, removes the rightmost digit of the displayed value. 
    // (If the displayed value only had one digit, the value becomes 0 instead.) 
    // If the screen currently shows 26, pushing [bksp] would change the value to 2; 
    // pushing [bksp] a second time would change the value to 0, and pushing [bksp] 
    // again would leave the value as 0.
    #[test]
    fn test_bksp() {
        assert_eq!(press_button("1", "bksp"), "0");
        assert_eq!(press_button("26", "bksp"), "2");
        assert_eq!(press_button("2", "bksp"), "0");
    }

    // When pressed, replaces the displayed value with the digits of its octal 
    // representation. If the screen currently shows 123, pushing [oct] would change 
    // the value to 173; pushing [oct] a second time would change the value to 255.
    #[test]
    fn test_oct() {
        assert_eq!(press_button("123", "oct"), "173");
        assert_eq!(press_button("173", "oct"), "255");
    }

    // [*A]: When pressed, multiplies the displayed value by A. If the screen currently 
    // shows 0, pushing [*11] once would leave the value as 0; if the screen currently 
    // shows 123, pushing [*11] would change the value to 1353.
    #[test]
    fn test_multiply() {
        assert_eq!(press_button("0", "*11"), "0");
        assert_eq!(press_button("123", "*11"), "1353");
    }

    // [/A]: When pressed, divides the displayed value by A, rounded down. If the screen 
    // currently shows 118, pushing [/7] would change the value to 16; pushing [/7] 
    // again would change the value to 2.
    #[test]
    fn test_divide() {
        assert_eq!(press_button("118", "/7"), "16");
        assert_eq!(press_button("16", "/7"), "2");
    }

    // [A->B]: When pressed, replaces all instances of A in the displayed value with B. 
    // If the screen currently shows 101, pushing [1->8] would change the value to 808. 
    // If the screen currently shows 0, pushing [0->8] would change the value to 8.
    #[test]
    fn test_replace() {
        assert_eq!(press_button("101", "1->8"), "808");
        assert_eq!(press_button("0", "0->8"), "8");
    }

    // [A]: When pressed, appends A to the displayed value. (If the displayed value was 0,
    // it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] 
    // once would change the value to 3, and pushing it a second time would change the value to 33.
    #[test]
    fn test_number() {
        assert_eq!(press_button("0", "3"), "3");
        assert_eq!(press_button("3", "3"), "33");
    }
}
