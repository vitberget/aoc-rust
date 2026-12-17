use aoc_procmacros::aoc_profile;

use crate::challange::Challenge;

/*
0
2 1
4 3 2
6 5 4 3
8 7 6 5 4
10 9 8 7 6 5

      0
     2 1
    4 3 2
   6 5 4 3
  8 7 6 5 4
10 9 8 7 6 5

           0
         2 1
       4 3 2
     6 5 4 3
   8 7 6 5 4
10 9 8 7 6 5

a 
b c 
d e a 
c b e d 
c c a e d 
e b c a e c 
d e b c a a c 
c d e b c d e a 
c c
*/

#[aoc_profile]
pub fn part2(challenge: &Challenge, add_the_delta: bool) -> anyhow::Result<String> {
    let start = challenge.password_start;
    let start = if add_the_delta { start + 100_000_000_000_000 } else { start };

    Ok((0..challenge.password_len)
        .map(|n| start + n - 1)
        .map(|n| get_char_at(n, challenge.seed))
        .collect())
}

fn get_char_at(number: usize, seed: &str) -> char {
    match seed.chars().nth(number) {
        Some(char) => char,

        None => {
            let number = number - seed.len();

            let row = find_triangle_row(number);
            let col = number - triangle_num(row);

            let next = get_next(row, col);

            match seed.chars().nth(next) {
                Some(char) => char,
                None => get_char_at(next, seed)
            }
        }
    }
}

fn get_next(row: usize, col: usize) -> usize {
    row * 2 - col 
}

fn find_triangle_row(number: usize) -> usize {
    ((8 * number + 1 ).isqrt() - 1) / 2
}

fn triangle_num(row: usize) -> usize {
    (row * (row + 1)) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_no_delta() -> anyhow::Result<()> {
        const EXAMPLE: Challenge = Challenge {
            seed: "abcde",
            password_start: 60,
            password_len: 8
        };
        assert_eq!(part2(&EXAMPLE, false)?, "dceacbed");
        Ok(())
    }

    #[test]
    fn test_example_with_delta() -> anyhow::Result<()> {
        const EXAMPLE: Challenge = Challenge {
            seed: "abcde",
            password_start: 60,
            password_len: 8
        };
        assert_eq!(part2(&EXAMPLE, true)?, "edebcaac");
        Ok(())
    }
}
