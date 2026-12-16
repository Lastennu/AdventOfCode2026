use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn main() {
    let data = load_data();
    println!("{:?}", task_one(&data));
    println!("{:?}", task_two(&data));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

type Position = (usize, usize);

/// Splits the input into its maps (separated by blank lines).
fn parse_maps(data: &str) -> Vec<Vec<Vec<char>>> {
    data.replace("\r\n", "\n")
        .split("\n\n")
        .map(|map| map.lines().map(|line| line.chars().collect()).collect())
        .collect()
}

/// Positions of all robots (`@`) and shelters (`S`) on the map.
fn find_robots_and_shelters(map: &[Vec<char>]) -> (Vec<Position>, Vec<Position>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (row, cells) in map.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            match cell {
                '@' => robots.push((row, col)),
                'S' => shelters.push((row, col)),
                _ => {}
            }
        }
    }

    (robots, shelters)
}

/// The orthogonal neighbours of a position that lie on the map (walls included).
fn neighbors(map: &[Vec<char>], (row, col): Position) -> Vec<Position> {
    let mut neighbors = Vec::with_capacity(4);
    if row > 0 {
        neighbors.push((row - 1, col));
    }
    if row + 1 < map.len() {
        neighbors.push((row + 1, col));
    }
    if col > 0 {
        neighbors.push((row, col - 1));
    }
    if col + 1 < map[row].len() {
        neighbors.push((row, col + 1));
    }
    neighbors
}

fn task_one(data: &str) -> i64 {
    let mut total = 1i64;
    for map in parse_maps(data) {
        let (starts, goals) = find_robots_and_shelters(&map);

        let map_total = starts
            .iter()
            .map(|&start| {
                let path = a_star(&map, start, &goals).expect("no path from an @ to any S");
                i64::try_from(path.len() - 1).expect("path length exceeds i64")
            })
            .sum::<i64>();
        total = total
            .checked_mul(map_total)
            .expect("product of path lengths exceeds i64");
    }
    total
}

fn a_star(map: &[Vec<char>], start: Position, goals: &[Position]) -> Option<Vec<Position>> {
    if goals.is_empty() {
        return None;
    }

    let mut open = BinaryHeap::new();
    let mut costs = HashMap::from([(start, 0usize)]);
    let mut previous = HashMap::new();
    open.push(Reverse((heuristic(start, goals), 0usize, start)));

    while let Some(Reverse((_, cost, position))) = open.pop() {
        if costs.get(&position) != Some(&cost) {
            continue;
        }

        let (row, col) = position;
        if map[row][col] == 'S' {
            let mut path = vec![position];
            let mut current = position;
            while let Some(&parent) = previous.get(&current) {
                path.push(parent);
                current = parent;
            }
            path.reverse();
            return Some(path);
        }

        for neighbor in neighbors(map, position) {
            if map[neighbor.0][neighbor.1] == '#' {
                continue;
            }

            let next_cost = cost + 1;
            if costs
                .get(&neighbor)
                .is_some_and(|&known_cost| known_cost <= next_cost)
            {
                continue;
            }

            costs.insert(neighbor, next_cost);
            previous.insert(neighbor, position);
            open.push(Reverse((
                next_cost + heuristic(neighbor, goals),
                next_cost,
                neighbor,
            )));
        }
    }

    None
}

fn heuristic(position: Position, goals: &[Position]) -> usize {
    goals
        .iter()
        .map(|&(row, col)| position.0.abs_diff(row) + position.1.abs_diff(col))
        .min()
        .unwrap()
}

fn task_two(data: &str) -> i32 {
    parse_maps(data)
        .iter()
        .map(|map| {
            i32::try_from(
                minimum_broadcast_moves(map)
                    .expect("no broadcast sequence puts every robot in its own shelter"),
            )
            .expect("broadcast instruction count exceeds i32")
        })
        .try_fold(1i32, |product, moves| product.checked_mul(moves))
        .expect("product of broadcast instruction counts exceeds i32")
}

