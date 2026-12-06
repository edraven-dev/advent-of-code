use std::{
    collections::{HashMap, VecDeque},
    fs::read_to_string,
};

fn main() {
    let input = match read_to_string("day06/input.txt") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    println!("Part 1: {}", part1(&input));
    println!(
        "Part 2: {}",
        part2(&input, [(47, 30), (29, 59), (56, 35)], 2026)
    );
}

fn part1(input: &str) -> usize {
    let connections_map = parse_connections(input);

    find_longest_path(&connections_map)
}

fn part2(input: &str, anchors: [(i64, i64); 3], light: usize) -> String {
    let connections_map = parse_connections(input);
    let grid = grid_coordinates(&connections_map);

    const ORIENTATIONS: [[i64; 4]; 8] = [
        [1, 0, 0, 1],
        [0, -1, 1, 0],
        [-1, 0, 0, -1],
        [0, 1, -1, 0],
        [1, 0, 0, -1],
        [-1, 0, 0, 1],
        [0, 1, 1, 0],
        [0, -1, -1, 0],
    ];
    let apply = |[a, b, c, d]: [i64; 4], (r, col): (i64, i64)| (a * r + b * col, c * r + d * col);

    for m in ORIENTATIONS {
        let (x1, y1) = apply(m, grid[&1]);
        let t = (anchors[0].0 - x1, anchors[0].1 - y1);
        let place = |id: usize| {
            let (x, y) = apply(m, grid[&id]);
            (x + t.0, y + t.1)
        };

        if place(2) == anchors[1] && place(3) == anchors[2] {
            let (x, y) = place(light);
            return format!("{x},{y}");
        }
    }

    panic!("No orientation matches the anchor lights");
}

fn parse_connections(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut connections = HashMap::new();

    for line in input.lines() {
        let parts = line.split('-').collect::<Vec<_>>();
        if parts.len() != 2 {
            panic!("Invalid input line: {}", line);
        }

        let id = parts[0]
            .parse::<usize>()
            .unwrap_or_else(|_| panic!("Invalid id: {}", parts[0]));
        let links = parts[1]
            .split(',')
            .map(|s| {
                s.parse::<usize>()
                    .unwrap_or_else(|_| panic!("Invalid link: {}", s))
            })
            .collect::<Vec<_>>();

        links.iter().for_each(|&link| {
            connections.entry(id).or_insert_with(Vec::new).push(link);
            connections.entry(link).or_insert_with(Vec::new).push(id);
        });
    }

    connections
}

fn find_longest_path(connections_map: &HashMap<usize, Vec<usize>>) -> usize {
    let border = connections_map
        .iter()
        .filter(|(_, v)| v.len() < 4)
        .map(|(&k, _)| k)
        .collect::<Vec<_>>();

    bfs_distances(connections_map, &border)
        .into_iter()
        .max_by_key(|&(_, d)| d)
        .map(|(k, _)| k)
        .unwrap()
}

fn bfs_distances(
    connections_map: &HashMap<usize, Vec<usize>>,
    sources: &[usize],
) -> HashMap<usize, usize> {
    let mut dist: HashMap<usize, usize> = sources.iter().map(|&s| (s, 0)).collect();
    let mut queue: VecDeque<usize> = sources.iter().copied().collect();

    while let Some(x) = queue.pop_front() {
        for &y in &connections_map[&x] {
            if !dist.contains_key(&y) {
                dist.insert(y, dist[&x] + 1);
                queue.push_back(y);
            }
        }
    }

    dist
}

fn grid_coordinates(connections_map: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (i64, i64)> {
    let n = (connections_map.len() as f64).sqrt() as usize;
    let corners = connections_map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect::<Vec<_>>();

    let a = corners[0];
    let dist_a = bfs_distances(connections_map, &[a]);
    let b = *corners.iter().find(|&&c| dist_a[&c] == n - 1).unwrap();
    let dist_b = bfs_distances(connections_map, &[b]);

    let side = n as i64 - 1;
    connections_map
        .keys()
        .map(|&id| {
            let (da, db) = (dist_a[&id] as i64, dist_b[&id] as i64);
            let c = (da - db + side) / 2;
            (id, (da - c, c))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE.trim()), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(EXAMPLE.trim(), [(11, 20), (10, 22), (12, 20)], 7),
            "12,22"
        );
    }
}
