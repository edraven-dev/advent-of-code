use std::fs::read_to_string;

const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;

const DIRECTIONS: [(u8, isize, isize, u8); 4] = [
    (UP, -1, 0, DOWN),
    (RIGHT, 0, 1, LEFT),
    (DOWN, 1, 0, UP),
    (LEFT, 0, -1, RIGHT),
];

const SHAPES: [(u8, u8, usize); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Trace(u8),
}

impl Tile {
    fn from_byte(byte: u8) -> Self {
        match byte {
            b'#' => Tile::Obstruction,
            b'.' => Tile::Damaged,
            _ => SHAPES
                .iter()
                .find(|(symbol, _, _)| *symbol == byte)
                .map(|&(_, connections, _)| Tile::Trace(connections))
                .unwrap_or_else(|| panic!("unknown tile {:?}", byte as char)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    Unknown,
    Connected,
    Disconnected,
}

struct Circuit {
    neighbors: Vec<[Option<usize>; 4]>,
    links: Vec<[Link; 4]>,
    // only kept up to date for the tiles at either end of a path
    other_end: Vec<usize>,
    path_length: Vec<usize>,
    traces: usize,
    pending: Vec<usize>,
}

impl Circuit {
    fn new(board: &[Vec<Tile>]) -> Self {
        let width = board[0].len();
        let tiles: Vec<Tile> = board.iter().flatten().copied().collect();
        let is_trace = |tile: usize| tiles[tile] != Tile::Obstruction;

        let neighbors: Vec<[Option<usize>; 4]> = (0..tiles.len())
            .map(|tile| {
                DIRECTIONS.map(|(_, d_row, d_col, _)| {
                    neighbor(board, (tile / width, tile % width), (d_row, d_col))
                        .map(|(row, col)| row * width + col)
                        .filter(|&other| is_trace(tile) && is_trace(other))
                })
            })
            .collect();
        let links = neighbors
            .iter()
            .map(|around| {
                around.map(|other| match other {
                    Some(_) => Link::Unknown,
                    None => Link::Disconnected,
                })
            })
            .collect();
        let pending: Vec<usize> = (0..tiles.len()).filter(|&tile| is_trace(tile)).collect();

        let mut circuit = Circuit {
            neighbors,
            links,
            other_end: (0..tiles.len()).collect(),
            path_length: vec![1; tiles.len()],
            traces: pending.len(),
            pending,
        };

        for (tile, kind) in tiles.iter().enumerate() {
            if let Tile::Trace(connections) = kind {
                for (direction, (bit, ..)) in DIRECTIONS.iter().enumerate() {
                    let link = if connections & bit != 0 {
                        Link::Connected
                    } else {
                        Link::Disconnected
                    };
                    circuit.set(tile, direction, link);
                }
            }
        }

        circuit
    }

    fn set(&mut self, tile: usize, direction: usize, link: Link) {
        let current = self.links[tile][direction];
        if current == link {
            return;
        }
        assert_eq!(current, Link::Unknown, "no single loop fits the board");

        let other = self.neighbors[tile][direction].expect("unknown links join two traces");
        self.links[tile][direction] = link;
        self.links[other][(direction + 2) % 4] = link;
        self.pending.extend([tile, other]);
        if link == Link::Connected {
            self.join(tile, other);
        }
    }

    fn join(&mut self, a: usize, b: usize) {
        let (end_a, end_b) = (self.other_end[a], self.other_end[b]);
        if end_a == b {
            assert_eq!(
                self.path_length[a], self.traces,
                "the loop closed before reaching every trace"
            );
            return;
        }

        let length = self.path_length[a] + self.path_length[b];
        self.other_end[end_a] = end_b;
        self.other_end[end_b] = end_a;
        self.path_length[end_a] = length;
        self.path_length[end_b] = length;

        // linking the two new ends would close the loop too early
        if length < self.traces
            && let Some(direction) = (0..4).find(|&d| self.neighbors[end_a][d] == Some(end_b))
            && self.links[end_a][direction] == Link::Unknown
        {
            self.set(end_a, direction, Link::Disconnected);
        }
    }

    fn propagate(&mut self) {
        while let Some(tile) = self.pending.pop() {
            let count = |link| self.links[tile].iter().filter(|&&l| l == link).count();
            let (connected, unknown) = (count(Link::Connected), count(Link::Unknown));
            assert!(
                connected <= 2 && connected + unknown >= 2,
                "no single loop fits the board"
            );

            let fill = if connected == 2 {
                Link::Disconnected
            } else if connected + unknown == 2 {
                Link::Connected
            } else {
                continue;
            };
            for direction in 0..4 {
                if self.links[tile][direction] == Link::Unknown {
                    self.set(tile, direction, fill);
                }
            }
        }
    }

    fn connections(&self, tile: usize) -> u8 {
        DIRECTIONS
            .iter()
            .zip(self.links[tile])
            .filter(|(_, link)| *link == Link::Connected)
            .fold(0, |connections, ((direction, ..), _)| {
                connections | direction
            })
    }
}

fn main() {
    let input = match read_to_string("day09/input.txt") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    let mut board = parse(input);
    deduce_traces(&mut board);
    print_time(&board)
}

fn part2(input: &str) -> usize {
    let mut board = parse(input);
    let mut circuit = Circuit::new(&board);
    circuit.propagate();

    let width = board[0].len();
    for (row, tiles) in board.iter_mut().enumerate() {
        for (col, tile) in tiles.iter_mut().enumerate() {
            if *tile != Tile::Obstruction {
                let connections = circuit.connections(row * width + col);
                assert_eq!(
                    connections.count_ones(),
                    2,
                    "the loop cannot be deduced without guessing"
                );
                *tile = Tile::Trace(connections);
            }
        }
    }

    print_time(&board)
}

fn parse(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.bytes().map(Tile::from_byte).collect())
        .collect()
}

fn deduce_traces(board: &mut [Vec<Tile>]) {
    let mut pending: Vec<(usize, usize)> = board
        .iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter(|(_, tile)| **tile == Tile::Damaged)
                .map(move |(col, _)| (row, col))
        })
        .collect();

