
use std::collections::HashSet;

use crate::read_input_lines;

const UNKNOWN: char = '.';

#[derive(PartialEq)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left
}


pub fn solve_day_9() {
    let traces: Vec<Vec<char>> = read_input_lines("day9")
        .iter().map(|line| line.chars().collect())
        .collect();

    let resolved_traces = resolve_all(&traces);
    let result = cost(&resolved_traces);

    println!("stage 1: cost: {result}");

    let resolved_traces = try_remaining(&resolved_traces);
    let result = cost(&resolved_traces.unwrap());
    println!("stage 2: cost: {result}");
}

fn try_remaining(traces: &Vec<Vec<char>>) -> Option<Vec<Vec<char>>> {
    let (has_loop, valid) = check_loop(traces);
    if is_finished(traces) {
        if has_loop && valid {
            return Some(traces.clone());
        }
        return Option::None;
    }
    if has_loop || !valid {
        return Option::None;
    }
    let mut next_row = 0;
    let mut next_col = 0;
    let mut found = false;
    for row in 0..traces.len() {
        for col in 0..traces[0].len() {
            if traces[row][col] == UNKNOWN {
                for direction in [Direction::Bottom, Direction::Left, Direction::Right, Direction::Top] {
                    if let Some(trace) = get_relative(row, col, &direction, traces) {
                        if trace != UNKNOWN && can_connect(Some(trace), &direction) {
                            next_row = row;
                            next_col = col;
                            found = true;
                            break;
                        }
                    }
                }
            }
        }
    }
    if !found {
        return Option::None;
    }
    let options = options(next_row, next_col, &traces);
    if options.is_empty() {
        return Option::None;
    }
    for option in options {
        let mut next_traces = traces.clone();
        next_traces[next_row][next_col] = option;
        next_traces = resolve_all(&next_traces);
        if let Some(result) = try_remaining(&next_traces) {
            return Some(result);
        }
    }
    return Option::None;
}

fn is_finished(traces: &Vec<Vec<char>>) -> bool {
    for row in 0..traces.len() {
        for col in 0..traces[0].len() {
            if traces[row][col] == UNKNOWN {
                return false;
            }
        }
    }
    return true;
}

fn options(row: usize, col: usize, traces: &Vec<Vec<char>>) -> Vec<char> {
    let mut result = Vec::new();
    let bottom_trace = get_relative(row, col, &Direction::Bottom, traces);
    let right_trace = get_relative(row, col, &Direction::Right, traces);
    let top_trace = get_relative(row, col, &Direction::Top, traces);
    let left_trace = get_relative(row, col, &Direction::Left, traces);
    let bottom = can_connect(bottom_trace, &Direction::Bottom);
    let right = can_connect(right_trace, &Direction::Right);
    let top = can_connect(top_trace, &Direction::Top);
    let left = can_connect(left_trace, &Direction::Left);
    if bottom && right && ((bottom_trace.unwrap() != UNKNOWN && right_trace.unwrap() == UNKNOWN) || (bottom_trace.unwrap() == UNKNOWN && right_trace.unwrap() != UNKNOWN)) {
        result.push('F');
    }
    if bottom && top && ((bottom_trace.unwrap() != UNKNOWN && top_trace.unwrap() == UNKNOWN) || (bottom_trace.unwrap() == UNKNOWN && top_trace.unwrap() != UNKNOWN)) {
        result.push('|');
    }
    if bottom && left && ((bottom_trace.unwrap() != UNKNOWN && left_trace.unwrap() == UNKNOWN) || (bottom_trace.unwrap() == UNKNOWN && left_trace.unwrap() != UNKNOWN)) {
        result.push('7');
    }
    if right && top && ((right_trace.unwrap() != UNKNOWN && top_trace.unwrap() == UNKNOWN) || (right_trace.unwrap() == UNKNOWN && top_trace.unwrap() != UNKNOWN)) {
        result.push('L');
    }
    if right && left && ((right_trace.unwrap() != UNKNOWN && left_trace.unwrap() == UNKNOWN) || (right_trace.unwrap() == UNKNOWN && left_trace.unwrap() != UNKNOWN))  {
        result.push('-');
    }
    if  top && left && ((top_trace.unwrap() != UNKNOWN && left_trace.unwrap() == UNKNOWN) || (top_trace.unwrap() == UNKNOWN && left_trace.unwrap() != UNKNOWN)) {
        result.push('J');
    }
    return result;
}

fn resolve_all(traces: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut resolved_traces = traces.clone();
    let mut change = true;
    while change {
        change = false;
        for row in 0..traces.len() {
            for col in 0..traces[0].len() {
                if let Some(new_trace) = resolve(row, col, &resolved_traces) {
                    change = true;
                    resolved_traces[row][col] = new_trace;
                }
            }
        }
    }
    return resolved_traces;
}

