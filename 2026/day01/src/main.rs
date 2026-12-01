use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = match read_to_string("day01/input.txt") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    find_edge_tree_and_multiply(input, true)
}

fn part2(input: &str) -> i64 {
    find_edge_tree_and_multiply(input, false)
}

fn find_edge_tree_and_multiply(input: &str, highest: bool) -> i64 {
    let occurrences = input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0))
        .fold(HashMap::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        });

    let mut first = (0, 0); // (number, count)
    let mut second = (0, 0);
    let mut third = (0, 0);

    occurrences.iter().for_each(|(&num, &count)| {
        if highest {
            if count > first.1 {
                third = second;
                second = first;
                first = (num, count);
            } else if count > second.1 {
                third = second;
                second = (num, count);
            } else if count > third.1 {
                third = (num, count);
            }
        } else {
            if count < first.1 || first.1 == 0 {
                third = second;
                second = first;
                first = (num, count);
            } else if count < second.1 || second.1 == 0 {
                third = second;
                second = (num, count);
            } else if count < third.1 || third.1 == 0 {
                third = (num, count);
            }
        }
    });

    first.0 * second.0 * third.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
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
76"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE.trim()), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE.trim()), 193050);
    }
}
