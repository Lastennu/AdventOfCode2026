fn main() {
    let data = load_data();
    println!("{:?}", task_one(&data));
    match task_two(&data) {
        Ok(answer) => println!("{:?}", answer),
        Err(error) => eprintln!("Could not fully repair board: {error}"),
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Tiles {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];

    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Connection {
    Required,
    Possible,
    Impossible,
}

impl Tiles {
    fn from_char(c: char) -> Result<Self, String> {
        match c {
            '#' => Ok(Tiles::Obstruction),
            '.' => Ok(Tiles::Damaged),
            '|' => Ok(Tiles::Vertical),
            '-' => Ok(Tiles::Horizontal),
            'F' => Ok(Tiles::BelowRight),
            '7' => Ok(Tiles::BelowLeft),
            'L' => Ok(Tiles::AboveRight),
            'J' => Ok(Tiles::AboveLeft),
            _ => Err(format!("Invalid tile character: {}", c)),
        }
    }

    fn print_time(&self) -> i64 {
        match self {
            Tiles::Vertical => 2,
            Tiles::Horizontal => 3,
            Tiles::BelowRight => 5,
            Tiles::BelowLeft => 7,
            Tiles::AboveRight => 11,
            Tiles::AboveLeft => 13,
            _ => 0,
        }
    }

    fn connection(&self, direction: Direction) -> Connection {
        match (self, direction) {
            (Tiles::Damaged, _) => Connection::Possible,
            (Tiles::Horizontal, Direction::Left | Direction::Right)
            | (Tiles::Vertical, Direction::Up | Direction::Down)
            | (Tiles::BelowRight, Direction::Right | Direction::Down)
            | (Tiles::BelowLeft, Direction::Left | Direction::Down)
            | (Tiles::AboveRight, Direction::Right | Direction::Up)
            | (Tiles::AboveLeft, Direction::Left | Direction::Up) => Connection::Required,
            _ => Connection::Impossible,
        }
    }
}

#[derive(Clone)]
struct Node {
    type_: Tiles,
    domain: Vec<Tiles>,
}

impl Node {
    fn new(type_: Tiles) -> Self {
        let domain = match type_ {
            Tiles::Damaged => vec![
                Tiles::Vertical,
                Tiles::Horizontal,
                Tiles::BelowRight,
                Tiles::BelowLeft,
                Tiles::AboveRight,
                Tiles::AboveLeft,
            ],
            _ => vec![type_],
        };
        Node { type_, domain }
    }

    fn get_domain_if_singleton(&self) -> Option<Tiles> {
        match self.domain[..] {
            [tile] => Some(tile),
            _ => None,
        }
    }
}

#[derive(Clone)]
struct Grid {
    nodes: Vec<Vec<Node>>,
}

impl Grid {
    fn new(data: &str) -> Result<Self, String> {
        let nodes = data
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| Tiles::from_char(c).map(Node::new))
                    .collect()
            })
            .collect::<Result<_, _>>()?;
        Ok(Grid { nodes })
    }

    fn time_to_print(&self) -> i64 {
        let mut total_time = 0;
        for (row, nodes) in self.nodes.iter().enumerate() {
            for (col, node) in nodes.iter().enumerate() {
                total_time += node.type_.print_time() * (1 + row as i64 + col as i64 * 1000);
            }
        }
        total_time
    }

    fn get_node(&self, row: usize, col: usize) -> Option<&Node> {
        self.nodes.get(row)?.get(col)
    }
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

fn task_one(data: &str) -> i64 {
    let mut grid = Grid::new(data).unwrap();
    propagate_domains(&mut grid).unwrap();
    grid.time_to_print()
}

fn task_two(data: &str) -> Result<i64, String> {
    let mut grid = Grid::new(data)?;
    if !solve_domains(&mut grid) {
        return Err("No single-loop repair satisfies the board constraints".to_string());
    }
    Ok(grid.time_to_print())
}

fn solve_domains(grid: &mut Grid) -> bool {
    if propagate_domains(grid).is_err() || has_premature_loop(grid) {
        return false;
    }
    let choice = grid
        .nodes
        .iter()
        .enumerate()
        .flat_map(|(row, nodes)| {
            nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| node.type_ != Tiles::Obstruction && node.domain.len() > 1)
                .map(move |(col, node)| (row, col, node.domain.len()))
        })
        .min_by_key(|&(_, _, size)| size);

    let Some((row, col, _)) = choice else {
        return true;
    };
    for tile in grid.nodes[row][col].domain.clone() {
        let mut branch = grid.clone();
        branch.nodes[row][col].domain = vec![tile];
        branch.nodes[row][col].type_ = tile;
        if solve_domains(&mut branch) {
            *grid = branch;
            return true;
        }
    }
    false
}

