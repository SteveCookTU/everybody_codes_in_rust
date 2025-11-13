use crate::Quest;
use itertools::Itertools;

pub struct Quest8;

impl Quest for Quest8 {
    fn num() -> u8 {
        8
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let nums = input[0]
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        nums.windows(2)
            .filter(|w| w[0].abs_diff(w[1]) == 16)
            .count()
            .to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let nums = input[0]
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        (1..nums.len())
            .rfold(0, |acc, i| {
                let min = nums[i].min(nums[i - 1]);
                let max = nums[i].max(nums[i - 1]);
                let intersecting = nums[..i]
                    .windows(2)
                    .filter(|w| {
                        let contains_first = (min + 1..max).contains(&w[0]);
                        let contains_second = (min + 1..max).contains(&w[1]);
                        ![min, max].contains(&w[0])
                            && ![min, max].contains(&w[1])
                            && contains_first ^ contains_second
                    })
                    .count();
                acc + intersecting
            })
            .to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let nums = input[0]
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        let max = (1..=256)
            .combinations(2)
            .map(|c| {
                let min = c[0].min(c[1]);
                let max = c[0].max(c[1]);
                nums.windows(2)
                    .filter(|w| {
                        let contains_first = (min + 1..max).contains(&w[0]);
                        let contains_second = (min + 1..max).contains(&w[1]);
                        ([min, max].contains(&w[0]) && [min, max].contains(&w[1]))
                            || (![min, max].contains(&w[0])
                                && ![min, max].contains(&w[1])
                                && contains_first ^ contains_second)
                    })
                    .count()
            })
            .max()
            .unwrap();
        max.to_string()
    }
}
