use aoc_procmacros::aoc_profile;

use crate::challange::Challenge;

#[aoc_profile]
pub fn part1(challange: &Challenge) -> anyhow::Result<String> {
    let grown = grow_seed(challange);
    Ok(grown[(challange.password_start - 1)..(challange.password_start+challange.password_len-1)].to_string())
}

pub fn grow_seed(challange: &Challenge) -> String {
    let mut seed: String = challange.seed.to_string();

    for step in 1..(challange.password_start + challange.password_len) {
        if seed.len() > challange.password_start + challange.password_len { return seed; }

        let tmp = &seed[(step-1)..(step - 1 + step)].to_string();
        tmp.chars()
            .rev()
            .for_each(|c| seed.push(c));
        // seed.push_str(&tmp);

    }
    
    "Error".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: Challenge = Challenge {
            seed: "abcde",
            password_start: 60,
            password_len: 8
        };
        let result = part1(&EXAMPLE)?;
        assert_eq!(result, "dceacbed");
        Ok(())
    }
}
