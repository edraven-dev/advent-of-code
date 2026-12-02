use std::fs::read_to_string;

const PATTERN: &str = r#"roygbv"#;

fn main() {
    let input = match read_to_string("day02/input.txt") {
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
    let program = input.trim().chars();

    let mut distance = 0;

    for c in program {
        distance += calculate_distance_from_last_position(c, &distance);
    }

    distance
}

fn part2(input: &str) -> usize {
    let program = sort_program_by_weight(input.trim());

    let mut distance = 0;

    for c in program {
        distance += calculate_distance_from_last_position(c, &distance);
    }

    distance
}

fn sort_program_by_weight(program: &str) -> Vec<char> {
    let mut pattern_chars: Vec<char> = program.chars().collect();
    pattern_chars.sort_by_key(|&c| match c {
        'r' => 1,
        'o' => 6,
        'y' => 5,
        'g' => 4,
        'b' => 3,
        'v' => 2,
        _ => usize::MAX,
    });
    pattern_chars
}

fn calculate_distance_from_last_position(c: char, last_position: &usize) -> usize {
    let pattern_chars: Vec<char> = PATTERN.chars().collect();
    let start_index = *last_position % pattern_chars.len();

    let mut distance = 0;

    for i in 0..pattern_chars.len() {
        let index = (start_index + i) % pattern_chars.len();
        if pattern_chars[index] == c {
            distance = i;
            if distance == 0 {
                distance = pattern_chars.len();
            }
            break;
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = r#"obbvb"#;
    const EXAMPLE2: &str = r#"rybryb"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE1.trim()), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE2.trim()), 32);
    }
}
