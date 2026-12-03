use crate::read_input_lines;

const TREE: char = '#';

pub fn solve_day_3() {
    let input = read_input_lines("day3");
    let grid: Vec<Vec<char>> = input.iter().map(|line| line.chars().into_iter().collect()).collect();
    let mut square_count = 0;
    for row in 0..grid.len() - 1 {
        for col in 0..grid[0].len() - 1 {
            for size in 1..std::cmp::min(grid.len(), grid[0].len()) {
                if row + size >= grid.len() || col + size >= grid[0].len() {
                    break;
                }
                if is_square(&grid, &row, &col, &size) {
                    square_count += 1;
                }
            }
        }
    }
    println!("stage 1: square count: {square_count}");

    let mut rotated_square_count = 0;
    for row in 0..grid.len() - 1 {
        for col in 0..grid[0].len() - 1 {
            for size in 1..std::cmp::min(grid.len(), grid[0].len()) {
                if row + size >= grid.len() || col + size >= grid[0].len() {
                    break;
                }
                for rotation in 0..size {
                    if is_rotated_square(&grid, &row, &col, &size, &rotation) {
                        rotated_square_count += 1;
                    }
                }
            }
        }
    }
    println!("stage 2: rotated square count: {rotated_square_count}");
}

fn is_square(grid: &Vec<Vec<char>>, row: &usize, col: &usize, size: &usize) -> bool {
    return grid[*row][*col] == TREE
        && grid[*row + size][*col] == TREE
        && grid[*row + size][*col + size] == TREE
        && grid[*row][*col + size] == TREE
}

fn is_rotated_square(grid: &Vec<Vec<char>>, row: &usize, col: &usize, size: &usize, rotation_count: &usize) -> bool {
    return grid[*row][*col+rotation_count] == TREE
        && grid[*row + size - rotation_count][*col] == TREE
        && grid[*row + size][*col + size - rotation_count] == TREE
        && grid[*row + rotation_count][*col + size] == TREE
}