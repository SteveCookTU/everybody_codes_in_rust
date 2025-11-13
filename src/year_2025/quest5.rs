use crate::Quest;
use std::cmp::Ordering;
use std::str::FromStr;

pub struct Quest5;

impl Quest for Quest5 {
    fn num() -> u8 {
        5
    }

    fn year() -> u16 {
        2025
    }

    fn story() -> Option<usize> {
        None
    }

    fn part1(input: Vec<String>) -> String {
        format!("{}", input[0].parse::<Sword>().unwrap().quality())
    }

    fn part2(input: Vec<String>) -> String {
        let (min, max) = input
            .into_iter()
            .map(|s| s.parse::<Sword>().unwrap().quality())
            .fold((u64::MAX, 0), |(mut min, mut max), num| {
                min = min.min(num);
                max = max.max(num);
                (min, max)
            });
        (max - min).to_string()
    }

    fn part3(input: Vec<String>) -> String {
        let mut swords = input
            .into_iter()
            .map(|s| s.parse::<Sword>().unwrap())
            .collect::<Vec<_>>();
        swords.sort_unstable();
        swords.reverse();
        swords
            .into_iter()
            .enumerate()
            .map(|(i, sword)| (i + 1) * sword.id)
            .sum::<usize>()
            .to_string()
    }
}

struct Sword {
    id: usize,
    root: Box<SpineSegment>,
}

impl Sword {
    fn quality(&self) -> u64 {
        let mut nums = Vec::new();
        let mut root = Some(&*self.root);
        while let Some(node) = root {
            nums.push(node.center.to_string());
            root = node.next.as_deref();
        }
        nums.join("").parse::<u64>().unwrap()
    }

    fn cmp_spine(&self, other: &Self) -> Ordering {
        let mut s = Some(&*self.root);
        let mut r = Some(&*other.root);

        while let Some(se) = s
            && let Some(ot) = r
        {
            let ord = se.cmp(ot);
            if ord == Ordering::Equal {
                s = se.next.as_deref();
                r = ot.next.as_deref();
            } else {
                return ord;
            }
        }
        if s.is_none() && r.is_some() {
            Ordering::Less
        } else if s.is_some() && r.is_none() {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

impl FromStr for Sword {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, root) = s.split_once(':').unwrap();
        let new = Self {
            id: id.parse().unwrap(),
            root: Box::new(root.parse()?),
        };
        Ok(new)
    }
}

impl Eq for Sword {}

impl PartialEq<Self> for Sword {
    fn eq(&self, other: &Self) -> bool {
        self.quality() == other.quality() && self.root == other.root && self.id == other.id
    }
}

impl PartialOrd<Self> for Sword {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Sword {
    fn cmp(&self, other: &Self) -> Ordering {
        let s_q = self.quality();
        let o_q = other.quality();
        if s_q == o_q {
            let spine_ord = self.cmp_spine(other);
            if spine_ord == Ordering::Equal {
                self.id.cmp(&other.id)
            } else {
                spine_ord
            }
        } else {
            s_q.cmp(&o_q)
        }
    }
}

struct SpineSegment {
    left: Option<u32>,
    right: Option<u32>,
    center: u32,
    next: Option<Box<Self>>,
}

impl PartialEq<Self> for SpineSegment {
    fn eq(&self, other: &Self) -> bool {
        let mut s = Some(self);
        let mut r = Some(other);

        while let Some(se) = s
            && let Some(ot) = r
        {
            if se.checksum() != ot.checksum() {
                return false;
            }
            s = se.next.as_deref();
            r = ot.next.as_deref();
        }
        s.is_none() && r.is_none()
    }
}

impl Eq for SpineSegment {}

impl PartialOrd for SpineSegment {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SpineSegment {
    fn cmp(&self, other: &Self) -> Ordering {
        self.checksum().cmp(&other.checksum())
    }
}

impl SpineSegment {
    fn new(center: u32) -> Self {
        Self {
            left: None,
            right: None,
            center,
            next: None,
        }
    }

    fn checksum(&self) -> u32 {
        let left = if let Some(left) = self.left {
            left.to_string()
        } else {
            String::new()
        };
        let right = if let Some(right) = self.right {
            right.to_string()
        } else {
            String::new()
        };
        format!("{}{}{}", left, right, self.center).parse().unwrap()
    }
}

impl FromStr for SpineSegment {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.split(',')
            .map(|x| x.parse::<u32>().unwrap())
            .collect::<SpineSegment>())
    }
}

impl FromIterator<u32> for SpineSegment {
    fn from_iter<T: IntoIterator<Item = u32>>(iter: T) -> Self {
        let mut nums = iter.into_iter();
        let mut root = SpineSegment {
            left: None,
            right: None,
            center: nums.next().unwrap(),
            next: None,
        };
        for n in nums {
            let mut curr = Some(&mut root);
            while let Some(node) = curr {
                if n < node.center && node.left.is_none() {
                    node.left = Some(n);
                    break;
                } else if n > node.center && node.right.is_none() {
                    node.right = Some(n);
                    break;
                }
                if node.next.is_none() {
                    node.next = Some(Box::new(SpineSegment::new(n)));
                    break;
                } else {
                    curr = node.next.as_deref_mut();
                }
            }
        }
        root
    }
}
