use std::{cmp::{max, min}, collections::{HashMap, HashSet}};

use crate::read_input_lines;

#[derive(PartialEq, Hash)]
enum Instruction {
    IsAt(i64, i64),
    IsFrom(i64, i64, String),
    IsBetween(String, String),
    IsMiddleOf(String, String),
}

impl Eq for Instruction {}

pub fn solve_day_7() {
    let mut instructions = HashMap::new();
    for line in read_input_lines("day7") {
        let parsed_instructions = parse_instructions(&line);
        for (target, instruction) in parsed_instructions {
            let instruction_options = instructions.entry(target).or_insert(Vec::new());
            instruction_options.push(instruction);
        }
    }
    for (target, instruction) in add_additional_instructions(&instructions) {
        let instruction_options = instructions.entry(target).or_insert(Vec::new());
        instruction_options.push(instruction);
    }
    let mut resolved_coordinates = HashMap::new();
    let (x, y) = resolve("SHOVEL", &instructions, &mut resolved_coordinates, &Vec::new()).unwrap();

    println!("stage 1: shovel coordinates: ({x}, {y})");

    let vars = instructions.keys().clone();
    while Option::None == resolved_coordinates.get("X") {
        let count = resolved_coordinates.len();
        for var in vars.clone() {
            if resolved_coordinates.contains_key(var) {
                continue;
            }
            let _ = resolve(var, &instructions, &mut resolved_coordinates, &Vec::new());
            if resolved_coordinates.get("X").is_some() {
                break;
            }
        }
        check_between_connections(&instructions, &mut resolved_coordinates);
        if count == resolved_coordinates.len() {
            panic!("no progress anymore")
        }
    }
    let (x, y) = resolved_coordinates.get("X").unwrap();
    
    println!("stage 2: X coordinates: ({x}, {y})");
}

fn resolve(target: &str, instructions: &HashMap<String, Vec<Instruction>>, resolved: &mut HashMap<String, (i64, i64)>, searched: &Vec<String>) -> Option<(i64, i64)> {
    if let Some(coordinates) = resolved.get(target) {
        return Some(*coordinates);
    }
    if searched.contains(&target.to_string()) {
        return Option::None;
    }
    let instruction_list = instructions.get(target);
    if instruction_list.is_none() {
        return Option::None;
    }
    let mut searched = searched.clone();
    searched.push(target.to_string());
    for instruction in instruction_list.unwrap() {
        let coordinate = match instruction {
            Instruction::IsAt(x, y) => Some((*x, *y)),
            Instruction::IsFrom(offset_x, offset_y, target) => 'arm: {
                if let Some((x_target, y_target)) = resolve(target, instructions, resolved, &searched) {
                    break 'arm Some((x_target + offset_x, y_target + offset_y))
                }
                Option::None
            }
            Instruction::IsBetween(a, b) => 'arm: {
                let coordinates_a = resolve(a, instructions, resolved, &searched);
                if coordinates_a.is_none() {
                    break 'arm Option::None
                }
                let coordinates_b = resolve(b, instructions, resolved, &searched);
                if coordinates_b.is_none() {
                    break 'arm Option::None
                }
                let (x_a, y_a) = coordinates_a.unwrap();
                let (x_b, y_b) = coordinates_b.unwrap();
                let delta_x = (max(x_a, x_b) - min(x_a, x_b)) / 2;
                let delta_y = (max(y_a, y_b) - min(y_a, y_b)) / 2;
                Some((max(x_a, x_b) - delta_x, max(y_a, y_b) - delta_y))
            }
            Instruction::IsMiddleOf(a, b) => 'arm: {
                let coordinates_a = resolve(a, instructions, resolved, &searched);
                if coordinates_a.is_none() {
                    break 'arm Option::None
                }
                let coordinates_b = resolve(b, instructions, resolved, &searched);
                if coordinates_b.is_none() {
                    break 'arm Option::None
                }
                let (x_a, y_a) = coordinates_a.unwrap();
                let (x_b, y_b) = coordinates_b.unwrap();
                Some((2 * x_a - x_b, 2 * y_a - y_b))
            }
        };
        if let Some(coordinates) = coordinate {
            resolved.insert(target.to_string(), coordinates);
            return Some(coordinates);
        }

    }
    return Option::None;
}

