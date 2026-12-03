use std::collections::HashMap;

use crate::read_input_lines;



pub fn solve_day_1() {
    let input = read_input_lines("day1");
    let number_input: Vec<u64> = input.iter()
        .map(|line| line.parse::<u64>().unwrap())
        .collect();
    let mut counts: Vec<(&u64, u64)> = number_input.iter()
        .fold(HashMap::new(), |mut acc, e| {
            acc.insert(e, acc.get(e).unwrap_or(&0) + 1);
            acc
        })
        .iter()
        .map(|(key, val)| (*key, *val))
        .collect();
    counts.sort_by(|(_, val1), (_, val2)| val2.cmp(val1));
    let result = counts.iter().take(3).fold(1, |acc, (key, _)| acc * *key);
    println!("stage 1 result: {result}");

    let result = counts.iter().rev().take(3).fold(1, |acc, (key, _)| acc * *key);
    println!("stage 2 result: {result}");
}