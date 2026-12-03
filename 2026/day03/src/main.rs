use std::fs::read_to_string;

struct Grid {
    chars: Vec<Vec<char>>,
}

impl Grid {
    const TREE: char = '#';

    fn new(input: &str) -> Self {
        let cells = input
            .lines()
            .into_iter()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        Self { chars: cells }
    }

    fn get_col_size(&self) -> usize {
        if self.chars.is_empty() {
            0
        } else {
            self.chars[0].len()
        }
    }

    fn get_row_size(&self) -> usize {
        self.chars.len()
    }

    fn is_tree(&self, (row, col): (usize, usize)) -> bool {
        match self.get_char(row, col) {
            Some(ch) if ch == Self::TREE => true,
            _ => false,
        }
    }

    fn get_char(&self, row: usize, col: usize) -> Option<char> {
        if row < self.chars.len() && col < self.chars[row].len() {
            Some(self.chars[row][col])
        } else {
            None
        }
    }

    fn find_all_tree_positions(&self) -> Vec<(usize, usize)> {
        let mut positions = Vec::new();
        for (row_idx, row) in self.chars.iter().enumerate() {
            for (col_idx, &ch) in row.iter().enumerate() {
                if ch == Self::TREE {
                    positions.push((row_idx, col_idx));
                }
            }
        }
        positions
    }

    fn find_all_squares_in_grid_from_upper_left_position(
        &self,
        start_row: usize,
        start_col: usize,
        rotated: bool,
    ) -> Vec<(
        (usize, usize),
        (usize, usize),
        (usize, usize),
        (usize, usize),
    )> {
        let mut squares = Vec::new();

        let rows = if rotated {
            start_row..self.get_row_size() - 1
        } else {
            start_row..start_row + 1
        };

        for row in rows {
            for col in start_col + 1..self.get_col_size() {
                if self.is_tree((row, col)) {
                    let a = (start_row, start_col);
                    let b = (row, col);

                    let (dr, dc) = (b.0 - a.0, b.1 - a.1);

                    let (Some(c_col), Some(d_col)) = (b.1.checked_sub(dr), a.1.checked_sub(dr))
                    else {
                        continue;
                    };

                    let c = (b.0 + dc, c_col);
                    let d = (a.0 + dc, d_col);

                    if self.is_tree(c) && self.is_tree(d) {
                        squares.push((a, b, c, d));
                    }
                }
            }
        }

        squares
    }
}

fn main() {
    let input = match read_to_string("day03/input.txt") {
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
    let grid = Grid::new(input);
    let tree_positions = grid.find_all_tree_positions();

    tree_positions
        .iter()
        .map(|&(row, col)| {
            if row == grid.get_row_size() - 1 || col == grid.get_col_size() - 1 {
                return 0;
            }

            let squares = grid.find_all_squares_in_grid_from_upper_left_position(row, col, false);
            squares.len()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let grid = Grid::new(input);
    let tree_positions = grid.find_all_tree_positions();

    tree_positions
        .iter()
        .map(|&(row, col)| {
            if row == grid.get_row_size() - 1 || col == grid.get_col_size() - 1 {
                return 0;
            }

            let squares = grid.find_all_squares_in_grid_from_upper_left_position(row, col, true);
            squares.len()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE.trim()), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE.trim()), 6);
    }
}
