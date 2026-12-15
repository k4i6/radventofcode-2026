use std::{cmp::Reverse, collections::{BinaryHeap, HashSet}};

use crate::read_input_lines;

#[derive(Eq, PartialEq)]
enum Point {
    Path(bool),
    Shelter,
    Crystal,
}

#[derive(Eq, PartialEq)]
struct ExploredPoint {
    point: (usize, usize),
    cost: u64,
}

impl Ord for ExploredPoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.cost.cmp(&other.cost);
    }
}

impl PartialOrd for ExploredPoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        return Some(self.cmp(other));
    }
}

#[derive(Eq, PartialEq)]
struct ExploredState {
    robots: Vec<(usize, usize)>,
    cost: u64,
    moves: u64,
}

impl Ord for ExploredState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.cost.cmp(&other.cost);
    }
}

impl PartialOrd for ExploredState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        return Some(self.cmp(other));
    }
}

pub fn solve_day_10() {
    let regions: Vec<Vec<Vec<Point>>> = read_input_lines("day10")
        .split(|line| line.is_empty())
        .map(|region| region.iter().map(|line| line.chars().map(|point| match point {
            '#' => Point::Crystal,
            '@' => Point::Path(true),
            '.' => Point::Path(false),
            'S' => Point::Shelter,
            default => panic!("unknown char: {default}")
        }).collect()).collect()).collect();
    
    let result = regions.iter().map(|region| min_moves(region)).fold(1, |acc, moves| acc * moves);

    println!("stage 1: {result}");


    let result = regions.iter().map(|region| min_broadcast_moves(region)).fold(1, |acc, moves| acc * moves);

    println!("stage 2: {result}");
}

fn min_broadcast_moves(region: &Vec<Vec<Point>>) -> u64 {
    let mut explored: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut costs: BinaryHeap<Reverse<ExploredState>> = BinaryHeap::new();
    let mut min = upper_bound(region);
    let starts = starts(region);
    costs.push(Reverse(ExploredState{ robots: starts, moves: 0, cost: 0 }));
    while let Some(next) = costs.pop() {
        let moves = next.0.moves + 1;
        if moves >= min {
            break;
        }
        for new_state in new_states(&next.0.robots, region) {
            if new_state.iter().all(|(row, col)| region[*row][*col] == Point::Shelter) {
                min = moves;
            } else if !explored.contains(&new_state) {
                costs.push(Reverse(ExploredState { robots: new_state.clone(), moves: moves, cost: moves }));
            }
            explored.insert(new_state);
        }
    }
    return min;

}

fn upper_bound(region: &Vec<Vec<Point>>) -> u64 {
    let mut explored: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut costs: BinaryHeap<Reverse<ExploredState>> = BinaryHeap::new();
    let mut min = Option::None;
    let starts = starts(region);
    let shelters = shelters(region);
    let cost = state_cost(&starts, &shelters, 0);
    costs.push(Reverse(ExploredState{ robots: starts, moves: 0, cost: cost }));
    while let Some(next) = costs.pop() {
        let moves = next.0.moves + 1;
        if let Some(min) = min {
            if moves >= min {
                break;
            }
        }
        for new_state in new_states(&next.0.robots, region) {
            if new_state.iter().all(|(row, col)| region[*row][*col] == Point::Shelter) {
                min = Some(moves);
            } else if !explored.contains(&new_state) {
                let cost = state_cost(&new_state, &shelters, moves);
                costs.push(Reverse(ExploredState { robots: new_state.clone(), moves: moves, cost: cost }));
            }
            explored.insert(new_state);
        }
    }
    return min.unwrap();
}

fn state_cost(robots: &Vec<(usize, usize)>, shelter: &Vec<(usize, usize)>, moves: u64) -> u64 {
    return robots.iter().map(|(row, col)| shelter.iter()
        .map(|(row2, col2)| {
            let dx = row.abs_diff(*row2) as f64;
            let dy = col.abs_diff(*col2) as f64;
            dx.hypot(dy) as u64
        }).min().unwrap()).sum::<u64>() + moves;
}

fn new_states(robots: &Vec<(usize, usize)>, region: &Vec<Vec<Point>>) -> Vec<Vec<(usize, usize)>> {
    let mut states = Vec::new();
    states.push(robots.iter().map(|(row, col)| {
        if row + 1 < region.len() && region[row + 1][*col] != Point::Crystal {
            (row + 1, *col)
        } else {
            (*row, *col)
        }
    }).collect());
    states.push(robots.iter().map(|(row, col)| {
        if *row > 0 && region[row - 1][*col] != Point::Crystal {
            (row - 1, *col)
        } else {
            (*row, *col)
        }
    }).collect());
    states.push(robots.iter().map(|(row, col)| {
        if col + 1 < region[0].len() && region[*row][col+1] != Point::Crystal {
            (*row, col+1)
        } else {
            (*row, *col)
        }
    }).collect());
    states.push(robots.iter().map(|(row, col)| {
        if *col > 0 && region[*row][col-1] != Point::Crystal {
            (*row, col-1)
        } else {
            (*row, *col)
        }
    }).collect());
    return states;
}

fn min_moves(region: &Vec<Vec<Point>>) -> u64 {
    let mut result = 0;
    for start in starts(region) {
        let mut explored: HashSet<(usize, usize)> = HashSet::new();
        let mut costs: BinaryHeap<Reverse<ExploredPoint>> = BinaryHeap::new();
        let mut min = Option::None;
        costs.push(Reverse(ExploredPoint{ point: start, cost: 0 }));
        while let Some(next) = costs.pop() {
            let cost = next.0.cost + 1;
            if let Some(min_cost) = min {
                if cost >= min_cost {
                    break;
                }
            }
            for option in options(next.0.point, region) {
                if let Point::Shelter = region[option.0][option.1] {
                    min = Some(cost);
                } else if !explored.contains(&option) {
                    costs.push(Reverse(ExploredPoint { point: option, cost }));
                }
                explored.insert(option);
            }
        }
        result += min.unwrap(); 
    }

    return result;
}

fn options(point: (usize, usize), region: &Vec<Vec<Point>>) -> Vec<(usize, usize)> {
    let mut candidates = Vec::new();
    let (row, col) = point;
    if row + 1 < region.len() {
        candidates.push((row + 1, col));
    }
    if row > 0 {
        candidates.push((row - 1, col));
    }
    if col + 1< region[0].len() {
        candidates.push((row, col + 1));
    }
    if col > 0 {
        candidates.push((row, col - 1));
    }
    return candidates.into_iter().filter(|(row, col)| match region[*row][*col]{
        Point::Crystal => false,
        _ => true,
    }).collect();
}

fn starts(region: &Vec<Vec<Point>>) -> Vec<(usize, usize)> {
    return region.iter().enumerate().map(|(row, line)| line.iter().enumerate().map(move |(col, point)| (row, col, point))).flatten().filter(|(_, _, point)| if let Point::Path(start) = point {
        *start
    } else { false }).map(|(row, col, _)| (row, col)).collect();
}

fn shelters(region: &Vec<Vec<Point>>) -> Vec<(usize, usize)> {
    return region.iter().enumerate().map(|(row, line)| line.iter().enumerate().map(move |(col, point)| (row, col, point))).flatten().filter(|(_, _, point)| **point == Point::Shelter).map(|(row, col, _)| (row, col)).collect();
}