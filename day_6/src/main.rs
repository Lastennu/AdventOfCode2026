use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let connections = parse_connections(&load_data());
    println!("{}", task_one(&connections));
    let grid = task_two(&connections);
    let (row, column) = grid
        .iter()
        .enumerate()
        .find_map(|(row, lights)| {
            lights
                .iter()
                .position(|light| *light == Some(2026))
                .map(|column| (row, column))
        })
        .expect("light 2026 should be in the grid");
    println!("Light 2026: ({row}, {column})");
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

type Connections = HashMap<usize, HashSet<usize>>;

fn parse_connections(data: &str) -> Connections {
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in data.lines() {
        let (light, connected_lights) = line.split_once('-').expect("invalid connection");
        let light = light.parse::<usize>().expect("invalid light ID");

        for connected_light in connected_lights.split(',') {
            let connected_light = connected_light
                .parse::<usize>()
                .expect("invalid connected light ID");
            connections
                .entry(light)
                .or_default()
                .insert(connected_light);
            connections
                .entry(connected_light)
                .or_default()
                .insert(light);
        }
    }

    connections
}

/// The light that is farthest from the edge of the grid (lights with fewer than four neighbours).
fn task_one(connections: &Connections) -> usize {
    let edge_lights = connections
        .iter()
        .filter(|(_, neighbors)| neighbors.len() < 4)
        .map(|(light, _)| *light);

    distances_from(edge_lights, connections)
        .into_iter()
        .max_by_key(|&(light, distance)| (distance, std::cmp::Reverse(light)))
        .map(|(light, _)| light)
        .expect("grid has no lights")
}

fn task_two(connections: &Connections) -> Vec<Vec<Option<usize>>> {
    const GRID_SIZE: usize = 100;
    const SEEDS: [(usize, usize, usize); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];

    let corners: Vec<usize> = connections
        .iter()
        .filter_map(|(light, neighbors)| (neighbors.len() == 2).then_some(*light))
        .collect();

    let origin = *corners.iter().min().expect("grid has no corners");
    let from_origin = distances_from([origin], connections);
    let opposite = corners
        .iter()
        .copied()
        .filter(|corner| *corner != origin)
        .max_by_key(|corner| from_origin[corner])
        .expect("grid has no opposite corner");
    let mut adjacent: Vec<usize> = corners
        .into_iter()
        .filter(|corner| *corner != origin && *corner != opposite)
        .collect();
    adjacent.sort_unstable();
    let horizontal_corner = adjacent[0];
    let vertical_corner = adjacent[1];

    let width = from_origin[&horizontal_corner] + 1;
    let height = from_origin[&vertical_corner] + 1;
    let from_horizontal = distances_from([horizontal_corner], connections);
    let from_vertical = distances_from([vertical_corner], connections);
    let mut relative_coordinates = HashMap::new();

    for light in connections.keys() {
        let distance = from_origin[light];
        let column_numerator = distance + width - 1 - from_horizontal[light];
        let row_numerator = distance + height - 1 - from_vertical[light];
        relative_coordinates.insert(*light, (row_numerator / 2, column_numerator / 2));
    }

    let (first_seed, first_row, first_column) = SEEDS[0];
    let mut aligned_layouts = Vec::new();
    for orientation in 0..8 {
        let (base_row, base_column) =
            transform_coordinate(relative_coordinates[&first_seed], width, orientation);
        let row_offset = first_row as isize - base_row as isize;
        let column_offset = first_column as isize - base_column as isize;
        let matches_seeds = SEEDS.iter().all(|(light, row, column)| {
            let (relative_row, relative_column) =
                transform_coordinate(relative_coordinates[light], width, orientation);
            relative_row as isize + row_offset == *row as isize
                && relative_column as isize + column_offset == *column as isize
        });

        if matches_seeds {
            aligned_layouts.push(
                relative_coordinates
                    .iter()
                    .map(|(light, (row, column))| {
                        let (row, column) =
                            transform_coordinate((*row, *column), width, orientation);
                        (
                            *light,
                            (row as isize + row_offset, column as isize + column_offset),
                        )
                    })
                    .collect::<HashMap<_, _>>(),
            );
        }
    }

    let mut grid = vec![vec![None; GRID_SIZE]; GRID_SIZE];
    for (light, (row, column)) in aligned_layouts.pop().unwrap() {
        grid[row as usize][column as usize] = Some(light);
    }

    grid
}

fn transform_coordinate(
    (row, column): (usize, usize),
    side: usize,
    orientation: usize,
) -> (usize, usize) {
    match orientation {
        0 => (row, column),
        1 => (column, side - 1 - row),
        2 => (side - 1 - row, side - 1 - column),
        3 => (side - 1 - column, row),
        4 => (row, side - 1 - column),
        5 => (side - 1 - row, column),
        6 => (column, row),
        7 => (side - 1 - column, side - 1 - row),
        _ => unreachable!(),
    }
}

/// Breadth-first distances from the closest of the given start lights.
fn distances_from(
    starts: impl IntoIterator<Item = usize>,
    connections: &Connections,
) -> HashMap<usize, usize> {
    let mut queue: VecDeque<usize> = starts.into_iter().collect();
    let mut distances: HashMap<usize, usize> = queue.iter().map(|&start| (start, 0)).collect();

    while let Some(light) = queue.pop_front() {
        let distance = distances[&light] + 1;
        for neighbor in &connections[&light] {
            if !distances.contains_key(neighbor) {
                distances.insert(*neighbor, distance);
                queue.push_back(*neighbor);
            }
        }
    }

    distances
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn matches_example_programs() {
        let connections = parse_connections(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );
        assert_eq!(task_one(&connections), 6);
    }
}
