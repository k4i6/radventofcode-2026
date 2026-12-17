use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}};

use crate::read_input_lines;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    fn invert(&self) -> Self {
        return match self {
            Direction::Bottom => Direction::Top,
            Direction::Top => Direction::Bottom,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn to_coordinates(&self, rows: usize, cols: usize) -> (usize, usize) {
        match self {
            Direction::Bottom => (rows - 1, cols / 2),
            Direction::Top => (0, cols / 2),
            Direction::Left => (rows / 2, 0),
            Direction::Right => (rows / 2, cols - 1),
        }
    }
}

pub fn solve_day_12() {
    let mut input = read_input_lines("day12");
    input.reverse();
    let mut rooms: HashMap<char, (Vec<Vec<char>>, Vec<Vec<bool>>)> = HashMap::new();
    while !input.is_empty() {
        let room = input.pop().unwrap().chars().skip_while(|c| *c != '"').skip(1).next().unwrap();
        input.pop().unwrap();
        let mut recursion = Vec::new();
        loop {
            let next = input.pop().unwrap();
            if next.is_empty() {
                break;
            }
            recursion.push(next.chars().collect());
        }
        let mut pattern = Vec::new();
        loop {
            let next = input.pop();
            if next == Option::None {
                break;
            }
            let next = next.unwrap();
            if next.is_empty() {
                input.pop();
                break;
            }
            pattern.push(next.chars().map(|c| c == '.').collect());
        }
        rooms.insert(room, (recursion, pattern));
    }
    let mut distances: HashMap<char, HashMap<Direction, HashMap<Direction, u128>>> = HashMap::new();
    for (room, (_, pattern)) in rooms.iter() {
        let rows = pattern.len();
        let cols = pattern[0].len();
        for from in [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left] {
            for to in [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left] {
                let Some(cost) = shortest_path(&pattern, from.to_coordinates(rows, cols), to.to_coordinates(rows, cols)) else {
                    continue;
                };
                distances.entry(*room).or_insert(HashMap::new()).entry(from).or_insert(HashMap::new()).entry(to).insert_entry(cost);
            }
        }
    }
    for _ in 0..8 {
        let mut new_distances: HashMap<char, HashMap<Direction, HashMap<Direction, u128>>> = HashMap::new();
        for (room, (map, _)) in rooms.iter() {
            let rows = map.len();
            let cols = map[0].len();
            for from in [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left] {
                for to in [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left] {
                    let Some(cost) = shortest_route(&map, &distances, from.to_coordinates(rows, cols), to.to_coordinates(rows, cols), &from, &to) else {
                        continue;
                    };
                    new_distances.entry(*room).or_insert(HashMap::new()).entry(from).or_insert(HashMap::new()).entry(to).insert_entry(cost);
                }
            }
        }
        distances = new_distances;
    }
    let map = rooms[&'T'].0.clone();
    let rows = map.len();
    let cols = map[0].len();
    let result = shortest_route(&map, &distances, Direction::Left.to_coordinates(rows, cols), Direction::Right.to_coordinates(rows, cols), &Direction::Left, &Direction::Right).unwrap();

    println!("stage 1: {result}");

}

#[derive(Eq, PartialEq)]
struct ExploredPoint {
    point: (usize, usize),
    cost: u128,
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
struct ExploredPointDirection {
    point: (usize, usize),
    cost: u128,
    from: Direction,
}

impl Ord for ExploredPointDirection {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.cost.cmp(&other.cost);
    }
}

impl PartialOrd for ExploredPointDirection {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        return Some(self.cmp(other));
    }
}

fn shortest_path(map: &Vec<Vec<bool>>, start: (usize, usize), end: (usize, usize)) -> Option<u128> {
    let mut min = Option::None;
    let mut explored: HashSet<(usize, usize)> = HashSet::new();
    let mut costs: BinaryHeap<Reverse<ExploredPoint>> = BinaryHeap::new();
    costs.push(Reverse(ExploredPoint{ point: start, cost: 0 }));
    while let Some(next) = costs.pop() {
        let cost = next.0.cost + 1;
        if let Some(min_cost) = min {
            if cost >= min_cost {
                break;
            }
        }
        for option in options(next.0.point, map) {
            if option == end {
                min = Some(cost);
            } else if !explored.contains(&option) {
                costs.push(Reverse(ExploredPoint { point: option, cost }));
            }
            explored.insert(option);
        }
    }

    return min;
}

fn shortest_route(map: &Vec<Vec<char>>, distances: &HashMap<char, HashMap<Direction, HashMap<Direction, u128>>>, start: (usize, usize), end: (usize, usize), from: &Direction, to: &Direction) -> Option<u128> {
    let mut min = Option::None;
    let mut explored: HashSet<(usize, usize, Direction)> = HashSet::new();
    let mut costs: BinaryHeap<Reverse<ExploredPointDirection>> = BinaryHeap::new();
    costs.push(Reverse(ExploredPointDirection{ point: start, cost: 0, from: from.clone() }));
    while let Some(next) = costs.pop() {
        let cost = next.0.cost;
        if let Some(min_cost) = min {
            if cost >= min_cost {
                break;
            }
        }
        if next.0.point == end {
            let Some(cost_addition) = distances.get(&map[next.0.point.0][next.0.point.1])
                .and_then(|distances| distances.get(&next.0.from))
                .and_then(|distances| distances.get(&to)) else {
                continue;
            };
            let new_cost = cost + cost_addition;
            min = Some(min.map(|current| std::cmp::min(current, new_cost)).unwrap_or(new_cost));
            continue;
        }
        for (row, col, to) in directions(next.0.point, map, &next.0.from) {
            let Some(cost_addition) = distances.get(&map[next.0.point.0][next.0.point.1])
                .and_then(|distances| distances.get(&next.0.from))
                .and_then(|distances| distances.get(&to)) else {
                explored.insert((row, col, to.invert()));
                continue;
            };
            let new_cost = cost + cost_addition + 1;
            if !explored.contains(&(row, col, to.invert())) {
                costs.push(Reverse(ExploredPointDirection { point: (row, col), cost: new_cost, from: to.invert() }));
            }
            explored.insert((row, col, to.invert()));
        }
    }
    return min;
}

fn directions(point: (usize, usize), map: &Vec<Vec<char>>, from: &Direction) -> Vec<(usize, usize, Direction)> {
    let mut candidates = Vec::new();
    let (row, col) = point;
    if row + 1 < map.len() {
        candidates.push((row + 1, col, Direction::Bottom));
    }
    if row > 0 {
        candidates.push((row - 1, col, Direction::Top));
    }
    if col + 1< map[0].len() {
        candidates.push((row, col + 1, Direction::Right));
    }
    if col > 0 {
        candidates.push((row, col - 1, Direction::Left));
    }
    return candidates.into_iter().filter(|(_, _, direction)| direction != from).collect();
}


fn options(point: (usize, usize), map: &Vec<Vec<bool>>) -> Vec<(usize, usize)> {
    let mut candidates = Vec::new();
    let (row, col) = point;
    if row + 1 < map.len() {
        candidates.push((row + 1, col));
    }
    if row > 0 {
        candidates.push((row - 1, col));
    }
    if col + 1< map[0].len() {
        candidates.push((row, col + 1));
    }
    if col > 0 {
        candidates.push((row, col - 1));
    }
    return candidates.into_iter().filter(|(row, col)| map[*row][*col]).collect();
}