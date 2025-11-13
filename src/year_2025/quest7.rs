use crate::Quest;
use std::collections::{HashMap, HashSet};

pub struct Quest7;

impl Quest for Quest7 {
    fn num() -> u8 {
        7
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let names = input[0].split(",").collect::<Vec<_>>();
        let map = input[2..]
            .iter()
            .map(|s| {
                let (c, next) = s.split_once(" > ").unwrap();
                (
                    c.chars().next().unwrap(),
                    next.split(",")
                        .map(|s| s.chars().next().unwrap())
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<HashMap<_, _>>();

        names
            .iter()
            .find(|&&n| {
                n.as_bytes().windows(2).all(|w| {
                    map.get(&char::from(w[0]))
                        .unwrap()
                        .contains(&char::from(w[1]))
                })
            })
            .unwrap()
            .to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let names = input[0].split(",").collect::<Vec<_>>();
        let map = input[2..]
            .iter()
            .map(|s| {
                let (c, next) = s.split_once(" > ").unwrap();
                (
                    c.chars().next().unwrap(),
                    next.split(",")
                        .map(|s| s.chars().next().unwrap())
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<HashMap<_, _>>();

        names
            .iter()
            .enumerate()
            .filter_map(|(i, &n)| {
                if n.as_bytes().windows(2).all(|w| {
                    map.get(&char::from(w[0]))
                        .unwrap()
                        .contains(&char::from(w[1]))
                }) {
                    Some(i + 1)
                } else {
                    None
                }
            })
            .sum::<usize>()
            .to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let map = input[2..]
            .iter()
            .map(|s| {
                let (c, next) = s.split_once(" > ").unwrap();
                (
                    c.chars().next().unwrap(),
                    next.split(",")
                        .map(|s| s.chars().next().unwrap())
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<HashMap<_, _>>();

        let mut stack = input[0]
            .split(',')
            .filter_map(|s| {
                if s.as_bytes().windows(2).all(|w| {
                    map.get(&char::from(w[0]))
                        .unwrap()
                        .contains(&char::from(w[1]))
                }) {
                    Some(s.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        let mut set = HashSet::new();
        while let Some(curr) = stack.pop() {
            if (7..=11).contains(&curr.len()) {
                set.insert(curr.clone());
            }
            if curr.len() < 11
                && let Some(chars) = map.get(&curr.chars().last().unwrap())
            {
                for &c in chars {
                    stack.push(format!("{}{}", curr, c));
                }
            }
        }
        set.len().to_string()
    }
}
