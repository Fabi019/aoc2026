use std::collections::{HashMap, HashSet};

aoc2026::main!("../../assets/day06.txt");

fn parse(input: &str) -> HashMap<u32, HashSet<u32>> {
    input
        .lines()
        .fold(HashMap::<u32, HashSet<u32>>::new(), |mut acc, l| {
            let (node, conns) = l.split_once("-").unwrap();
            let node = node.parse::<u32>().unwrap();
            let conns = conns
                .split(",")
                .map(|n| n.parse::<u32>().unwrap())
                .collect::<Vec<_>>();
            acc.entry(node).or_default().extend(&conns);
            for conn in conns {
                acc.entry(conn).or_default().insert(node);
            }
            acc
        })
}

fn grid(map: &HashMap<u32, HashSet<u32>>) -> Vec<Vec<u32>> {
    let mut grid = Vec::<Vec<u32>>::new();

    // first row
    let mut row = Vec::new();
    let mut current = map.iter().find(|e| e.1.len() == 2).unwrap();
    row.push(*current.0);

    // start in random direction
    let next = current.1.iter().next().unwrap();
    current = (next, &map[next]);
    row.push(*next);

    let mut visited = HashSet::new();
    visited.extend(row.iter().copied());

    let borders: HashSet<_> = map.iter().filter(|n| n.1.len() <= 3).map(|n| n.0).collect();
    loop {
        // other edge reached?
        if current.1.len() == 2 {
            break;
        }
        for n in current.1 {
            if borders.contains(n) && visited.insert(*n) {
                current = (n, &map[n]);
                row.push(*n);
            }
        }
    }

    grid.push(row.clone());

    'outer: loop {
        let mut next_row = Vec::new();

        for prev in &row {
            let c = &map[prev]
                .iter()
                .filter(|n| !visited.contains(n))
                .collect::<Vec<_>>();
            if c.is_empty() {
                break 'outer;
            }
            assert!(c.len() == 1); // should be only one possible candidate left
            let n = c.first().unwrap();
            visited.insert(**n);
            next_row.push(**n);
        }

        grid.push(next_row.clone());
        row = next_row;
    }

    grid
}

fn part1(input: &str) -> u32 {
    let grid = grid(&parse(input));
    grid[grid.len() / 2][grid[0].len() / 2]
}

fn find_pos(num: u32, grid: &[Vec<u32>]) -> Option<(u32, u32)> {
    grid.iter().enumerate().find_map(|(y, r)| {
        r.iter()
            .position(|n| n == &num)
            .map(|x| (x as u32, y as u32))
    })
}

fn translated(
    points: &[(u32, u32)],
    expected: &[(u32, u32)],
    target: &(u32, u32),
) -> Option<(i32, i32)> {
    let translated = points
        .iter()
        .zip(expected)
        .map(|(&(ax, ay), &(bx, by))| (bx as i32 - ax as i32, by as i32 - ay as i32))
        .collect::<Vec<_>>();
    let first = translated.first().unwrap();
    if translated.iter().all(|p| p == first) {
        return Some((target.0 as i32 + first.0, target.1 as i32 + first.1));
    }
    None
}

fn part2(input: &str) -> (i32, i32) {
    let grid = grid(&parse(input));

    let xs = grid[0].len() as u32;
    let ys = grid.len() as u32;

    let pos_1 = find_pos(1, &grid).unwrap();
    let pos_2 = find_pos(2, &grid).unwrap();
    let pos_3 = find_pos(3, &grid).unwrap();

    #[cfg(test)]
    let target = find_pos(7, &grid).unwrap();
    #[cfg(not(test))]
    let target = find_pos(2026, &grid).unwrap();

    let mut positions = [pos_1, pos_2, pos_3, target];

    #[cfg(test)]
    let expected = [(11, 20), (10, 22), (12, 20)];
    #[cfg(not(test))]
    let expected = [(47, 30), (29, 59), (56, 35)];

    for _ in 0..4 {
        if let Some(p) = translated(&positions[..3], &expected, &positions[3]) {
            return p;
        }

        // flipped
        let flipped = positions.map(|pos| (xs - pos.0 - 1, pos.1));
        if let Some(p) = translated(&flipped[..3], &expected, &flipped[3]) {
            return p;
        }

        // rotate cw
        positions = positions.map(|pos| (ys - 1 - pos.1, pos.0));
    }

    unreachable!()
}

aoc2026::test!(
    "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
",
    6,
    (12, 22)
);