fn minimum_broadcast_moves(map: &[Vec<char>]) -> Option<usize> {
    let (mut positions, mut shelters) = find_robots_and_shelters(map);
    positions.sort_unstable();
    shelters.sort_unstable();
    if positions.len() != shelters.len() {
        return None;
    }

    let distances_to_shelters = shelters
        .iter()
        .map(|&shelter| distances_from(map, shelter))
        .collect::<Vec<_>>();
    let start_heuristic = assignment_lower_bound(&positions, &distances_to_shelters)?;

    let mut costs = HashMap::from([(positions.clone(), 0usize)]);
    let mut open = BinaryHeap::new();
    open.push(Reverse((start_heuristic, Reverse(0usize), positions)));
    let directions = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

    while let Some(Reverse((_, Reverse(moves), positions))) = open.pop() {
        if costs.get(&positions) != Some(&moves) {
            continue;
        }

        if positions == shelters {
            return Some(moves);
        }

        for (row_delta, col_delta) in directions {
            let mut next_positions = positions
                .iter()
                .map(|&(row, col)| {
                    let next = match (row_delta, col_delta) {
                        (-1, 0) if row > 0 => Some((row - 1, col)),
                        (1, 0) if row + 1 < map.len() => Some((row + 1, col)),
                        (0, -1) if col > 0 => Some((row, col - 1)),
                        (0, 1) if col + 1 < map[row].len() => Some((row, col + 1)),
                        _ => None,
                    };

                    match next.and_then(|(next_row, next_col)| {
                        map.get(next_row)
                            .and_then(|cells| cells.get(next_col))
                            .filter(|&&cell| cell != '#')
                            .map(|_| (next_row, next_col))
                    }) {
                        Some(position) => position,
                        None => (row, col),
                    }
                })
                .collect::<Vec<_>>();
            next_positions.sort_unstable();

            if next_positions == positions {
                continue;
            }

            let next_moves = moves + 1;
            if costs
                .get(&next_positions)
                .is_some_and(|&known_moves| known_moves <= next_moves)
            {
                continue;
            }

            let Some(heuristic) = assignment_lower_bound(&next_positions, &distances_to_shelters)
            else {
                continue;
            };

            costs.insert(next_positions.clone(), next_moves);
            open.push(Reverse((
                next_moves + heuristic,
                Reverse(next_moves),
                next_positions,
            )));
        }
    }

    None
}

fn distances_from(map: &[Vec<char>], start: Position) -> HashMap<Position, usize> {
    let mut distances = HashMap::from([(start, 0usize)]);
    let mut queue = VecDeque::from([start]);

    while let Some((row, col)) = queue.pop_front() {
        let next_distance = distances[&(row, col)] + 1;

        for neighbor in neighbors(map, (row, col)) {
            if map[neighbor.0][neighbor.1] != '#' && !distances.contains_key(&neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn assignment_lower_bound(
    positions: &[Position],
    distances_to_shelters: &[HashMap<Position, usize>],
) -> Option<usize> {
    let mut possible_distances = positions
        .iter()
        .flat_map(|position| {
            distances_to_shelters
                .iter()
                .filter_map(|distances| distances.get(position).copied())
        })
        .collect::<Vec<_>>();
    possible_distances.sort_unstable();
    possible_distances.dedup();

    let mut lower = 0;
    let mut upper = possible_distances.len();
    while lower < upper {
        let middle = (lower + upper) / 2;
        if shelters_can_be_assigned(positions, distances_to_shelters, possible_distances[middle]) {
            upper = middle;
        } else {
            lower = middle + 1;
        }
    }

    possible_distances.get(lower).copied()
}

fn shelters_can_be_assigned(
    positions: &[Position],
    distances_to_shelters: &[HashMap<Position, usize>],
    max_distance: usize,
) -> bool {
    fn assign(
        robot: usize,
        positions: &[Position],
        distances_to_shelters: &[HashMap<Position, usize>],
        max_distance: usize,
        visited: &mut [bool],
        shelter_to_robot: &mut [Option<usize>],
    ) -> bool {
        for (shelter, distances) in distances_to_shelters.iter().enumerate() {
            let reachable = distances
                .get(&positions[robot])
                .is_some_and(|&distance| distance <= max_distance);
            if visited[shelter] || !reachable {
                continue;
            }

            visited[shelter] = true;
            if shelter_to_robot[shelter].is_none_or(|other_robot| {
                assign(
                    other_robot,
                    positions,
                    distances_to_shelters,
                    max_distance,
                    visited,
                    shelter_to_robot,
                )
            }) {
                shelter_to_robot[shelter] = Some(robot);
                return true;
            }
        }

        false
    }

    let mut shelter_to_robot = vec![None; distances_to_shelters.len()];
    for robot in 0..positions.len() {
        if !assign(
            robot,
            positions,
            distances_to_shelters,
            max_distance,
            &mut vec![false; distances_to_shelters.len()],
            &mut shelter_to_robot,
        ) {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use crate::*;

    const EXAMPLE_DATA: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
##########################";

    #[test]
    fn test_task_one() {
        assert_eq!(task_one(EXAMPLE_DATA), 48384);
    }

    #[test]
    fn test_task_two() {
        let map_moves = EXAMPLE_DATA
            .split("\n\n")
            .map(|map| {
                let map: Vec<Vec<char>> = map.lines().map(|line| line.chars().collect()).collect();
                minimum_broadcast_moves(&map).unwrap()
            })
            .collect::<Vec<_>>();
        assert_eq!(map_moves, [21, 16, 34]);
        assert_eq!(task_two(EXAMPLE_DATA), 11424);
    }
}
