use crate::Quest;

pub struct Quest4;

impl Quest for Quest4 {
    fn num() -> u8 {
        4
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let mut mult = 1.0;
        let nums = input
            .into_iter()
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<f64>>();
        for num in nums.windows(2) {
            mult *= num[0] / num[1];
        }
        ((2025.0 * mult) as u64).to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let mut mult = 1.0;
        let nums = input
            .into_iter()
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<f64>>();
        for num in nums.windows(2) {
            mult *= num[0] / num[1];
        }
        ((10000000000000.0 / mult).ceil() as u64).to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let mut mult = 1.0;
        let len = input.len();
        let first = input[0].parse::<f64>().unwrap();
        let last = input[len - 1].parse::<f64>().unwrap();
        let mut nums = input
            .into_iter()
            .take(len - 1)
            .skip(1)
            .flat_map(|s| {
                let mut split = s.split('|').map(|l| l.parse::<f64>().unwrap());
                [split.next().unwrap(), split.next().unwrap()]
            })
            .collect::<Vec<f64>>();
        nums.insert(0, first);
        nums.push(last);
        for num in nums.chunks(2) {
            mult *= num[0] / num[1];
        }
        ((100.0 * mult) as u64).to_string()
    }
}
