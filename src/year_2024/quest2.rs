use crate::Quest;

pub struct Quest2;

impl Quest for Quest2 {
    fn num() -> u8 {
        2
    }

    fn year() -> u16 {
        2024
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        input[0]
            .trim_start_matches("WORDS:")
            .split(',')
            .map(|word| {
                input[2]
                    .as_bytes()
                    .windows(word.len())
                    .filter(|&win| win == word.as_bytes())
                    .count()
            })
            .sum::<usize>()
            .to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let max = input[2..].iter().map(|word| word.len()).max().unwrap();
        let mut used = vec![vec![false; max]; input.len() - 2];
        input[0]
            .trim_start_matches("WORDS:")
            .split(',')
            .flat_map(|w| {
                (0..2).map(|i| {
                    if i == 0 {
                        w.to_string()
                    } else {
                        w.chars().rev().collect::<String>()
                    }
                })
            })
            .for_each(|word| {
                input[2..].iter().enumerate().for_each(|(i, line)| {
                    line.as_bytes()
                        .windows(word.len())
                        .enumerate()
                        .for_each(|(j, win)| {
                            if win == word.as_bytes() {
                                used[i][j..j + word.len()]
                                    .iter_mut()
                                    .for_each(|x| *x = true);
                            }
                        })
                })
            });

        used.into_iter()
            .flatten()
            .filter(|&win| win)
            .count()
            .to_string()
    }

    fn part3(input: Vec<String>) -> String {
        String::new()
    }
}