fn parse_instructions(instruction: &str) -> Vec<(String, Instruction)> {
    let target: String = instruction.chars().take_while(|char| *char != ' ').collect();
    let instructions = if instruction.contains("at") {
        let (x, y) = instruction.replace(&format!("{target} is at "), "").split_once(",").map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap();
        Vec::from([(target.clone(), Instruction::IsAt(x, y))])
    } else if instruction.contains("between") {
        let (a, b) = instruction.replace(&format!("{target} is between "), "").split_once(" and ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
        let mut instructions = Vec::new();
        instructions.push((target.clone(), Instruction::IsBetween(a.clone(), b.clone())));
        instructions.push((a.clone(), Instruction::IsMiddleOf(target.clone(), b.clone())));
        instructions.push((b.clone(), Instruction::IsMiddleOf(target.clone(), a.clone())));
        instructions
    } else {
        let (coordinates, a) = instruction.replace(&format!("{target} is "), "").split_once(" from ").map(|(coordinates, a)| (coordinates.to_string(), a.to_string())).unwrap();
        let (x, y) = coordinates.split_once(",").map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap();
        let mut instructions = Vec::new();
        instructions.push((target.clone(), Instruction::IsFrom(x, y, a.clone())));
        instructions.push((a.clone(), Instruction::IsFrom(-x, -y, target.clone())));
        instructions
    };
    return instructions;
}

fn check_between_connections(instructions: &HashMap<String, Vec<Instruction>>, resolved: &mut HashMap<String, (i64, i64)>) {
    let resolved_copy = resolved.clone();
    for (target, target_instructions) in instructions {
        for instruction in target_instructions {
            if let Instruction::IsBetween(a, b) = instruction {
                if let Some(target_coordinate) = resolved_copy.get(target) {
                    for instruction in instructions.get(a).unwrap_or(&Vec::new()) {
                        if let Instruction::IsFrom(x1, y1, a2) = instruction {
                            for instruction in instructions.get(b).unwrap_or(&Vec::new()) {
                                if let Instruction::IsFrom(x2, y2, b2) = instruction && x1 == x2 && y1 == y2 {
                                    for (target2, target2_instructions) in instructions {
                                        if resolved.contains_key(target2) {
                                            continue;
                                        }
                                        for instruction in target2_instructions {
                                            if let Instruction::IsBetween(c1, c2) = instruction {
                                                if (c1 == a2 && c2 == b2) || (c1 == b2 && c2 == a2) {
                                                    resolved.insert(target2.clone(), (target_coordinate.0 - x1, target_coordinate.1 - y1));
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn add_additional_instructions(instructions: &HashMap<String, Vec<Instruction>>) -> HashSet<(String, Instruction)> {
    let mut result = HashSet::new();
    for (target, target_instructions) in instructions {
        for instruction in target_instructions {
            if let Instruction::IsBetween(a, b) = instruction {
                for (target_2, target2_instructions) in instructions {
                    for instruction in target2_instructions {
                        if let Instruction::IsBetween(a2, b2) = instruction {
                            if target == target_2 {
                                if a == a2 && b != b2 {
                                    result.insert((b2.clone(), Instruction::IsFrom(0, 0, b.clone())));
                                    result.insert((b.clone(), Instruction::IsFrom(0, 0, b2.clone())));
                                } else if a == b2 && b != a2 {
                                    result.insert((a2.clone(), Instruction::IsFrom(0, 0, b.clone())));
                                    result.insert((b.clone(), Instruction::IsFrom(0, 0, a2.clone())));
                                } else if b == b2 && a != a2 {
                                    result.insert((a2.clone(), Instruction::IsFrom(0, 0, a.clone())));
                                    result.insert((a.clone(), Instruction::IsFrom(0, 0, a2.clone())));
                                }
                            } else {
                                if (a == a2 && b == b2) || (a == b2 && b == a2) {
                                    result.insert((target.clone(), Instruction::IsFrom(0, 0, target_2.clone())));
                                    result.insert((target_2.clone(), Instruction::IsFrom(0, 0, target.clone())));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return result;
}