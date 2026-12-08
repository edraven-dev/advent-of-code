use std::fs::read_to_string;

#[derive(Debug)]
struct PasswordSpec {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl PasswordSpec {
    pub fn new(input: &str) -> Self {
        input.lines().fold(
            Self {
                seed: String::new(),
                password_start: 0,
                password_length: 0,
            },
            |mut acc, line| {
                let parts = line.split_whitespace().collect::<Vec<_>>();
                if parts[0].starts_with("Seed") {
                    acc.seed = parts[1].to_string();
                } else if parts[1].starts_with("start") {
                    acc.password_start = parts[2].parse::<usize>().unwrap_or_default();
                } else {
                    acc.password_length = parts[2].parse::<usize>().unwrap_or_default()
                }

                acc
            },
        )
    }
}

fn main() {
    let input = match read_to_string("day08/input.txt") {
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
    solve(input, 0)
}

fn part2(input: &str) -> String {
    solve(input, 100000000000000)
}

fn solve(input: &str, offset: usize) -> String {
    // let spec = PasswordSpec::new(input);

    // let password_start = spec.password_start + offset;

    // let mut step = 0;
    // let mut extended_seed = spec.seed;
    // while extended_seed.len() < password_start + spec.password_length {
    //     step += 1;
    //     let chunk: Vec<char> = extended_seed.chars().skip(step - 1).take(step).collect();
    //     extended_seed.extend(chunk.iter().rev());
    // }

    // extended_seed
    //     .chars()
    //     .skip(password_start - 1)
    //     .take(spec.password_length)
    //     .collect()

    let spec = PasswordSpec::new(input);

    let mut result = String::new();

    let seed: Vec<char> = spec.seed.chars().collect();
    let seed_length = seed.len();
    for step in 0..spec.password_length {
        let mut position = spec.password_start - 1 + offset + step;

        // follow copies back until the position lands inside the seed
        while position >= seed_length {
            let r = position - seed_length;
            let mut k = (2 * r).isqrt().max(1);
            while (k - 1) * k / 2 > r {
                k -= 1;
            }
            while k * (k + 1) / 2 <= r {
                k += 1;
            }
            let j = r - (k - 1) * k / 2;
            position = 2 * k - 2 - j;
        }

        result.push(seed[position]);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE.trim()), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
