use crate::Quest;

pub struct Quest1;

impl Quest for Quest1 {
    fn num() -> u8 {
        1
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        let names = input[0].split(',').collect::<Vec<_>>();
        let moves = input[2].split(',').collect::<Vec<_>>();

        let mut index: usize = 0;
        for m in moves {
            let num = (m.as_bytes()[1] - b'0') as usize;
            match m.as_bytes()[0] {
                b'L' => index = index.saturating_sub(num),
                b'R' => index = (index + num).clamp(0, names.len()),
                _ => unreachable!(),
            }
        }
        names[index].to_string()
    }

    fn part2(input: Vec<String>) -> String {
        let names = input[0].split(',').collect::<Vec<_>>();
        let moves = input[2].split(',').collect::<Vec<_>>();

        let mut index: usize = 0;
        for m in moves {
            let num = m[1..].parse::<usize>().unwrap();
            match m.as_bytes()[0] {
                b'L' => {
                    if num > index {
                        index = names.len() - (num - index);
                    } else {
                        index -= num;
                    }
                }
                b'R' => {
                    if num + index >= names.len() {
                        index = num - (names.len() - index);
                    } else {
                        index += num;
                    }
                }
                _ => unreachable!(),
            }
        }

        names[index].to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let mut names = input[0].split(',').collect::<Vec<_>>();
        let moves = input[2].split(',').collect::<Vec<_>>();
        let len = names.len();
        for m in moves {
            let num = m[1..].parse::<usize>().unwrap() % names.len();
            match m.as_bytes()[0] {
                b'L' => {
                    names.swap(0, len - num);
                }
                b'R' => {
                    names.swap(0, num);
                }
                _ => unreachable!(),
            }
        }

        names[0].to_string()
    }
}
