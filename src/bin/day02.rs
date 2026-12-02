use std::cmp::Ordering;

aoc2026::main!("../../assets/day02.txt");

const PATTERN: &[u8; 6] = b"roygbv";

fn part1(input: &str) -> u32 {
    let input = input
        .lines()
        .next()
        .unwrap()
        .as_bytes()
        .into_iter()
        .map(|c| PATTERN.iter().position(|e| e == c).unwrap() as u32)
        .collect::<Vec<_>>();

    input
        .iter()
        .fold((0, 0), |(acc, prev), &i| {
            if prev > i {
                (acc + PATTERN.len() as u32 - prev + i, i)
            } else if prev == i {
                (acc + PATTERN.len() as u32, i)
            } else {
                (acc + (i - prev), i)
            }
        })
        .0
}

fn part2(input: &str) -> u32 {
    let mut input = input
        .lines()
        .next()
        .unwrap()
        .as_bytes()
        .into_iter()
        .map(|c| PATTERN.iter().position(|e| e == c).unwrap() as u32)
        .collect::<Vec<_>>();

    input.sort_unstable_by(|a, b| {
        if a == &0 {
            Ordering::Less
        } else if b == &0 {
            Ordering::Greater
        } else {
            b.cmp(a)
        }
    });

    input
        .iter()
        .fold((0, 0), |(acc, prev), &i| {
            if prev > i {
                (acc + PATTERN.len() as u32 - prev + i, i)
            } else if prev == i {
                (acc + PATTERN.len() as u32, i)
            } else {
                (acc + (i - prev), i)
            }
        })
        .0
}

aoc2026::test!(
    "\
obbvb
",
    16,
    "\
vrvbvg
",
    33
);
