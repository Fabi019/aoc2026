aoc2026::main!("../../assets/day08.txt");

const SEED: &str = "Seed: ";
const START: &str = "Password start: ";
const LEN: &str = "Password length: ";

fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix(SEED).unwrap();
    let start = lines.next().unwrap().strip_prefix(START).unwrap();
    let start = start.parse::<usize>().unwrap();
    let len = lines.next().unwrap().strip_prefix(LEN).unwrap();
    let len = len.parse::<usize>().unwrap();

    let mut password = String::from(seed);
    for step in 0usize.. {
        if password.len() >= start + len {
            break;
        }
        let addition = &password[step..step + step + 1].to_owned();
        password += &addition.chars().rev().collect::<String>();
    }

    password[start - 1..start + len - 1].to_owned()
}

fn resolve(position: usize, seed: &[u8]) -> u8 {
    if position - 1 < seed.len() {
        return seed[position - 1];
    }

    let mut current = seed.len();
    let mut step = 0;
    while current < position {
        step += 1;
        current += step;
    }

    resolve(step + (current - position), seed)
}

fn part2(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix(SEED).unwrap();
    let start = lines.next().unwrap().strip_prefix(START).unwrap();
    let start = 100000000000000 + start.parse::<usize>().unwrap();
    let len = lines.next().unwrap().strip_prefix(LEN).unwrap();
    let len = len.parse::<usize>().unwrap();

    let mut password = String::new();
    for pos in start..start + len {
        let chr = resolve(pos, seed.as_bytes()) as char;
        password.push(chr);
    }

    password
}

aoc2026::test!(
    "\
Seed: abcde
Password start: 60
Password length: 8
",
    "dceacbed",
    "edebcaac"
);
