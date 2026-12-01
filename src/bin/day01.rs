use std::collections::HashMap;

aoc2026::main!("../../assets/day01.txt");

fn part1(input: &str) -> u32 {
    let input = input.lines().map(|l| l.parse::<u32>().unwrap());
    let occurences = input.fold(HashMap::new(), |mut acc, x| {
        *acc.entry(x).or_insert(0) += 1;
        acc
    });
    let mut occurences = occurences.iter().collect::<Vec<_>>();
    occurences.sort_unstable_by_key(|e| -e.1);
    occurences.iter().take(3).map(|e| e.0).product()
}

fn part2(input: &str) -> u32 {
    let input = input.lines().map(|l| l.parse::<u32>().unwrap());
    let occurences = input.fold(HashMap::new(), |mut acc, x| {
        *acc.entry(x).or_insert(0) += 1;
        acc
    });
    let mut occurences = occurences.iter().collect::<Vec<_>>();
    occurences.sort_unstable_by_key(|e| e.1);
    occurences.iter().take(3).map(|e| e.0).product()
}

aoc2026::test!(
    "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
    186276,
    193050
);