fn check_loop(traces: &Vec<Vec<char>>) -> (bool, bool) {
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut loop_detected = false;
    for row in 0..traces.len() {
        for col in 0..traces[0].len() {
            if visited.contains(&(row, col)) {
                continue;
            }
            if loop_detected && traces[row][col] != '#' && traces[row][col] != UNKNOWN {
                return (true, false);
            }
            let (is_loop, valid, in_loop) = get_loop((row, col), traces);
            if !valid {
                return (is_loop, false)
            }
            if is_loop {
                for cord in visited.clone() {
                    if !in_loop.contains(&cord) && traces[cord.0][cord.1] != '#' && traces[cord.0][cord.1] != UNKNOWN {
                        return (true, false);
                    } 
                }
                loop_detected = true;
            }
            for coord in in_loop {
                visited.insert(coord);
            }
        }
    }
    return (loop_detected, true);
}

fn start_dir(trace: char) -> Direction {
    return match trace {
        '|' => Direction::Bottom,
        '-' => Direction::Left,
        'F' => Direction::Right,
        '7' => Direction::Bottom,
        'L' => Direction::Top,
        'J' => Direction::Left,
        _default => panic!("no valid trace"),
    }
}

fn get_loop(start: (usize, usize), traces: &Vec<Vec<char>>) -> (bool, bool, Vec<(usize, usize)>) {
    if traces[start.0][start.1] == UNKNOWN {
        let (row, col) = start;
        let bottom_trace = get_relative(row, col, &Direction::Bottom, traces);
        let right_trace = get_relative(row, col, &Direction::Right, traces);
        let top_trace = get_relative(row, col, &Direction::Top, traces);
        let left_trace = get_relative(row, col, &Direction::Left, traces);
        let bottom = can_connect(bottom_trace, &Direction::Bottom);
        let right = can_connect(right_trace, &Direction::Right);
        let top = can_connect(top_trace, &Direction::Top);
        let left = can_connect(left_trace, &Direction::Left);
        let neighbours = [(bottom, bottom_trace), (right, right_trace), (top, top_trace), (left, left_trace)];
        if neighbours.iter().filter(|(can_connect, trace)| *can_connect && trace.is_some() && trace.unwrap() != UNKNOWN && trace.unwrap() != '#').count() > 2 {
            return (false, false, Vec::from([start]));
        }
        if neighbours.iter().filter(|(can_connect, _)| *can_connect).count() == 1 && neighbours.iter().filter(|(can_connect, trace)| *can_connect && trace.is_some() && trace.unwrap() != UNKNOWN && trace.unwrap() != '#').count() == 1 {
            return (false, false, Vec::from([start]));
        }
        return (false, true, Vec::from([start]))
    }
    if traces[start.0][start.1] == '#' {
        return (false, true, Vec::from([start]));
    }
    let mut visited: Vec<(usize, usize)> = Vec::new();
    let mut current = start;
    let mut from_dir = start_dir(traces[start.0][start.1]);
    while visited.len() < traces.len() * traces[0].len() - 1 {
        let (row, col) = current;
        let contains = visited.contains(&current);
        visited.push(current);
        (from_dir, current) = match traces[row][col] {
            '|' => {
                if from_dir == Direction::Bottom {
                    (Direction::Bottom, (row - 1, col))
                } else if from_dir == Direction::Top {
                    (Direction::Top, (row + 1, col))
                } else {
                    return (false, false, visited);
                }
            },
            '-' => {
                if from_dir == Direction::Left {
                    (Direction::Left, (row, col + 1))
                } else if from_dir == Direction::Right {
                    (Direction::Right, (row, col - 1))
                } else {
                    return (false, false, visited);
                }
            },
            'F' => {
                if from_dir == Direction::Bottom {
                    (Direction::Left, (row, col + 1))
                } else if from_dir == Direction::Right {
                    (Direction::Top, (row + 1, col))
                } else {
                    return (false, false, visited);
                }
            },
            '7' => {
                if from_dir == Direction::Bottom {
                    (Direction::Right, (row, col - 1))
                } else if from_dir == Direction::Left {
                    (Direction::Top, (row + 1, col))
                } else {
                    return (false, false, visited);
                }
            },
            'L' => {
                if from_dir == Direction::Top {
                    (Direction::Left, (row, col + 1))
                } else if from_dir == Direction::Right {
                    (Direction::Bottom, (row - 1, col))
                } else {
                    return (false, false, visited);
                }
            },
            'J' => {
                if from_dir == Direction::Top {
                    (Direction::Right, (row, col - 1))
                } else if from_dir == Direction::Left {
                    (Direction::Bottom, (row - 1, col))
                } else {
                    return (false, false, visited);
                }
            },
            UNKNOWN => return (false, true, visited),
            _default => return (false, false, visited),
        };
        if contains {
            return (true, true, visited);
        }
    }
    return (false, true, visited);
}

