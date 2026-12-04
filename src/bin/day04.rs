aoc2026::main!("../../assets/day04.txt");

fn evaluate(pat_a: &[u8], pat_b: &[u8]) -> Option<Vec<u8>> {
    let mut result = Vec::new();
    for (a, b) in pat_a.iter().zip(pat_b) {
        if a == b {
            result.push(*a);
        } else if a == &b'?' {
            result.push(*b);
        } else if b == &b'?' {
            result.push(*a);
        } else {
            return None;
        }
    }
    Some(result)
}

fn part1(input: &str) -> u32 {
    let mut total = 0;

    'line: for line in input.lines() {
        if line.as_bytes().iter().filter(|p| p == &&b'?').count() >= line.len() - 1 {
            total += 1;
            continue;
        }

        'inst: for i_len in 1..line.len() {
            let mut chunks = line.as_bytes().chunks(i_len);
            let mut first = chunks.next().unwrap().to_vec();
            for chunk in chunks {
                let Some(result) = evaluate(&first, chunk) else {
                    continue 'inst;
                };
                first = result;
            }
            total += i_len as u32;
            continue 'line;
        }

        total += line.len() as u32;
    }

    total
}

fn part2(input: &str) -> u32 {
    let line = input.lines().collect::<Vec<_>>().join("");

    'inst: for i_len in 1..line.len() {
        let mut chunks = line.as_bytes().chunks(i_len);
        let first = chunks.next().unwrap();
        for chunk in chunks {
            let Some(_) = evaluate(&first, chunk) else {
                continue 'inst;
            };
        }
        return i_len as u32;
    }

    line.len() as u32
}

aoc2026::test!(
    "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
    16,
    "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
",
    16
);
