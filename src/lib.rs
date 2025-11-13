pub mod story1;
pub mod year_2024;
pub mod year_2025;

use std::fs::OpenOptions;
use std::io::Read;
use std::time::Instant;

fn get_inputs(
    quest: u8,
    year: u16,
    story: Option<usize>,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let folder = if let Some(story) = story {
        format!("story{}", story)
    } else {
        format!("{}", year)
    };

    let mut file = OpenOptions::new()
        .read(true)
        .open(format!("./inputs/{}/{}_1.txt", folder, quest))
        .unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let p1 = input.lines().map(String::from).collect::<Vec<_>>();

    let mut file = OpenOptions::new()
        .read(true)
        .open(format!("./inputs/{}/{}_2.txt", folder, quest))
        .unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let p2 = input.lines().map(String::from).collect::<Vec<_>>();

    let mut file = OpenOptions::new()
        .read(true)
        .open(format!("./inputs/{}/{}_3.txt", folder, quest))
        .unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let p3 = input.lines().map(String::from).collect::<Vec<_>>();
    (p1, p2, p3)
}

pub trait Quest {
    fn num() -> u8;
    fn year() -> u16;
    fn story() -> Option<usize>;
    fn run() -> (String, String, String) {
        let (p1, p2, p3) = get_inputs(Self::num(), Self::year(), Self::story());
        let mut time = Instant::now();
        let p1 = Self::part1(p1);
        let mut elapsed = time.elapsed();
        println!(
            "P1: {}s - {}ms - {}µs - {}ns",
            time.elapsed().as_secs_f64(),
            elapsed.as_millis(),
            elapsed.as_micros(),
            elapsed.as_nanos()
        );
        time = Instant::now();
        let p2 = Self::part2(p2);
        elapsed = time.elapsed();
        println!(
            "P2: {}s - {}ms - {}µs - {}ns",
            time.elapsed().as_secs_f64(),
            elapsed.as_millis(),
            elapsed.as_micros(),
            elapsed.as_nanos()
        );
        time = Instant::now();
        let p3 = Self::part3(p3);
        elapsed = time.elapsed();
        println!(
            "P3: {}s - {}ms - {}µs - {}ns",
            time.elapsed().as_secs_f64(),
            elapsed.as_millis(),
            elapsed.as_micros(),
            elapsed.as_nanos()
        );
        (p1, p2, p3)
    }
    fn part1(input: Vec<String>) -> String;
    fn part2(input: Vec<String>) -> String;
    fn part3(input: Vec<String>) -> String;
}
