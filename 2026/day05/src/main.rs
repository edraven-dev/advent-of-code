use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u64),       // [A]
    Mul(u64),          // [*A]
    Div(u64),          // [/A]
    Replace(u64, u64), // [A->B]
    Oct,               // [oct]
    Bksp,              // [bksp]
}

impl Button {
    fn press(self, x: u64) -> u64 {
        match self {
            Button::Append(a) => {
                if x == 0 {
                    a
                } else {
                    x * 10 + a
                }
            }
            Button::Mul(a) => x * a,
            Button::Div(a) => x / a,
            Button::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{x:o}").parse().unwrap(),
            Button::Bksp => x / 10,
        }
    }
}

fn main() {
    let input = match read_to_string("day05/input.txt") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);

    reachable_numbers(&buttons, Some(3), None).iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);

    reachable_numbers(&buttons, None, Some(9999)).iter().sum()
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    for token in input.split_whitespace() {
        let button = if token.starts_with('[') && token.ends_with(']') {
            let inner = &token[1..token.len() - 1];
            if inner == "oct" {
                Button::Oct
            } else if inner == "bksp" {
                Button::Bksp
            } else if inner.starts_with('*') {
                let a = inner[1..].parse().unwrap();
                Button::Mul(a)
            } else if inner.starts_with('/') {
                let a = inner[1..].parse().unwrap();
                Button::Div(a)
            } else if inner.contains("->") {
                let parts: Vec<&str> = inner.split("->").collect();
                let a = parts[0].parse().unwrap();
                let b = parts[1].parse().unwrap();
                Button::Replace(a, b)
            } else {
                let a = inner.parse().unwrap();
                Button::Append(a)
            }
        } else {
            panic!("Invalid button format: {}", token);
        };
        buttons.push(button);
    }
    buttons
}

fn reachable_numbers(
    buttons: &[Button],
    max_presses: Option<usize>,
    max_value: Option<u64>,
) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    let mut presses = 0;
    while !frontier.is_empty() && max_presses.is_none_or(|max| presses < max) {
        let mut next = Vec::new();
        for &x in &frontier {
            for b in buttons {
                let v = b.press(x);
                if max_value.is_none_or(|max| v <= max) && seen.insert(v) {
                    next.push(v);
                }
            }
        }
        frontier = next;
        presses += 1;
    }

    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE.trim()), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE.trim()), 35332647);
    }
}
