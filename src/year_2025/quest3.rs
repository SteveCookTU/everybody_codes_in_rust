use crate::Quest;
use std::collections::{BTreeMap, BTreeSet};

pub struct Quest3;

impl Quest for Quest3 {
    fn num() -> u8 {
        3
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let set = input[0]
            .split(',')
            .map(|s| s.parse::<u32>().unwrap())
            .collect::<BTreeSet<_>>();
        set.into_iter().sum::<u32>().to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let set = input[0]
            .split(',')
            .map(|s| s.parse::<u32>().unwrap())
            .collect::<BTreeSet<_>>();
        set.into_iter().take(20).sum::<u32>().to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let mut map = BTreeMap::new();
        input[0]
            .split(',')
            .map(|s| s.parse::<u32>().unwrap())
            .for_each(|s| {
                map.entry(s).and_modify(|e| *e += 1).or_insert(1);
            });
        let mut sets = 0;
        while map.values().any(|i| i > &0) {
            for (_, v) in map.iter_mut() {
                if *v > 0 {
                    *v -= 1;
                }
            }
            sets += 1;
        }
        sets.to_string()
    }
}
