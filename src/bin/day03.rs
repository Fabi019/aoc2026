use std::collections::HashSet;

aoc2026::main!("../../assets/day03.txt");

fn part1(input: &str) -> u32 {
    let input =
        input
            .lines()
            .map(|l| l.as_bytes())
            .enumerate()
            .fold(HashSet::new(), |mut acc, (y, l)| {
                for (x, e) in l.iter().enumerate() {
                    if e == &b'#' {
                        acc.insert((x as usize, y as usize));
                    }
                }
                acc
            });

    let mut count = 0;
    for &(x, y) in &input {
        for h in input.iter().filter(|t| t.1 == y && t.0 > x) {
            let dist = h.0 - x;
            if input.contains(&(x, y + dist)) && input.contains(&(x + dist, y + dist)) {
                count += 1;
            }
        }
    }
    count
}

fn part2(input: &str) -> u32 {
    let input =
        input
            .lines()
            .map(|l| l.as_bytes())
            .enumerate()
            .fold(HashSet::new(), |mut acc, (y, l)| {
                for (x, e) in l.iter().enumerate() {
                    if e == &b'#' {
                        acc.insert((x as usize, y as usize));
                    }
                }
                acc
            });

    let mut count = 0;
    for &(x, y) in &input {
        for h in input.iter().filter(|t| t.1 == y && t.0 > x) {
            let dist = h.0 - x;
            if input.contains(&(x, y + dist)) && input.contains(&(x + dist, y + dist)) {
                count += 1;
            }
        }

        for r in input.iter().filter(|t| t.1 > y && t.0 > x) {
            let dx = r.0 - x;
            let dy = r.1 - y;

            if r.0 < dy || x < dy {
                continue;
            }

            let bottom = (r.0 - dy, r.1 + dx);
            let left = (x - dy, y + dx);

            if input.contains(&bottom) && input.contains(&left) {
                count += 1;
            }
        }
    }
    count
}

aoc2026::test!(
    "\
#.#.#
.....
#.#.#
.....
#.#.#
",
    5,
    "\
#.###
.##.#
##.##
.#.#.
.##.#
    ",
    5
);
