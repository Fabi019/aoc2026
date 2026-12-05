use std::collections::{HashSet, VecDeque};

aoc2026::main!("../../assets/day05.txt");

#[derive(Debug)]
enum Op {
    Num(u32),
    Mul(u32),
    Div(u32),
    Rep { from: String, to: String },
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, other: u32) -> u32 {
        match self {
            Self::Num(n) => other * 10 + n,
            Self::Mul(n) => other * n,
            Self::Div(n) => other / n,
            Self::Rep { from, to } => other.to_string().replace(from, to).parse::<u32>().unwrap(),
            Self::Oct => format!("{other:o}").parse::<u32>().unwrap(),
            Self::Bksp => (other - (other % 10)) / 10,
        }
    }
}

impl From<&str> for Op {
    fn from(value: &str) -> Self {
        if let Ok(n) = value.parse::<u32>() {
            return Self::Num(n);
        } else if value.starts_with("*") {
            return Self::Mul(value[1..].parse::<u32>().unwrap());
        } else if value.starts_with("/") {
            return Self::Div(value[1..].parse::<u32>().unwrap());
        } else if let Some((first, second)) = value.split_once("->") {
            return Self::Rep {
                from: first.to_owned(),
                to: second.to_owned(),
            };
        } else if value == "oct" {
            return Self::Oct;
        } else if value == "bksp" {
            return Self::Bksp;
        }
        unreachable!()
    }
}

fn collect(ops: &[Op], max_it: u32) -> HashSet<u32> {
    let mut numbers = HashSet::new();
    let mut queue = VecDeque::<(u32, u32)>::new();
    queue.push_back((0, 0));

    while let Some((current, i)) = queue.pop_front() {
        if !numbers.insert(current) {
            continue;
        }
        for op in ops {
            let n = op.apply(current);
            if n >= 10000 || i + 1 > max_it {
                continue;
            }
            queue.push_back((n, i + 1));
        }
    }

    numbers
}

fn part1(input: &str) -> u32 {
    let ops = input
        .split_whitespace()
        .map(|o| Op::from(&o[1..o.len() - 1]))
        .collect::<Vec<_>>();

    let numbers = collect(&ops, 3);
    numbers.iter().sum()
}

fn part2(input: &str) -> u32 {
    let ops = input
        .split_whitespace()
        .map(|o| Op::from(&o[1..o.len() - 1]))
        .collect::<Vec<_>>();

    let numbers = collect(&ops, u32::MAX);
    numbers.iter().sum()
}

aoc2026::test!(
    "\
[9] [*9] [/2] [1->9] [oct] [bksp]
",
    4268,
    35332647
);
