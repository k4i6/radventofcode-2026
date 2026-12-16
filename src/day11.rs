use std::cmp::{max, min};

use crate::read_input_lines;



enum Instruction {
    Add(i64, Option<Condition>),
    SubtractFrom(i64, Option<Condition>),
}

enum Condition {
    Bigger(i64),
    Smaller(i64),
}

#[derive(Clone, Copy)]
struct Interval {
    start: i64,
    end: i64,
}

impl Interval {

    fn number_count(&self) -> u64 {
        (self.end - self.start + 1) as u64
    }
}

pub fn solve_day_11() {
    let instructions: Vec<Instruction> = read_input_lines("day11")
        .iter().map(|line| parse(line))
        .collect();

    let result = instructions.iter().fold(2026, |acc, instruction| execute(acc, instruction));

    println!("stage 1: {result}");

    let intervals = instructions.iter().rev()
        .fold(Vec::from([Interval{ start: 2026, end: 2026 }]), |acc, instruction| {
            let acc = acc.iter().map(|acc| execute_reverse(*acc, instruction)).flatten().collect();
            combine(&acc)
        });

    let result: u64 = intervals.iter().map(|interval| interval.number_count()).sum();
    
    println!("stage 2: {result}");
}

fn combine(intervals: &Vec<Interval>) -> Vec<Interval> {
    let mut sorted = intervals.clone();
    sorted.sort_by_key(|iv| (iv.start, iv.end));

    let mut merged = Vec::from([sorted[0].clone()]);

    for current in sorted.into_iter().skip(1) {
        let last = merged.last_mut().unwrap();
        if current.start <= last.end + 1 {
            last.end = last.end.max(current.end);
        } else {
            merged.push(current);
        }
    }

    return merged;
}

fn execute_reverse(interval: Interval, instruction: &Instruction) -> Vec<Interval> {
    let condition = match instruction {
        Instruction::Add(_, condition) => condition,
        Instruction::SubtractFrom(_, condition) => condition,
    };
    
    let new_start = match instruction {
        Instruction::Add(digit, _) => interval.start - digit,
        Instruction::SubtractFrom(digit, _) => digit - interval.end,
    };
    let new_end = match instruction {
        Instruction::Add(digit, _) => interval.end - digit,
        Instruction::SubtractFrom(digit, _) => digit - interval.start,
    };

    let mut result = Vec::new();

    if let Some(condition) = condition {
        match condition {
            Condition::Bigger(then) => {
                if interval.start <= *then {
                    result.push(Interval { start: interval.start, end: min(interval.end, *then) });
                }
                if new_end > *then {
                    result.push(Interval { start: max(new_start, then + 1), end: new_end });
                }
            },
            Condition::Smaller(then) => {
                if interval.end >= *then {
                    result.push(Interval { start: max(interval.start, *then), end: interval.end });
                }
                if new_start < *then {
                    result.push(Interval { start: new_start, end: min(new_end, then - 1) });
                }
            }
        }
    } else {
        result.push(Interval { start: new_start, end: new_end });
    }
    return result;
}

fn execute(acc: i64, instruction: &Instruction) -> i64 {
    let condition = match instruction {
        Instruction::Add(_, condition) => condition,
        Instruction::SubtractFrom(_, condition) => condition,
    };
    if let Some(condition) = condition {
        match condition {
            Condition::Bigger(then) => {
                if acc <= *then {
                    return acc;
                }
            },
            Condition::Smaller(then) => {
                if acc >= *then {
                    return acc;
                }
            }
        }
    }
    return match instruction {
        Instruction::Add(digit, _) => acc + digit,
        Instruction::SubtractFrom(digit, _) => digit - acc,
    }
}

fn parse(instruction: &str) -> Instruction {
    let instruction = instruction.replace("acc = ", "");

    return if instruction.starts_with("acc + ") {
        let instruction = instruction.replace("acc + ", "");
        let (digit, condition) = if let Some(position) = instruction.chars().position(|char| char == ' ') {
            instruction.split_at(position)
        } else {
            (&instruction as &str, "")
        };
        let condition = parse_condition(condition.trim());
        Instruction::Add(digit.parse().unwrap(), condition)
    } else {
        let (digit, condition) = instruction.split_at(instruction.chars().position(|char| char == ' ').unwrap());
        let condition = condition.replace("- acc", "");
        let condition = parse_condition(condition.trim());
        Instruction::SubtractFrom(digit.parse().unwrap(), condition)
    }
}

fn parse_condition(condition: &str) -> Option<Condition> {
    if condition.is_empty() {
        return Option::None;
    }
    if condition.starts_with("if acc < ") {
        let digit = condition.replace("if acc < ", "");
        return Some(Condition::Smaller(digit.parse().unwrap()));
    }
 
    let digit = condition.replace("if acc > ", "");
    return Some(Condition::Bigger(digit.parse().unwrap()));   
}

