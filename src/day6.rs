use std::collections::{HashMap, HashSet};

use crate::read_input_lines;

const COORD_1: (i64, i64) = (47,30);
const COORD_2: (i64, i64) = (29,59);
const COORD_3: (i64, i64) = (56, 35);

pub fn solve_day_6() {
    let connections: Vec<(u64, Vec<u64>)> = read_input_lines("day6").into_iter()
        .map(|line| {
            let (number, list) = line.split_at(line.find('-').unwrap());
            return (number.parse().unwrap(), list.replace("-", "").split(",").map(|number| number.parse().unwrap()).collect())
        })
        .collect();
    let connections = to_map(&connections);
    let mut lights: HashSet<&u64> = connections.iter().filter(|(_, connections)| connections.len() < 4).map(|(light, _)| light).collect();
    let mut visited_lights = lights.clone();
    while lights.len() > 1 {
        visited_lights.extend(lights.clone());
        lights = lights.iter().map(|light| connections.get(light).unwrap()).flatten().filter(|light| !visited_lights.contains(light)).collect();
    }
    let middle_light = lights.iter().next().unwrap();
    
    println!("stage 1: middle light: {middle_light}");

    let matrix = construct_matrix(&connections);
    let matrix = find_correct_rotated_matrix(&matrix, COORD_1, COORD_2, COORD_3);
    let (row_offset, col_offset) = get_offsets(&matrix, COORD_1);
    let (row_index, col_index) = extract_coordinates(&row_offset, &col_offset, &matrix, &2026);

    println!("stage 2: coordinates: ({row_index}, {col_index})");
}

fn to_map(connections: &Vec<(u64, Vec<u64>)>) -> HashMap<u64, HashSet<u64>> {
    let mut result = HashMap::new();
    for (number, list) in connections {
        let connections = result.entry(*number).or_insert(HashSet::new());
        connections.extend(list);
        for number2 in list {
            let connections = result.entry(*number2).or_insert(HashSet::new());
            connections.insert(*number);
        }
    }
    return result;
}

fn extract_coordinates(offset_row: &i64, offset_col: &i64, matrix: &Vec<Vec<&u64>>, value: &u64) -> (i64, i64) {
    let (row_index, row) = matrix.iter().enumerate().filter(|(_, row)| row.contains(&value)).next().unwrap();
    let col_index = row.iter().position(|val| *val == value).unwrap();
    return (row_index as i64 + offset_row, col_index as i64 + offset_col);
}

fn construct_matrix(connections: &HashMap<u64, HashSet<u64>>) -> Vec<Vec<&u64>> {
    let mut result = Vec::new();
    let mut current = connections.iter().filter(|(_, connections)| connections.len() == 2).map(|(light, _)| light).next().unwrap();
    let mut visited = HashSet::from([current]);

    loop {
        let mut row: Vec<&u64> = Vec::new();
        let mut neighbours: Vec<&u64>;
        let next_neighbour_count = connections.get(current).unwrap().iter().filter(|light| !visited.contains(light)).count();
        loop {
            row.push(current);
            visited.insert(current);
            neighbours = connections.get(current).unwrap().iter().filter(|light| !visited.contains(light)).collect();
            if neighbours.len() == next_neighbour_count - 1 {
                break;
            }
            current = connections.get(current).unwrap().iter()
                .filter(|light| !visited.contains(light))
                .filter(|light| connections.get(*light).unwrap().iter().any(|light| visited.contains(light) && light != current))
                .next()
                .or(
                    connections.get(current).unwrap().iter()
                    .filter(|light| !visited.contains(light))
                    .filter(|light| connections.get(*light).unwrap().iter().count() < 4)
                    .next()
                )
                .or(
                    connections.get(current).unwrap().iter()
                        .filter(|light| !visited.contains(light))
                        .next()
                )
                .unwrap();
        }
        result.push(row.clone());
        if neighbours.is_empty() {
            break;
        }
        current = connections.get(row.iter().next().unwrap()).unwrap().iter().filter(|light| !visited.contains(light) && connections.get(*light).unwrap().iter().any(|light| visited.contains(light) && light != current)).next().unwrap();
    }

    return result;
}

fn find_correct_rotated_matrix<'a>(matrix: &'a Vec<Vec<&'a u64>>, coord_1: (i64, i64), coord_2: (i64, i64), coord_3: (i64, i64)) -> Vec<Vec<&'a u64>> {
    let mut result = matrix.clone();
    for _ in 0..4 {
        if is_candidate(&result, coord_1, coord_2, coord_3) {
            return result;
        }
        let flipped = flip(&result.clone());
        if is_candidate(&flipped, coord_1, coord_2, coord_3) {
            return flipped;
        }
        result = rotate(&result);
    }
    panic!("no matching candidate found!!");
}

fn is_candidate(matrix: &Vec<Vec<&u64>>, coord_1: (i64, i64), coord_2: (i64, i64), coord_3: (i64, i64)) -> bool {
    let (row_offset, col_offset) = get_offsets(matrix, coord_1);
    return extract_coordinates(&row_offset, &col_offset, matrix, &2) == coord_2
        && extract_coordinates(&row_offset, &col_offset, matrix, &3) == coord_3;
}

fn get_offsets(matrix: &Vec<Vec<&u64>>, coord_1: (i64, i64)) -> (i64, i64) {
    let (row, col) = extract_coordinates(&0, &0, matrix, &1);
    return (coord_1.0 - row as i64, coord_1.1 - col as i64);
}

fn flip<'a>(matrix: &Vec<Vec<&'a u64>>) -> Vec<Vec<&'a u64>> {
    let mut result = Vec::new();
    for i in 0..matrix.len() {
        result.push(matrix[matrix.len() - 1 - i].clone());
    }
    return result;
}

fn rotate<'a>(matrix: &Vec<Vec<&'a u64>>) -> Vec<Vec<&'a u64>> {
    let transposed = transpose(matrix);
    return reverse_rows(&transposed);
}

fn transpose<'a>(matrix: &Vec<Vec<&'a u64>>) -> Vec<Vec<&'a u64>> {
    let mut result = matrix.clone();
    for row_index in 0..matrix.len() {
        for col_index in 0..matrix[0].len() {
            result[row_index][col_index] = matrix[col_index][row_index];
            result[col_index][row_index] = matrix[row_index][col_index];
        }
    }
    return result;
}

fn reverse_rows<'a>(matrix: &Vec<Vec<&'a u64>>) -> Vec<Vec<&'a u64>> {
    let mut result = Vec::new();
    for row in matrix {
        result.push(row.into_iter().rev().map(|val| *val).collect());
    }
    return result;
}