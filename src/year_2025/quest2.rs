use crate::Quest;
use std::ops::{Add, Div, Mul};

pub struct Quest2;

impl Quest for Quest2 {
    fn num() -> u8 {
        2
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let nums = input[0]
            .trim_start_matches("A=[")
            .trim_end_matches("]")
            .split_once(",")
            .unwrap();
        let a = ComplexNumber {
            a: nums.0.parse().unwrap(),
            b: nums.1.parse().unwrap(),
        };
        let tens = ComplexNumber { a: 10, b: 10 };
        let mut result = ComplexNumber { a: 0, b: 0 };
        for _ in 0..3 {
            result = result * result;
            result = result / tens;
            result = result + a;
        }
        format!("[{},{}]", result.a, result.b)
    }

    fn part2(input: Vec<String>) -> String {
        let nums = input[0]
            .trim_start_matches("A=[")
            .trim_end_matches("]")
            .split_once(",")
            .unwrap();
        let a = ComplexNumber {
            a: nums.0.parse().unwrap(),
            b: nums.1.parse().unwrap(),
        };
        let mut result = vec![vec![false; 101]; 101];
        for x in 0..101 {
            'outer: for y in 0..101 {
                let mut temp = ComplexNumber { a: 0, b: 0 };
                let curr = ComplexNumber {
                    a: a.a + x * 10,
                    b: a.b + y * 10,
                };
                for _ in 0..100 {
                    temp = temp * temp;
                    temp = temp
                        / ComplexNumber {
                            a: 100000,
                            b: 100000,
                        };
                    temp = temp + curr;
                    if !(-1000000..=1000000).contains(&temp.a)
                        || !(-1000000..=1000000).contains(&temp.b)
                    {
                        continue 'outer;
                    }
                }
                result[x as usize][y as usize] = true;
            }
        }
        let num_set = result.iter().flatten().filter(|&&x| x).count();
        let image = result
            .into_iter()
            .map(|l| {
                l.into_iter()
                    .map(|b| if b { 'x' } else { '.' })
                    .collect::<String>()
            })
            .collect::<Vec<String>>()
            .join("\n");
        format!("{}\n{}", num_set, image)
    }

    fn part3(input: Vec<String>) -> String {
        let nums = input[0]
            .trim_start_matches("A=[")
            .trim_end_matches("]")
            .split_once(",")
            .unwrap();
        let a = ComplexNumber {
            a: nums.0.parse().unwrap(),
            b: nums.1.parse().unwrap(),
        };
        let mut result = vec![vec![false; 1001]; 1001];
        for x in 0..1001 {
            'outer: for y in 0..1001 {
                let mut temp = ComplexNumber { a: 0, b: 0 };
                let curr = ComplexNumber {
                    a: a.a + x,
                    b: a.b + y,
                };
                for _ in 0..100 {
                    temp = temp * temp;
                    temp = temp
                        / ComplexNumber {
                            a: 100000,
                            b: 100000,
                        };
                    temp = temp + curr;
                    if !(-1000000..=1000000).contains(&temp.a)
                        || !(-1000000..=1000000).contains(&temp.b)
                    {
                        continue 'outer;
                    }
                }
                result[x as usize][y as usize] = true;
            }
        }
        let num_set = result.iter().flatten().filter(|&&x| x).count();
        let image = result
            .into_iter()
            .map(|l| {
                l.into_iter()
                    .map(|b| if b { 'x' } else { '.' })
                    .collect::<String>()
            })
            .collect::<Vec<String>>()
            .join("\n");
        format!("{}\n{}", num_set, image)
    }
}

#[derive(Copy, Clone)]
struct ComplexNumber {
    a: i64,
    b: i64,
}

impl Add<ComplexNumber> for ComplexNumber {
    type Output = ComplexNumber;

    fn add(self, rhs: ComplexNumber) -> Self::Output {
        Self::Output {
            a: self.a + rhs.a,
            b: self.b + rhs.b,
        }
    }
}

impl Mul<ComplexNumber> for ComplexNumber {
    type Output = ComplexNumber;
    fn mul(self, other: ComplexNumber) -> Self::Output {
        Self::Output {
            a: self.a * other.a - self.b * other.b,
            b: self.a * other.b + self.b * other.a,
        }
    }
}

impl Div<ComplexNumber> for ComplexNumber {
    type Output = ComplexNumber;

    fn div(self, rhs: ComplexNumber) -> Self::Output {
        Self::Output {
            a: self.a / rhs.a,
            b: self.b / rhs.b,
        }
    }
}
