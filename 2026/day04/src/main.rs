use std::fs::read_to_string;

const LEGAL_COLORS: [char; 6] = ['r', 'g', 'b', 'o', 'y', 'v'];

fn main() {
    let input = match read_to_string("day04/input.txt") {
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
    input
        .lines()
        .map(|line| {
            let chars = line.chars().collect::<Vec<_>>();
            (1..=chars.len())
                .find(|&len| repeats_with_period(&chars, len))
                .unwrap_or(0)
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let chars = input
        .lines()
        .flat_map(|line| line.chars())
        .collect::<Vec<_>>();
    (1..=chars.len())
        .find(|&len| repeats_with_period(&chars, len))
        .unwrap_or(0)
}

fn repeats_with_period(chars: &[char], len: usize) -> bool {
    (0..len).all(|offset| {
        LEGAL_COLORS.iter().any(|&color| {
            chars
                .iter()
                .skip(offset)
                .step_by(len)
                .all(|&ch| ch == '?' || ch == color)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    const EXAMPLE2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE1.trim()), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE2.trim()), 16);
    }
}
