use std::collections::{BTreeSet, HashMap};

fn main() {
    let data = load_data();
    println!("{:?}", task_one(&data));
    println!("{:?}", task_two(&data));
}

struct Instruction {
    point: String,
    x: i32,
    y: i32,
    reference_point_a: Option<String>,
    reference_point_b: Option<String>,
}

fn load_data() -> String {
    include_str!("data.txt").trim().to_string()
}

fn task_one(data: &str) -> (i32, i32) {
    solve_for_point(data, "SHOVEL").unwrap_or_else(|error| panic!("{error}"))
}

fn task_two(data: &str) -> (i32, i32) {
    solve_for_point(data, "X").unwrap_or_else(|error| panic!("{error}"))
}

fn solve_for_point(data: &str, target: &str) -> Result<(i32, i32), String> {
    let instructions: Vec<Instruction> = data.lines().map(create_instruction).collect();
    let point_names: BTreeSet<&String> = instructions
        .iter()
        .flat_map(|instruction| {
            [
                Some(&instruction.point),
                instruction.reference_point_a.as_ref(),
                instruction.reference_point_b.as_ref(),
            ]
        })
        .flatten()
        .collect();
    let point_names: Vec<String> = point_names.into_iter().cloned().collect();
    let point_indices: HashMap<&str, usize> = point_names
        .iter()
        .enumerate()
        .map(|(index, point)| (point.as_str(), index))
        .collect();
    let target_index = *point_indices
        .get(target)
        .ok_or_else(|| format!("No instruction refers to {target}"))?;

    let mut equations = Vec::new();
    for instruction in &instructions {
        let mut equation = vec![0.0; point_names.len() + 2];
        let point = point_indices[instruction.point.as_str()];
        match (
            &instruction.reference_point_a,
            &instruction.reference_point_b,
        ) {
            (Some(reference_a), Some(reference_b)) => {
                let reference_a = point_indices[reference_a.as_str()];
                let reference_b = point_indices[reference_b.as_str()];
                equation[point] = 2.0;
                equation[reference_a] = -1.0;
                equation[reference_b] = -1.0;
            }
            (Some(reference), None) => {
                equation[point] = 1.0;
                equation[point_indices[reference.as_str()]] = -1.0;
            }
            (None, None) => {
                equation[point] = 1.0;
            }
            (None, Some(_)) => unreachable!("a second reference requires a first reference"),
        }
        equation[point_names.len()] = instruction.x as f64;
        equation[point_names.len() + 1] = instruction.y as f64;
        equations.push(equation);
    }

    let (x, y) = solve_coordinates(target_index, point_names.len(), equations)?;
    Ok((coordinate_to_i32(x)?, coordinate_to_i32(y)?))
}

fn solve_coordinates(
    target_index: usize,
    variable_count: usize,
    equations: Vec<Vec<f64>>,
) -> Result<(f64, f64), String> {
    let mut equations = move_target_column_last(equations, target_index, variable_count);
    let target_row = eliminate_columns(&mut equations, variable_count);
    let target_row =
        target_row.ok_or_else(|| "Target coordinates are underdetermined".to_string())?;
    extract_target_coordinates(&equations, target_row, variable_count)
}

fn move_target_column_last(
    mut equations: Vec<Vec<f64>>,
    target_index: usize,
    variable_count: usize,
) -> Vec<Vec<f64>> {
    let mut column_order: Vec<usize> = (0..variable_count)
        .filter(|&index| index != target_index)
        .collect();
    column_order.push(target_index);
    for equation in &mut equations {
        let mut ordered = vec![0.0; equation.len()];
        for (new_index, &old_index) in column_order.iter().enumerate() {
            ordered[new_index] = equation[old_index];
        }
        ordered[variable_count..].copy_from_slice(&equation[variable_count..]);
        *equation = ordered;
    }
    equations
}

fn eliminate_columns(equations: &mut [Vec<f64>], variable_count: usize) -> Option<usize> {
    const EPSILON: f64 = 1e-9;
    let mut pivot_row = 0;
    let mut target_row = None;
    for column in 0..variable_count {
        if pivot_row == equations.len() {
            break;
        }
        let mut best_row = pivot_row;
        for row in pivot_row + 1..equations.len() {
            if equations[row][column].abs() > equations[best_row][column].abs() {
                best_row = row;
            }
        }
        if equations[best_row][column].abs() < EPSILON {
            continue;
        }

        equations.swap(pivot_row, best_row);
        let pivot = equations[pivot_row][column];
        for row in pivot_row + 1..equations.len() {
            let factor = equations[row][column] / pivot;
            if factor.abs() < EPSILON {
                continue;
            }
            equations[row][column] = 0.0;
            for next_column in column + 1..variable_count + 2 {
                equations[row][next_column] -= factor * equations[pivot_row][next_column];
            }
        }
        if column == variable_count - 1 {
            target_row = Some(pivot_row);
        }
        pivot_row += 1;
    }
    target_row
}

fn extract_target_coordinates(
    equations: &[Vec<f64>],
    target_row: usize,
    variable_count: usize,
) -> Result<(f64, f64), String> {
    const EPSILON: f64 = 1e-9;
    let target_coefficient = equations[target_row][variable_count - 1];
    let has_other_unknowns = equations[target_row][..variable_count - 1]
        .iter()
        .any(|coefficient| coefficient.abs() >= EPSILON);
    if has_other_unknowns {
        return Err("Target coordinates depend on undetermined points".to_string());
    }

    Ok((
        equations[target_row][variable_count] / target_coefficient,
        equations[target_row][variable_count + 1] / target_coefficient,
    ))
}

fn coordinate_to_i32(coordinate: f64) -> Result<i32, String> {
    let rounded = coordinate.round();
    if !coordinate.is_finite()
        || (coordinate - rounded).abs() > 1e-6
        || rounded < i32::MIN as f64
        || rounded > i32::MAX as f64
    {
        return Err(format!("Coordinate {coordinate} is not a valid integer"));
    }
    Ok(rounded as i32)
}

fn create_instruction(command: &str) -> Instruction {
    let line = command.trim();
    if let Some((point, coordinates)) = line.split_once(" is at ") {
        let (x, y) = parse_coordinates(coordinates);
        Instruction {
            point: point.to_string(),
            x,
            y,
            reference_point_a: None,
            reference_point_b: None,
        }
    } else if let Some((point, offset)) = line
        .split_once(" is ")
        .filter(|(_, rest)| rest.starts_with(['+', '-']))
    {
        let (coordinates, reference) = offset
            .split_once(" from ")
            .expect("Offset instruction needs a reference point");
        let (x, y) = parse_coordinates(coordinates);
        Instruction {
            point: point.to_string(),
            x,
            y,
            reference_point_a: Some(reference.to_string()),
            reference_point_b: None,
        }
    } else if let Some((point, references)) = line.split_once(" is between ") {
        let (reference_a, reference_b) = references
            .split_once(" and ")
            .expect("Between instruction needs two reference points");
        Instruction {
            point: point.to_string(),
            x: 0,
            y: 0,
            reference_point_a: Some(reference_a.to_string()),
            reference_point_b: Some(reference_b.to_string()),
        }
    } else {
        panic!("Invalid instruction format");
    }
}

fn parse_coordinates(coordinates: &str) -> (i32, i32) {
    let (x, y) = coordinates
        .split_once(',')
        .expect("Coordinates need the form x,y");
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_task_one() {
        assert_eq!(
            task_one(
                "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            ),
            (10185, 13797)
        )
    }
}
