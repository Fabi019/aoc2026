use std::collections::HashSet;

aoc2026::main!("../../assets/day09.txt");

#[derive(Debug, Clone)]
enum Tile {
    Vertical,    // |
    Horizontal,  // -
    BottomRight, // F
    BottomLeft,  // 7
    TopRight,    // L
    TopLeft,     // J
}

impl Tile {
    const ALL: [Tile; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::BottomRight,
        Self::BottomLeft,
        Self::TopRight,
        Self::TopLeft,
    ];

    fn connections(&self) -> [bool; 4] {
        match self {
            // left, right, top, bottom
            Self::Vertical => [false, false, true, true],
            Self::Horizontal => [true, true, false, false],
            Self::BottomRight => [false, true, false, true],
            Self::BottomLeft => [true, false, false, true],
            Self::TopRight => [false, true, true, false],
            Self::TopLeft => [true, false, true, false],
        }
    }

    fn fits(&self, adjacent: [Option<bool>; 4]) -> bool {
        let connections = self.connections();
        connections
            .iter()
            .zip(adjacent)
            .all(|(c, a)| a.map_or(true, |a| c == &a))
    }

    fn from_chr(t: u8) -> Option<Tile> {
        match t {
            b'|' => Some(Self::Vertical),
            b'-' => Some(Self::Horizontal),
            b'F' => Some(Self::BottomRight),
            b'7' => Some(Self::BottomLeft),
            b'L' => Some(Self::TopRight),
            b'J' => Some(Self::TopLeft),
            _ => None,
        }
    }

    fn to_chr(&self) -> u8 {
        match self {
            Tile::Vertical => b'|',
            Tile::Horizontal => b'-',
            Tile::BottomRight => b'F',
            Tile::BottomLeft => b'7',
            Tile::TopRight => b'L',
            Tile::TopLeft => b'J',
        }
    }
}

const DIRS: [((isize, isize), usize); 4] = [
    ((-1, 0), 1), // left
    ((1, 0), 0),  // right
    ((0, -1), 3), // top
    ((0, 1), 2),  // bottom
];

fn get_connectable((x, y): (usize, usize), grid: &[Vec<u8>]) -> [Option<bool>; 4] {
    DIRS.map(|((dx, dy), opposite)| {
        let Some(x) = x.checked_add_signed(dx) else {
            return Some(false);
        };
        let Some(y) = y.checked_add_signed(dy) else {
            return Some(false);
        };
        if x >= grid[0].len() || y >= grid.len() {
            return Some(false);
        }

        let c = grid[y][x];
        if c == b'.' {
            return None;
        }

        let Some(connector) = Tile::from_chr(c) else {
            return Some(false); // wall
        };
        Some(connector.connections()[opposite])
    })
}

fn simplify(grid: &mut Vec<Vec<u8>>) {
    loop {
        let mut changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != b'.' {
                    continue;
                }

                let conns = get_connectable((x, y), &grid);
                let tiles = Tile::ALL
                    .iter()
                    .filter(|t| t.fits(conns))
                    .collect::<Vec<_>>();

                if tiles.len() != 1 {
                    continue;
                }

                let tile = tiles[0].to_chr();
                grid[y][x] = tile;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }
}

fn duration(grid: &[Vec<u8>]) -> usize {
    let mut time = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let c = grid[y][x];

            print!("{}", c as char);

            let base = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };

            time += base * (1 + y + x * 1000);
        }
        println!();
    }
    time
}

fn part1(input: &str) -> usize {
    let mut grid = input
        .lines()
        .map(|l| l.as_bytes().iter().copied().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    simplify(&mut grid);
    duration(&grid)
}

fn part2(input: &str) -> usize {
    let mut grid = input
        .lines()
        .map(|l| l.as_bytes().iter().copied().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    simplify(&mut grid);

    let total = grid.iter().flatten().filter(|&&c| c != b'#').count();

    assert!(solve(&mut grid, total));

    duration(&grid)
}

fn loop_size(start: (usize, usize), grid: &[Vec<u8>]) -> Option<usize> {
    let mut current = start;
    let mut conns = Tile::from_chr(grid[start.1][start.0])?.connections();

    let mut dir = (0..4).find(|&d| conns[d])?;
    let mut visited = HashSet::new();

    loop {
        if !visited.insert(current) {
            return None;
        }

        let ((dx, dy), opposite) = DIRS[dir];

        let nx = current.0.checked_add_signed(dx)?;
        let ny = current.1.checked_add_signed(dy)?;
        if nx >= grid[0].len() || ny >= grid.len() {
            return None;
        }

        let next = (nx, ny);

        if next == start {
            return Some(visited.len());
        }

        let tile = Tile::from_chr(grid[next.1][next.0])?;
        conns = tile.connections();

        dir = (0..4).find(|&d| d != opposite && conns[d])?;

        current = next;
    }
}

fn solve(grid: &mut Vec<Vec<u8>>, total: usize) -> bool {
    let Some((y, x)) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| row.iter().position(|&c| c == b'.').map(|x| (y, x)))
    else {
        return false;
    };

    let adjacent = get_connectable((x, y), grid);

    for tile in Tile::ALL {
        if !tile.fits(adjacent) {
            continue;
        }

        grid[y][x] = tile.to_chr();

        match loop_size((x, y), grid) {
            Some(length) if length == total => return true,
            None => {
                if solve(grid, total) {
                    return true;
                }
            }
            _ => {}
        }

        grid[y][x] = b'.';
    }

    false
}

aoc2026::test!(
    "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
    1853455,
    2663193
);
