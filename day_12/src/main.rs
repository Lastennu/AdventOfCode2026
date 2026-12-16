use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn main() {
    let data = load_data();
    println!("{:?}", task_one(&data));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

struct Room {
    name: String,
    layout_recursive: Layout,
    layout_mundane: Layout,
}

const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;
const INF: usize = usize::MAX / 4;

/// Shortest distances between the four sides of a room: `transfers[from][to]`.
type Transfers = [[usize; 4]; 4];
type Layout = Vec<Vec<char>>;

impl Room {
    fn shortest_path_after_eight_calls(
        &self,
        definitions: &HashMap<char, Room>,
    ) -> Result<Option<usize>, String> {
        let names: Vec<char> = definitions.keys().copied().collect();
        let ids: HashMap<char, usize> = names
            .iter()
            .enumerate()
            .map(|(index, &name)| (name, index))
            .collect();
        let rooms: Vec<&Room> = names.iter().map(|name| &definitions[name]).collect();
        let mut transfers = rooms
            .iter()
            .map(|room| base_transfers(room))
            .collect::<Result<Vec<_>, _>>()?;

        for _ in 0..=8 {
            transfers = rooms
                .iter()
                .map(|room| recursive_transfers(room, &transfers, &ids))
                .collect::<Result<Vec<_>, _>>()?;
        }

        let root = *ids
            .get(&self.name.chars().next().unwrap())
            .ok_or_else(|| format!("room '{}' is not defined", self.name))?;
        let distance = transfers[root][LEFT][RIGHT];
        Ok((distance < INF).then_some(distance))
    }
}

fn base_transfers(room: &Room) -> Result<Transfers, String> {
    let size = room.layout_mundane.len();
    let borders = [
        (0..size).collect::<Vec<_>>(),
        (0..size).map(|row| row * size + size - 1).collect(),
        (0..size).map(|col| (size - 1) * size + col).collect(),
        (0..size).map(|row| row * size).collect(),
    ];
    let floor: Vec<bool> = room
        .layout_mundane
        .iter()
        .flatten()
        .map(|&cell| cell == '.')
        .collect();
    let ports: Vec<usize> = borders
        .iter()
        .enumerate()
        .map(|(side, cells)| {
            let open: Vec<usize> = cells.iter().copied().filter(|&cell| floor[cell]).collect();
            if open.len() == 1 {
                Ok(open[0])
            } else {
                Err(format!(
                    "room '{}' must have exactly one passage on side {}",
                    room.name, side
                ))
            }
        })
        .collect::<Result<_, _>>()?;

    let mut result = [[INF; 4]; 4];
    for (&start, row) in ports.iter().zip(&mut result) {
        let mut distances = vec![INF; floor.len()];
        let mut queue = VecDeque::from([start]);
        distances[start] = 0;
        while let Some(cell) = queue.pop_front() {
            let row = cell / size;
            let col = cell % size;
            let neighbors = [
                row.checked_sub(1).map(|r| r * size + col),
                row.checked_add(1)
                    .filter(|&r| r < size)
                    .map(|r| r * size + col),
                col.checked_sub(1).map(|c| row * size + c),
                col.checked_add(1)
                    .filter(|&c| c < size)
                    .map(|c| row * size + c),
            ];
            for next in neighbors.into_iter().flatten() {
                if floor[next] && distances[next] == INF {
                    distances[next] = distances[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
        for (&destination, transfer) in ports.iter().zip(row) {
            *transfer = distances[destination];
        }
    }
    Ok(result)
}

fn recursive_transfers(
    room: &Room,
    children: &[Transfers],
    ids: &HashMap<char, usize>,
) -> Result<Transfers, String> {
    let size = room.layout_recursive.len();
    let mut graph = vec![Vec::<(usize, usize)>::new(); size * size * 4];
    let node = |row: usize, col: usize, side: usize| (row * size + col) * 4 + side;

    for row in 0..size {
        for col in 0..size {
            let child_id = *ids.get(&room.layout_recursive[row][col]).ok_or_else(|| {
                format!(
                    "room '{}' references undefined room '{}'",
                    room.name, room.layout_recursive[row][col]
                )
            })?;
            for from in 0..4 {
                for to in from + 1..4 {
                    let cost = children[child_id][from][to];
                    if cost < INF {
                        let a = node(row, col, from);
                        let b = node(row, col, to);
                        graph[a].push((b, cost));
                        graph[b].push((a, cost));
                    }
                }
            }
            if col + 1 < size {
                let a = node(row, col, RIGHT);
                let b = node(row, col + 1, LEFT);
                graph[a].push((b, 1));
                graph[b].push((a, 1));
            }
            if row + 1 < size {
                let a = node(row, col, BOTTOM);
                let b = node(row + 1, col, TOP);
                graph[a].push((b, 1));
                graph[b].push((a, 1));
            }
        }
    }

    let boundary = |side: usize| -> Vec<usize> {
        (0..size)
            .map(|offset| match side {
                TOP => node(0, offset, TOP),
                RIGHT => node(offset, size - 1, RIGHT),
                BOTTOM => node(size - 1, offset, BOTTOM),
                _ => node(offset, 0, LEFT),
            })
            .collect()
    };
    let mut result = [[INF; 4]; 4];
    for (from, row) in result.iter_mut().enumerate() {
        let mut distances = vec![INF; graph.len()];
        let mut queue = BinaryHeap::new();
        for start in boundary(from) {
            distances[start] = 0;
            queue.push(Reverse((0, start)));
        }
        while let Some(Reverse((distance, current))) = queue.pop() {
            if distance != distances[current] {
                continue;
            }
            for &(next, cost) in &graph[current] {
                let candidate = distance + cost;
                if candidate < distances[next] {
                    distances[next] = candidate;
                    queue.push(Reverse((candidate, next)));
                }
            }
        }
        for (to, transfer) in row.iter_mut().enumerate() {
            *transfer = boundary(to)
                .into_iter()
                .map(|cell| distances[cell])
                .min()
                .unwrap_or(INF);
        }
    }
    Ok(result)
}

fn parse_rooms(data: &str) -> Result<HashMap<char, Room>, String> {
    let mut rooms = HashMap::new();
    let mut current: Option<(String, Layout, Layout)> = None;

    for (line_index, raw_line) in data.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with("Room ") {
            if let Some((name, recursive, mundane)) = current.take() {
                insert_room(&mut rooms, name, recursive, mundane)?;
            }

            let name = line
                .strip_prefix("Room ")
                .and_then(|header| header.strip_suffix(':'))
                .and_then(|name| name.trim().strip_prefix('"'))
                .and_then(|name| name.strip_suffix('"'))
                .ok_or_else(|| format!("invalid room header on line {}", line_index + 1))?;

            if name.chars().count() != 1 {
                return Err(format!(
                    "room name on line {} must be one character",
                    line_index + 1
                ));
            }

            current = Some((name.to_string(), Vec::new(), Vec::new()));
            continue;
        }

        let (_, recursive, mundane) = current.as_mut().ok_or_else(|| {
            format!(
                "found layout data before a room header on line {}",
                line_index + 1
            )
        })?;
        let row: Vec<char> = line.chars().collect();

        if row.iter().all(|cell| *cell == '.' || *cell == '#') {
            mundane.push(row);
        } else if row.iter().all(|cell| cell.is_ascii_alphanumeric()) {
            recursive.push(row);
        } else {
            return Err(format!("invalid layout row on line {}", line_index + 1));
        }
    }

    if let Some((name, recursive, mundane)) = current {
        insert_room(&mut rooms, name, recursive, mundane)?;
    }
    if rooms.is_empty() {
        return Err("no room definitions found".to_string());
    }

    let base = rooms.values().next().unwrap().layout_recursive.len();
    for room in rooms.values() {
        if room.layout_recursive.len() != base
            || room.layout_mundane.len() != base
            || room
                .layout_recursive
                .iter()
                .chain(room.layout_mundane.iter())
                .any(|row| row.len() != base)
        {
            return Err(format!(
                "room '{}' layouts must all be square and have the same size",
                room.name
            ));
        }
        for name in room.layout_recursive.iter().flatten() {
            if !rooms.contains_key(name) {
                return Err(format!(
                    "room '{}' references undefined room '{}'",
                    room.name, name
                ));
            }
        }
    }

    Ok(rooms)
}

fn insert_room(
    rooms: &mut HashMap<char, Room>,
    name: String,
    recursive: Layout,
    mundane: Layout,
) -> Result<(), String> {
    let key = name
        .chars()
        .next()
        .ok_or_else(|| "room name cannot be empty".to_string())?;
    if rooms.contains_key(&key) {
        return Err(format!("duplicate room definition '{}'", name));
    }
    if recursive.is_empty() || mundane.is_empty() {
        return Err(format!("room '{}' is missing one of its layouts", name));
    }
    rooms.insert(
        key,
        Room {
            name,
            layout_recursive: recursive,
            layout_mundane: mundane,
        },
    );
    Ok(())
}

fn task_one(data: &str) -> i64 {
    let rooms = parse_rooms(data).expect("failed to parse room definitions");
    rooms
        .get(&'T')
        .expect("room 'T' not found")
        .shortest_path_after_eight_calls(&rooms)
        .expect("failed to search recursive room layout")
        .unwrap_or(0) as i64
}

#[cfg(test)]
mod tests {
    use crate::*;

    const EXAMPLE_DATA: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test_task_one() {
        assert_eq!(task_one(EXAMPLE_DATA), 19472200);
    }
}
