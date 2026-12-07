
use std::collections::{HashMap, HashSet};

use crate::{day5::Button::{Append, Delete, Divide, Multiply, Replace, ToOctal}, read_input_lines};


enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    ToOctal,
    Delete,
}

pub fn solve_day_5() {
    let btns: Vec<Button> = read_input_lines("day5")[0]
        .split(" ")
        .map(|btn| parse_btn(btn))
        .collect();
    let mut explored = HashMap::new();
    let result: u128 = explore(3, 0, &mut explored, 0, &btns).unwrap().iter().sum();

    println!("stage 1: sum: {result}");

    let result: u128 = explore2(4, &btns).iter().sum();

    println!("stage 2: sum: {result}");
}

fn explore(max_depth: u8, current_depth: u8, explored: &mut HashMap<u8, Vec<u128>>, number: u128, buttons: &Vec<Button>) -> Option<HashSet<u128>> {
    if explored.get(&current_depth).is_some_and(|explored| explored.contains(&number)) {
        return Option::None;
    }
    let explored_list = explored.get_mut(&current_depth);
    if let Some(explored_list) = explored_list {
        explored_list.push(number);
    } else {
        explored.insert(current_depth, Vec::from([number]));
    }
    if current_depth >= max_depth {
        return Option::Some(HashSet::from([number]));
    }
    let mut explored: HashSet<u128> = buttons.iter()
        .map(|btn| apply(&number, btn))
        .map(|number| explore(max_depth, current_depth + 1, explored, number, buttons))
        .filter_map(|result| result)
        .flatten()
        .collect();
    explored.insert(number);
    return Some(explored);
}


fn explore2(max_digits: usize, buttons: &Vec<Button>) -> HashSet<u128> {
    let mut explored = HashSet::new();
    let mut to_explore =  HashSet::from([0]);
    while !to_explore.is_empty() {
        let mut new_to_explore = HashSet::new();
        let mut new_explored = explored.clone();
        for btn in buttons {
            let to_explore_clone = to_explore.clone();
            for number in to_explore_clone {
                if explored.contains(&number) {
                    continue;
                }
                new_explored.insert(number);
                let new_number = apply(&number, btn);
                if new_number.to_string().len() > max_digits {
                    continue;
                }
                new_to_explore.insert(new_number);
            }
        }
        to_explore = new_to_explore;
        explored = new_explored;
    }
    return explored;
}


fn apply(current: &u128, btn: &Button) -> u128 {
    return match btn {
        Append(digit) => if *current == 0 {
            *digit as u128
        } else {
            (current.to_string() + &digit.to_string()).parse().unwrap()
        },
        Multiply(factor) => current * *factor as u128,
        Divide(divisor) => current / *divisor as u128,
        Replace(pattern, result) => current.to_string().replace(&pattern.to_string(), &result.to_string()).parse().unwrap(),
        ToOctal => format!("{:o}", current).parse().unwrap(),
        Delete => if current.to_string().len() > 1 {
            current.to_string()[0..current.to_string().len() - 1].parse().unwrap()
        } else {
            0
        },
    }
}

fn parse_btn(btn: &str) -> Button {
    let btn = btn.replace("[", "").replace("]", "");

    if btn == "bksp" {
        return Button::Delete;
    }

    if btn == "oct" {
        return Button::ToOctal;
    }

    if btn.contains("->") {
        let first = btn[0..1].parse().unwrap();
        let second = btn[btn.len() -1 .. btn.len()].parse().unwrap();
        return Replace(first, second);
    }

    if btn.starts_with("/") {
        return Divide(btn[1..].parse().unwrap())
    }

    if btn.starts_with("*") {
        return Multiply(btn[1..].parse().unwrap())
    }

    return Append(btn.parse().unwrap());
}