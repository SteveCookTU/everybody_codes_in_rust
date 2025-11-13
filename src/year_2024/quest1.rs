use crate::Quest;

pub struct Quest1;

impl Quest for Quest1 {
    fn num() -> u8 {
        1
    }

    fn year() -> u16 {
        2024
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        input[0]
            .chars()
            .map(bug_to_potions)
            .sum::<u32>()
            .to_string()
    }

    fn part2(input: Vec<String>) -> String {
        input[0]
            .as_bytes()
            .chunks_exact(2)
            .map(bug_pairs_to_potions)
            .sum::<u32>()
            .to_string()
    }

    fn part3(input: Vec<String>) -> String {
        input[0]
            .as_bytes()
            .chunks_exact(3)
            .map(bug_triples_to_potions)
            .sum::<u32>()
            .to_string()
    }
}

fn bug_to_potions(c: char) -> u32 {
    match c {
        'A' | 'x' => 0,
        'B' => 1,
        'C' => 3,
        'D' => 5,
        _ => unreachable!(),
    }
}

fn bug_pairs_to_potions(c: &[u8]) -> u32 {
    let mut total = 0;
    if !c.contains(&b'x') {
        total += 2;
    }
    total += bug_to_potions(char::from(c[0])) + bug_to_potions(char::from(c[1]));
    total
}

fn bug_triples_to_potions(c: &[u8]) -> u32 {
    let mut total = 0;
    let x_count = c.iter().filter(|&&c| c == b'x').count() as u32;
    if x_count == 1 {
        total += 2;
    } else if x_count == 0 {
        total += 6;
    }
    total += bug_to_potions(char::from(c[0]))
        + bug_to_potions(char::from(c[1]))
        + bug_to_potions(char::from(c[2]));
    total
}
