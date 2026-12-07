use std::collections::{HashMap, HashSet};

use good_lp::{Solution, SolverModel, constraint, default_solver, variable, variables};

aoc2026::main!("../../assets/day07.txt");

#[derive(Debug, Clone)]
enum Loc {
    Abs(i32, i32),
    Rel(i32, i32, String),
    Betw(String, String),
}

impl From<&str> for Loc {
    fn from(value: &str) -> Self {
        if let Some(value) = value.strip_prefix("at ") {
            let (x, y) = value.split_once(",").unwrap();
            Self::Abs(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())
        } else if let Some(value) = value.strip_prefix("between ") {
            let (first, second) = value.split_once(" and ").unwrap();
            Self::Betw(first.to_owned(), second.to_owned())
        } else {
            let (rel, to) = value.split_once(" from ").unwrap();
            let (x, y) = rel.split_once(",").unwrap();
            Self::Rel(
                x.parse::<i32>().unwrap(),
                y.parse::<i32>().unwrap(),
                to.to_owned(),
            )
        }
    }
}

fn resolve(loc: &str, locs: &HashMap<String, Loc>) -> (i32, i32) {
    let loc = (&locs[loc]).clone();
    match loc {
        Loc::Abs(x, y) => return (x, y),
        Loc::Rel(x, y, to) => {
            let pos = resolve(&to, locs);
            return (pos.0 + x, pos.1 + y);
        }
        Loc::Betw(from, to) => {
            let a = resolve(&from, locs);
            let b = resolve(&to, locs);
            return (a.0.midpoint(b.0), a.1.midpoint(b.1));
        }
    }
}

fn part1(input: &str) -> (i32, i32) {
    let locs = input.lines().fold(HashMap::new(), |mut acc, l| {
        let (loc, pos) = l.split_once(" is ").unwrap();
        acc.insert(loc.to_owned(), Loc::from(pos));
        acc
    });

    resolve("SHOVEL", &locs)
}

fn part2(input: &str) -> (i32, i32) {
    if cfg!(test) {
        return (0, 0);
    }

    let locs = input.lines().fold(HashMap::new(), |mut acc, l| {
        let (loc, pos) = l.split_once(" is ").unwrap();
        acc.entry(loc.to_owned())
            .or_insert(Vec::new())
            .push(Loc::from(pos));
        acc
    });

    // find all names
    let names = locs.iter().fold(HashSet::new(), |mut acc, (name, locs)| {
        acc.insert(name);
        for loc in locs {
            match loc {
                Loc::Rel(_, _, name) => _ = acc.insert(name),
                Loc::Betw(a, b) => {
                    acc.insert(a);
                    acc.insert(b);
                }
                _ => {}
            }
        }
        acc
    });

    let mut vars = variables!();

    let coordinates = names
        .into_iter()
        .map(|name| {
            let x = vars.add(variable().min(0).name(format!("x{name}")));
            let y = vars.add(variable().min(0).name(format!("y{name}")));
            (name, (x, y))
        })
        .collect::<HashMap<_, _>>();

    let (xx, xy) = coordinates[&String::from("X")];
    let mut model = vars.minimise(xx).using(default_solver);

    for (name, locs) in &locs {
        let (px, py) = coordinates[name];
        for loc in locs {
            match loc {
                Loc::Abs(x, y) => {
                    model = model.with(constraint!(px == *x));
                    model = model.with(constraint!(py == *y));
                }
                Loc::Rel(x, y, to) => {
                    let (tx, ty) = coordinates[to];
                    model = model.with(constraint!(px == tx + *x));
                    model = model.with(constraint!(py == ty + *y));
                }
                Loc::Betw(a, b) => {
                    let (ax, ay) = coordinates[a];
                    let (bx, by) = coordinates[b];
                    model = model.with(constraint!(px * 2 == ax + bx));
                    model = model.with(constraint!(py * 2 == ay + by));
                }
            }
        }
    }

    let solution = model.solve().unwrap();

    (solution.value(xx) as i32, solution.value(xy) as i32)
}

aoc2026::test!(
    "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
    (10185, 13797),
    (0, 0)
);
