use std::sync::LazyLock;

use aoc_procmacros::aoc_profile;
use regex::Regex;

#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<isize> {
    Ok(text.lines().fold(2026, update_acc_from_line))
}

pub static REGEX_ACC_LEFT:  LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^acc = acc (?<operator>[+\-]) (?<number>\-?[0-9]+)$").unwrap());
pub static REGEX_ACC_RIGHT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^acc = (?<number>\-?[0-9]+) (?<operator>[+\-]) acc$").unwrap());
pub static REGEX_IF_ACC_LEFT:  LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^acc = acc (?<operator>[+\-]) (?<number>\-?[0-9]+) if acc (?<comparator>[<>]) (?<comparator_number>\-?[0-9]+)$").unwrap());
pub static REGEX_IF_ACC_RIGHT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^acc = (?<number>\-?[0-9]+) (?<operator>[+\-]) acc if acc (?<comparator>[<>]) (?<comparator_number>\-?[0-9]+)$").unwrap());

fn update_acc_from_line(acc: isize, line: &str) -> isize {
    if let Some(captures) = REGEX_ACC_LEFT.captures(line) {
        let number: isize = captures.name("number").unwrap().as_str().parse().unwrap();
        return if captures.name("operator").unwrap().as_str() == "+" {
            acc + number
        } else {
            acc - number
        }
    }

    if let Some(captures) = REGEX_ACC_RIGHT.captures(line) {
        let number: isize = captures.name("number").unwrap().as_str().parse().unwrap();
        return if captures.name("operator").unwrap().as_str() == "+" {
            number + acc
        } else {
            number - acc
        }
    }

    if let Some(captures) = REGEX_IF_ACC_LEFT.captures(line) {
        let comparator_number: isize = captures.name("comparator_number").unwrap().as_str().parse().unwrap();
        let compare_less: bool = captures.name("comparator").unwrap().as_str() == "<";

        if (compare_less && acc < comparator_number) || (!compare_less && acc > comparator_number) {
            let number: isize = captures.name("number").unwrap().as_str().parse().unwrap();
            return if captures.name("operator").unwrap().as_str() == "+" {
                acc + number
            } else {
                acc - number
            }
        }

        return acc
    }

    if let Some(captures) = REGEX_IF_ACC_RIGHT.captures(line) {
        let comparator_number: isize = captures.name("comparator_number").unwrap().as_str().parse().unwrap();
        let compare_less: bool = captures.name("comparator").unwrap().as_str() == "<";

        if (compare_less && acc < comparator_number) || (!compare_less && acc > comparator_number) {
            let number: isize = captures.name("number").unwrap().as_str().parse().unwrap();
            return if captures.name("operator").unwrap().as_str() == "+" {
                number + acc
            } else {
                number - acc
            }
        }

        return acc
    }
    panic!("no regex match for '{line}'");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: &str = include_str!("part1-example1.txt");
        assert_eq!(part1(EXAMPLE)?, 3545);
        Ok(())
    }

    #[test]
    fn test_acc_left() {
        assert_eq!(update_acc_from_line(1000, "acc = acc + 513"), 1513);
        assert_eq!(update_acc_from_line(1000, "acc = acc - 100"), 900);
        assert_eq!(update_acc_from_line(1000, "acc = acc - -100"), 1100);
    }
    #[test]
    fn test_acc_right() {
        assert_eq!(update_acc_from_line(1000, "acc = 513 + acc"), 1513);
        assert_eq!(update_acc_from_line(1000, "acc = 100 - acc"), -900);
        assert_eq!(update_acc_from_line(1000, "acc = -100 - acc"), -1100);
    }
    #[test]
    fn test_if_acc_left() {
        assert_eq!(update_acc_from_line(1000, "acc = acc + 513 if acc < 500"), 1000);
        assert_eq!(update_acc_from_line(1000, "acc = acc + 513 if acc > 500"), 1513);
    }
}