    while let Some(position) = pending.pop() {
        let (row, col) = position;
        if board[row][col] != Tile::Damaged {
            continue;
        }

        let mut required = 0;
        let mut allowed = 0;
        for (direction, d_row, d_col, back) in DIRECTIONS {
            let Some((n_row, n_col)) = neighbor(board, position, (d_row, d_col)) else {
                continue;
            };
            match board[n_row][n_col] {
                Tile::Obstruction => {}
                Tile::Damaged => allowed |= direction,
                Tile::Trace(connections) => {
                    if connections & back != 0 {
                        required |= direction;
                        allowed |= direction;
                    }
                }
            }
        }

        let connections = if required.count_ones() == 2 {
            required
        } else if allowed.count_ones() == 2 {
            allowed
        } else {
            continue;
        };
        board[row][col] = Tile::Trace(connections);

        for (_, d_row, d_col, _) in DIRECTIONS {
            if let Some((n_row, n_col)) = neighbor(board, position, (d_row, d_col))
                && board[n_row][n_col] == Tile::Damaged
            {
                pending.push((n_row, n_col));
            }
        }
    }
}

fn neighbor(
    board: &[Vec<Tile>],
    (row, col): (usize, usize),
    (d_row, d_col): (isize, isize),
) -> Option<(usize, usize)> {
    let row = row.checked_add_signed(d_row)?;
    let col = col.checked_add_signed(d_col)?;
    board.get(row)?.get(col)?;
    Some((row, col))
}

fn print_time(board: &[Vec<Tile>]) -> usize {
    board
        .iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter_map(move |(col, tile)| match tile {
                    Tile::Trace(connections) => {
                        Some(base_print_time(*connections) * (1 + row + 1000 * col))
                    }
                    _ => None,
                })
        })
        .sum()
}

fn base_print_time(connections: u8) -> usize {
    SHAPES
        .iter()
        .find(|(_, shape, _)| *shape == connections)
        .map(|&(_, _, time)| time)
        .expect("a trace connects in exactly two directions")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 2663193);
    }
}
