aoc2026::main!("../../assets/day11.txt");

#[derive(Debug)]
enum Cond {
    Greater(i64),
    Smaller(i64),
    None,
}

impl From<&str> for Cond {
    fn from(value: &str) -> Self {
        if let Some((_, greater)) = value.split_once(" > ") {
            Cond::Greater(greater.parse::<i64>().unwrap())
        } else if let Some((_, smaller)) = value.split_once(" < ") {
            Cond::Smaller(smaller.parse::<i64>().unwrap())
        } else {
            Cond::None
        }
    }
}

impl Cond {
    fn check(&self, acc: i64) -> bool {
        match self {
            Cond::Greater(i) => &acc > i,
            Cond::Smaller(i) => &acc < i,
            Cond::None => true,
        }
    }

    fn check_range(&self, range: &Range) -> Option<Range> {
        let (start, end) = match self {
            Cond::Greater(j) => (range.start.max(j + 1), range.end),
            Cond::Smaller(j) => (range.start, range.end.min(j - 1)),
            Cond::None => return Some(range.clone()),
        };
        (start <= end).then_some(Range { start, end })
    }

    fn check_not_range(&self, range: &Range) -> Option<Range> {
        let (start, end) = match self {
            Cond::Greater(j) => (range.start, range.end.min(*j)),
            Cond::Smaller(j) => (range.start.max(*j), range.end),
            Cond::None => return None,
        };
        (start <= end).then_some(Range { start, end })
    }
}

#[derive(Debug)]
enum Inst {
    Pos(i64, Cond),
    Neg(i64, Cond),
}

impl Inst {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Inst::Pos(n, cond) if cond.check(acc) => acc + n,
            Inst::Neg(n, cond) if cond.check(acc) => n - acc,
            _ => acc,
        }
    }
}

impl From<&str> for Inst {
    fn from(value: &str) -> Self {
        let (inst, cond) = value.split_once(" if ").unwrap_or((value, ""));
        if let Some(n) = inst.strip_prefix("acc + ") {
            Inst::Pos(n.parse::<i64>().unwrap(), Cond::from(cond))
        } else if let Some(n) = inst.strip_suffix(" - acc") {
            Inst::Neg(n.parse::<i64>().unwrap(), Cond::from(cond))
        } else {
            unreachable!()
        }
    }
}

#[derive(Debug, Clone)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn offset(&self, n: i64) -> Range {
        Range {
            start: self.start + n,
            end: self.end + n,
        }
    }

    fn invert(&self) -> Range {
        Range {
            start: -self.end,
            end: -self.start,
        }
    }

    fn len(&self) -> u64 {
        self.start.abs_diff(self.end) + 1
    }
}

fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|l| Inst::from(&l[6..]))
        .fold(2026, |acc, inst| inst.apply(acc))
}

fn part2(input: &str) -> u64 {
    let insts = input
        .lines()
        .map(|l| Inst::from(&l[6..]))
        .collect::<Vec<_>>();

    let mut possible = Vec::new();
    possible.push(Range {
        start: 2026,
        end: 2026,
    });

    for inst in insts.iter().rev() {
        let mut new = Vec::new();
        for result in &possible {
            match inst {
                Inst::Pos(n, cond) => {
                    let expected = result.offset(-n);
                    if let Some(range) = cond.check_range(&expected) {
                        new.push(range);
                    }
                    if let Some(range) = cond.check_not_range(result) {
                        new.push(range);
                    }
                }
                Inst::Neg(n, cond) => {
                    let expected = result.invert().offset(*n);
                    if let Some(range) = cond.check_range(&expected) {
                        new.push(range);
                    }
                    if let Some(range) = cond.check_not_range(result) {
                        new.push(range);
                    }
                }
            }
        }

        new.sort_unstable_by_key(|r| r.start);
        possible.clear();

        for range in new {
            if let Some(prev) = possible.last_mut()
                && range.start <= prev.end + 1
            {
                prev.end = prev.end.max(range.end);
                continue;
            }
            possible.push(range);
        }
    }

    possible.iter().map(|r| r.len()).sum::<u64>()
}

aoc2026::test!(
    "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
",
    3545,
    40
);
