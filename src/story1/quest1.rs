use crate::Quest;
use std::collections::VecDeque;

pub struct Quest1;

impl Quest for Quest1 {
    fn num() -> u8 {
        1
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        Some(1)
    }

    fn part1(input: Vec<String>) -> String {
        let mut max = u64::MIN;
        for line in input {
            let mut nums = line.split(' ').map(|s| s[2..].parse::<u32>().unwrap());
            let a = nums.next().unwrap();
            let b = nums.next().unwrap();
            let c = nums.next().unwrap();
            let x = nums.next().unwrap();
            let y = nums.next().unwrap();
            let z = nums.next().unwrap();
            let m = nums.next().unwrap();
            let num = eni(a, x, m) + eni(b, y, m) + eni(c, z, m);
            max = max.max(num);
        }
        max.to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let mut max = u64::MIN;
        for line in input {
            let mut nums = line.split(' ').map(|s| s[2..].parse::<u64>().unwrap());
            let a = nums.next().unwrap();
            let b = nums.next().unwrap();
            let c = nums.next().unwrap();
            let x = nums.next().unwrap();
            let y = nums.next().unwrap();
            let z = nums.next().unwrap();
            let m = nums.next().unwrap();
            let num = eni_5(a, x, m) + eni_5(b, y, m) + eni_5(c, z, m);
            max = max.max(num);
        }
        max.to_string()
    }

    fn part3(input: Vec<String>) -> String {
        String::new()
    }
}

fn eni(n: u32, exp: u32, modu: u32) -> u64 {
    let mut score = 1;
    let mut remainders = Vec::new();
    for _ in 0..exp {
        score = score * n % modu;
        remainders.push(score);
    }
    remainders
        .into_iter()
        .rev()
        .map(|s| s.to_string())
        .collect::<String>()
        .parse::<u64>()
        .unwrap()
}

fn eni_5(n: u64, exp: u64, modu: u64) -> u64 {
    let mut score = 1;
    let mut remainders = VecDeque::new();
    for _ in 0..exp {
        score = score * n % modu;
        remainders.push_front(score);
        if remainders.len() > 5 {
            remainders.pop_back();
        }
    }
    remainders
        .into_iter()
        .map(|s| s.to_string())
        .collect::<String>()
        .parse::<u64>()
        .unwrap()
}