fn cost(traces: &Vec<Vec<char>>) -> u64 {
    let mut cost = 0;

    for row in 0..traces.len() {
        for col in 0..traces[0].len() {
            cost += base_cost(traces[row][col]) * (1 + row + 1000 * col) as u64;
        }
    }

    return cost;
}

fn base_cost(trace: char) -> u64 {
    return match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _default => 0,
    }
}

fn resolve(row: usize, col: usize, traces: &Vec<Vec<char>>) -> Option<char> {
    if traces[row][col] != UNKNOWN {
        return Option::None;
    }
    let bottom_trace = get_relative(row, col, &Direction::Bottom, traces);
    let right_trace = get_relative(row, col, &Direction::Right, traces);
    let top_trace = get_relative(row, col, &Direction::Top, traces);
    let left_trace = get_relative(row, col, &Direction::Left, traces);
    let bottom = can_connect(bottom_trace, &Direction::Bottom);
    let right = can_connect(right_trace, &Direction::Right);
    let top = can_connect(top_trace, &Direction::Top);
    let left = can_connect(left_trace, &Direction::Left);
    if bottom && right && ((!top && !left) || (bottom_trace.unwrap_or(UNKNOWN) != UNKNOWN && right_trace.unwrap_or(UNKNOWN) != UNKNOWN)) {
        return Some('F');
    }
    if bottom && top && ((!right && !left) || (bottom_trace.unwrap_or(UNKNOWN) != UNKNOWN && top_trace.unwrap_or(UNKNOWN) != UNKNOWN)) {
        return Some('|');
    }
    if bottom && left && ((!right && !top) || (bottom_trace.unwrap_or(UNKNOWN) != UNKNOWN && left_trace.unwrap_or(UNKNOWN) != UNKNOWN)) {
        return Some('7');
    }
    if right && top && ((!bottom &&  !left) || (right_trace.unwrap_or(UNKNOWN) != UNKNOWN && top_trace.unwrap_or(UNKNOWN) != UNKNOWN)) {
        return Some('L');
    }
    if right && left && ((!bottom && !top) || (right_trace.unwrap_or(UNKNOWN) != UNKNOWN && left_trace.unwrap_or(UNKNOWN) != UNKNOWN))  {
        return Some('-');
    }
    if  top && left && ((!bottom && !right) || (top_trace.unwrap_or(UNKNOWN) != UNKNOWN && left_trace.unwrap_or(UNKNOWN) != UNKNOWN)) {
        return Some('J');
    }
    let all = [bottom, right, top, left];
    if all.iter().filter(|can_connect| **can_connect).count() <= 1 {
        if bottom_trace.unwrap_or('%') == UNKNOWN || right_trace.unwrap_or('%') == UNKNOWN || top_trace.unwrap_or('%') == UNKNOWN || left_trace.unwrap_or('%') == UNKNOWN {
            return Some('#');
        } else if all.iter().filter(|can_connect| **can_connect).count() == 0 {
            return Some('#');
        }
    }
    return Option::None;
}

fn get_relative(row: usize, col: usize, direction: &Direction, traces: &Vec<Vec<char>>) -> Option<char> {
    let row = match direction {
        Direction::Bottom => {
            if row + 1 >= traces.len() {
                return Option::None;
            }
            row + 1
        },
        Direction::Top => {
            if row == 0 {
                return Option::None;
            }
            row - 1
        },
        _default => row
    };
    let col = match direction {
        Direction::Right => {
            if col + 1 >= traces[0].len() {
                return Option::None;
            }
            col + 1
        },
        Direction::Left => {
            if col == 0 {
                return Option::None;
            }
            col - 1
        },
        _default => col
    };
    return Some(traces[row][col]);
}

fn can_connect(trace: Option<char>, direction: &Direction) -> bool {
    let Some(trace) = trace else {
        return false;
    };
    return match direction {
        Direction::Bottom => trace == '|' || trace == 'L' || trace == 'J' || trace == UNKNOWN,
        Direction::Right => trace == '-' || trace == '7' || trace == 'J' || trace == UNKNOWN,
        Direction::Top => trace == '|' || trace == 'F' || trace == '7' || trace == UNKNOWN,
        Direction::Left => trace == '-' || trace == 'F' || trace == 'L' || trace == UNKNOWN,
    }
}