fn propagate_domains(grid: &mut Grid) -> Result<(), String> {
    loop {
        let mut made_changes = false;

        for row in 0..grid.nodes.len() {
            for col in 0..grid.nodes[row].len() {
                if grid.nodes[row][col].type_ == Tiles::Obstruction {
                    continue;
                }
                let old_domain = grid.nodes[row][col].domain.clone();
                let new_domain = old_domain
                    .iter()
                    .copied()
                    .filter(|&tile| {
                        Direction::ALL.into_iter().all(|direction| {
                            has_connection_support(grid, row, col, tile, direction)
                        })
                    })
                    .collect::<Vec<_>>();

                if new_domain.is_empty() {
                    return Err(format!("No tile fits at row {row}, column {col}"));
                }
                if new_domain != old_domain {
                    made_changes = true;
                    grid.nodes[row][col].domain = new_domain;
                }
                if let Some(tile) = grid.nodes[row][col].get_domain_if_singleton() {
                    grid.nodes[row][col].type_ = tile;
                }
            }
        }
        if !made_changes {
            break;
        }
    }
    Ok(())
}

fn has_premature_loop(grid: &Grid) -> bool {
    let mut ids: Vec<Vec<Option<usize>>> =
        grid.nodes.iter().map(|row| vec![None; row.len()]).collect();
    let mut count = 0;
    for (r, row) in grid.nodes.iter().enumerate() {
        for (c, node) in row.iter().enumerate() {
            if node.type_ != Tiles::Obstruction {
                ids[r][c] = Some(count);
                count += 1;
            }
        }
    }

    let mut forced = vec![Vec::new(); count];
    for r in 0..grid.nodes.len() {
        for c in 0..grid.nodes[r].len() {
            let Some(a) = ids[r][c] else { continue };
            for dir in [Direction::Right, Direction::Down] {
                let Some((nr, nc)) = neighbor_position(grid, r, c, dir) else {
                    continue;
                };
                let Some(b) = ids[nr][nc] else { continue };
                if grid.nodes[r][c]
                    .domain
                    .iter()
                    .all(|tile| tile.connection(dir) == Connection::Required)
                {
                    forced[a].push(b);
                    forced[b].push(a);
                }
            }
        }
    }

    let mut seen = vec![false; count];
    for start in 0..count {
        if seen[start] {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(id) = stack.pop() {
            component.push(id);
            for &next in &forced[id] {
                if !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        if component.len() < count && component.iter().all(|&id| forced[id].len() == 2) {
            return true;
        }
    }
    false
}

fn has_connection_support(
    grid: &Grid,
    row: usize,
    col: usize,
    tile: Tiles,
    direction: Direction,
) -> bool {
    let connects = tile.connection(direction) == Connection::Required;
    let Some((neighbor_row, neighbor_col)) = neighbor_position(grid, row, col, direction) else {
        return !connects;
    };

    grid.nodes[neighbor_row][neighbor_col]
        .domain
        .iter()
        .any(|&neighbor_tile| {
            (neighbor_tile.connection(direction.opposite()) == Connection::Required) == connects
        })
}

fn neighbor_position(
    grid: &Grid,
    row: usize,
    col: usize,
    direction: Direction,
) -> Option<(usize, usize)> {
    let position = match direction {
        Direction::Left => (row, col.checked_sub(1)?),
        Direction::Right => (row, col.checked_add(1)?),
        Direction::Up => (row.checked_sub(1)?, col),
        Direction::Down => (row.checked_add(1)?, col),
    };
    grid.get_node(position.0, position.1).map(|_| position)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_task_one() {
        assert_eq!(
            task_one(
                "F-7
|#|
L-J"
            ),
            50104
        );
        assert_eq!(
            task_one(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
            ),
            1853455
        );
    }

    #[test]
    fn test_task_two() {
        let result = task_two(
            "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        )
        .unwrap();
        assert!(result == 662985);

        assert_eq!(
            task_two(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
            )
            .unwrap(),
            2663193
        );
    }
}
