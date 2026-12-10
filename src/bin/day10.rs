use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

aoc2026::main!("../../assets/day10.txt");

fn distances(grid: &[Vec<u8>]) -> Vec<Vec<u32>> {
    let mut distances = vec![vec![u32::MAX; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();
    for end in find_positions(b'S', grid) {
        queue.push_back(end);
        distances[end.1][end.0] = 0;
    }
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let nx = x.wrapping_add_signed(dx);
            let ny = y.wrapping_add_signed(dy);
            let new_step = distances[y][x] + 1;
            if grid[ny][nx] != b'#' && new_step < distances[ny][nx] {
                distances[ny][nx] = new_step;
                queue.push_back((nx, ny));
            }
        }
    }
    distances
}

fn max_dist(positions: &Vec<(usize, usize)>, dists: &Vec<Vec<u32>>) -> u32 {
    positions.iter().map(|&(x, y)| dists[y][x]).max().unwrap()
}

fn path_find(starts: &Vec<(usize, usize)>, grid: &[Vec<u8>]) -> u32 {
    let dists = distances(grid);
    let mut steps = HashMap::new();
    let mut queue = BinaryHeap::new();

    queue.push((Reverse(max_dist(starts, &dists)), 0, starts.clone()));

    while let Some((_, step, positions)) = queue.pop() {
        if positions.iter().all(|&(x, y)| grid[y][x] == b'S') {
            return step;
        }

        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let mut new = positions.clone();

            for i in 0..positions.len() {
                let (x, y) = positions[i];
                let nx = x.wrapping_add_signed(dx);
                let ny = y.wrapping_add_signed(dy);

                if grid[ny][nx] == b'#' {
                    continue;
                }

                new[i] = (nx, ny);
            }

            let new_step = step + 1;
            if steps.get(&new).is_none_or(|s| new_step < *s) {
                steps.insert(new.clone(), new_step);
                queue.push((Reverse(new_step + max_dist(&new, &dists)), new_step, new));
            }
        }
    }

    unreachable!()
}

fn find_positions(c: u8, grid: &[Vec<u8>]) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == c {
                starts.push((x, y));
            }
        }
    }
    starts
}

fn part1(input: &str) -> u64 {
    let grids = input
        .split("\n\n")
        .map(|g| {
            g.lines()
                .map(|l| l.as_bytes().iter().copied().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    grids
        .into_iter()
        .map(|grid| {
            find_positions(b'@', &grid)
                .into_iter()
                .map(|s| path_find(&vec![s], &grid) as u64)
                .sum::<u64>()
        })
        .product()
}

fn part2(input: &str) -> u64 {
    let grids = input
        .split("\n\n")
        .map(|g| {
            g.lines()
                .map(|l| l.as_bytes().iter().copied().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    grids
        .into_iter()
        .map(|grid| path_find(&find_positions(b'@', &grid), &grid) as u64)
        .product()
}

aoc2026::test!(
    "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
",
    48384,
    21 * 16 * 34
);
