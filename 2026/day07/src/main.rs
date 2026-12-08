use std::{collections::HashMap, fs::read_to_string};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Location<'a> {
    At { x: i64, y: i64 },
    Relative { dx: i64, dy: i64, from: &'a str },
    Between { a: &'a str, b: &'a str },
}

fn main() {
    let input = match read_to_string("day07/input.txt") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let starting_point = "SHOVEL";
    let locations = parse(input);

    let mut known: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut stack = vec![starting_point];

    while let Some(&id) = stack.last() {
        if known.contains_key(id) {
            stack.pop();
            continue;
        }
        match &locations[id] {
            Location::At { x, y } => {
                known.insert(id, (*x, *y));
                stack.pop();
            }
            Location::Relative { dx, dy, from } => match known.get(from) {
                Some(&(x, y)) => {
                    known.insert(id, (x + dx, y + dy));
                    stack.pop();
                }
                None => stack.push(from),
            },
            Location::Between { a, b } => match (known.get(a), known.get(b)) {
                (Some(&(ax, ay)), Some(&(bx, by))) => {
                    known.insert(id, ((ax + bx) / 2, (ay + by) / 2));
                    stack.pop();
                }
                (ka, kb) => {
                    if ka.is_none() {
                        stack.push(a);
                    }
                    if kb.is_none() {
                        stack.push(b);
                    }
                }
            },
        }
    }

    let (x, y) = known[starting_point];
    format!("{},{}", x, y)
}

fn part2(input: &str) -> String {
    let definitions: Vec<_> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse_line(line.trim()))
        .collect();

    let mut indexes = HashMap::new();
    for (id, location) in &definitions {
        add_index(&mut indexes, id);
        match location {
            Location::At { .. } => {}
            Location::Relative { from, .. } => {
                add_index(&mut indexes, from);
            }
            Location::Between { a, b } => {
                add_index(&mut indexes, a);
                add_index(&mut indexes, b);
            }
        }
    }

    let variables = indexes.len();
    let mut matrix = vec![vec![0.0; variables + 2]; definitions.len()];
    for (row, (id, location)) in definitions.iter().enumerate() {
        let subject = indexes[id];
        matrix[row][subject] = 1.0;
        match location {
            Location::At { x, y } => {
                matrix[row][variables] = *x as f64;
                matrix[row][variables + 1] = *y as f64;
            }
            Location::Relative { dx, dy, from } => {
                matrix[row][indexes[from]] -= 1.0;
                matrix[row][variables] = *dx as f64;
                matrix[row][variables + 1] = *dy as f64;
            }
            Location::Between { a, b } => {
                matrix[row][indexes[a]] -= 0.5;
                matrix[row][indexes[b]] -= 0.5;
            }
        }
    }

    let pivot_columns = gaussian_elimination(&mut matrix, variables);
    let x_index = indexes["X"];
    let pivot_row = pivot_columns
        .iter()
        .position(|&column| column == x_index)
        .expect("X is not uniquely determined");

    if (0..variables)
        .any(|column| !pivot_columns.contains(&column) && matrix[pivot_row][column].abs() > 1e-8)
    {
        panic!("X depends on an undetermined coordinate");
    }

    let x = matrix[pivot_row][variables];
    let y = matrix[pivot_row][variables + 1];
    format!("{},{}", format_coordinate(x), format_coordinate(y))
}

fn add_index<'a>(indexes: &mut HashMap<&'a str, usize>, id: &'a str) {
    let next_index = indexes.len();
    indexes.entry(id).or_insert(next_index);
}

fn gaussian_elimination(matrix: &mut [Vec<f64>], variables: usize) -> Vec<usize> {
    const EPSILON: f64 = 1e-10;
    let rows = matrix.len();
    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;

    for column in 0..variables {
        let Some(best_row) = (pivot_row..rows).max_by(|&left, &right| {
            matrix[left][column]
                .abs()
                .total_cmp(&matrix[right][column].abs())
        }) else {
            break;
        };
        if matrix[best_row][column].abs() <= EPSILON {
            continue;
        }

        matrix.swap(pivot_row, best_row);
        let pivot = matrix[pivot_row][column];
        for value in &mut matrix[pivot_row][column..] {
            *value /= pivot;
        }

        for row in 0..rows {
            if row == pivot_row {
                continue;
            }
            let factor = matrix[row][column];
            if factor.abs() <= EPSILON {
                continue;
            }
            for entry in column..variables + 2 {
                matrix[row][entry] -= factor * matrix[pivot_row][entry];
            }
        }

        pivot_columns.push(column);
        pivot_row += 1;
        if pivot_row == rows {
            break;
        }
    }

    for row in pivot_row..rows {
        let has_coefficients = matrix[row][..variables]
            .iter()
            .any(|value| value.abs() > EPSILON);
        assert!(
            has_coefficients
                || (matrix[row][variables].abs() <= 1e-6
                    && matrix[row][variables + 1].abs() <= 1e-6),
            "inconsistent coordinate equations"
        );
    }

    pivot_columns
}

fn format_coordinate(value: f64) -> String {
    let rounded = value.round();
    if (value - rounded).abs() <= 1e-6 {
        format!("{}", rounded as i64)
    } else {
        format!("{value}")
    }
}

fn parse(input: &str) -> HashMap<&str, Location<'_>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| parse_line(line.trim()))
        .collect()
}

fn parse_line(line: &str) -> (&str, Location<'_>) {
    let (id, rest) = line.split_once(" is ").expect("missing ` is `");
    let loc = if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(coords);
        Location::At { x, y }
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").expect("missing ` and `");
        Location::Between { a, b }
    } else {
        let (delta, from) = rest.split_once(" from ").expect("missing ` from `");
        let (dx, dy) = parse_pair(delta);
        Location::Relative { dx, dy, from }
    };
    (id, loc)
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').expect("expected `n,m`");
    (a.parse().unwrap(), b.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    const EXAMPLE2: &str = r#"A is at 10,20
B is +2,+4 from X
X is between A and B"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE1.trim()), "10185,13797");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE2), "12,24");
    }
}
