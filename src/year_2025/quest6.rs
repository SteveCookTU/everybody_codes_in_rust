use crate::Quest;
use rayon::prelude::*;
use std::iter;

pub struct Quest6;

impl Quest for Quest6 {
    fn num() -> u8 {
        6
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let mut mentors = [0; 26];
        let mut sum = 0;
        input[0].chars().for_each(|c| {
            if c.eq_ignore_ascii_case(&'a') {
                if c.is_ascii_uppercase() {
                    mentors[(c as u8 - b'A') as usize] += 1;
                } else {
                    let mentor = c as u8 - b'a';
                    sum += mentors[mentor as usize];
                }
            }
        });
        sum.to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let mut mentors = [0; 26];
        let mut sum = 0;
        input[0].chars().for_each(|c| {
            if c.is_ascii_uppercase() {
                mentors[(c as u8 - b'A') as usize] += 1;
            } else {
                let mentor = c as u8 - b'a';
                sum += mentors[mentor as usize];
            }
        });
        sum.to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let iter = iter::repeat_n(&input[0], 1000)
            .cloned()
            .collect::<Vec<_>>()
            .join("");
        let sum = (0..iter.len())
            .into_par_iter()
            .filter_map(|i| {
                let c = char::from(iter.as_bytes()[i]);
                if c.is_ascii_lowercase() {
                    let max = if i + 1000 >= iter.len() {
                        iter.len() - 1
                    } else {
                        i + 1000
                    };
                    let min = i.saturating_sub(1000);
                    let mut count = 0;
                    if i != 0 {
                        count += iter.as_bytes()[min..i]
                            .iter()
                            .filter(|b| {
                                let c2 = char::from(**b);
                                c2.is_ascii_uppercase() && c2.to_ascii_lowercase() == c
                            })
                            .count();
                    }
                    if i != iter.len() - 1 {
                        count += iter.as_bytes()[i + 1..=max]
                            .iter()
                            .filter(|b| {
                                let c2 = char::from(**b);
                                c2.is_ascii_uppercase() && c2.to_ascii_lowercase() == c
                            })
                            .count();
                    }
                    Some(count)
                } else {
                    None
                }
            })
            .sum::<usize>();
        sum.to_string()
    }
}
