use std::collections::HashSet;

fn main() {
    let data = load_data();
    println!("squares: {}", amount_of_tree_squares(&data));
    println!("squares rotated: {}", amount_of_tree_squares_rotated(&data));
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

/// Counts axis-aligned squares whose four corners are all trees.
fn amount_of_tree_squares(data: &str) -> usize {
    let rows: Vec<&[u8]> = data.lines().map(str::as_bytes).collect();
    let Some(first_row) = rows.first() else {
        return 0;
    };

    let height = rows.len();
    let width = first_row.len();
    let mut count = 0;

    for side in 1..height.min(width) {
        for y in 0..height - side {
            for x in 0..width - side {
                let corners = [
                    rows[y][x],
                    rows[y][x + side],
                    rows[y + side][x],
                    rows[y + side][x + side],
                ];
                if corners.iter().all(|&corner| corner == b'#') {
                    count += 1;
                }
            }
        }
    }

    count
}

/// Counts squares of any orientation whose four corners are all trees.
fn amount_of_tree_squares_rotated(data: &str) -> usize {
    let rows: Vec<&[u8]> = data.lines().map(str::as_bytes).collect();
    if rows.is_empty() {
        return 0;
    }

    let height = rows.len() as isize;
    let width = rows.iter().map(|row| row.len()).min().unwrap_or(0) as isize;
    let mut squares = HashSet::new();

    for y1 in 0..height {
        for x1 in 0..width {
            for y2 in y1..height {
                for x2 in x1..width {
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    if dx == 0 && dy == 0 {
                        continue;
                    }

                    let corners = [(x1, y1), (x2, y2), (x1 - dy, y1 + dx), (x2 - dy, y2 + dx)];
                    let all_trees = corners.iter().all(|&(x, y)| {
                        (0..width).contains(&x)
                            && (0..height).contains(&y)
                            && rows[y as usize][x as usize] == b'#'
                    });
                    if all_trees {
                        let mut points = corners;
                        points.sort_unstable();
                        squares.insert(points);
                    }
                }
            }
        }
    }

    squares.len()
}

#[cfg(test)]
mod tests {
    use crate::{amount_of_tree_squares, amount_of_tree_squares_rotated};

    #[test]
    fn matches_example_programs() {
        assert_eq!(
            amount_of_tree_squares(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            amount_of_tree_squares(
                ".#..#
.....
.....
.#..#
....."
            ),
            1
        );
        assert_eq!(
            amount_of_tree_squares(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );
        assert_eq!(
            amount_of_tree_squares(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn matches_rotated_example_programs() {
        assert_eq!(
            amount_of_tree_squares_rotated(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            amount_of_tree_squares_rotated(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            amount_of_tree_squares_rotated(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            amount_of_tree_squares_rotated(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
