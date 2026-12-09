
use std::{cmp::min};

use crate::read_input_lines;



pub fn solve_day_8() {
    let input = read_input_lines("day8");
    let seed = input[0].replace("Seed: ", "");
    let start: usize = input[1].replace("Password start: ", "").parse().unwrap();
    let size: usize = input[2].replace("Password length: ", "").parse().unwrap();
    let expected_string_size = start - 1 + size;
    let generated_string = generate_string(&seed, expected_string_size, 1);
    let password: String = generated_string.chars().skip(start-1).take(size).collect();

    println!("stage 1: password: {password}");

    let start = start + 100000000000000;
    let expected_string_size = start - 1 + size;
    let (offset, generated_string) = generate_string_2(&seed, expected_string_size, start);
    let password: String = generated_string.chars().skip(start-1-offset).take(size).collect();

    println!("stage 2: password: {password}");
}

fn generate_string(current: &str, size: usize, n: usize) -> String {
    if current.len() >= size {
        return current.to_string();
    }
    let suffix: String = current.chars().skip(n-1).take(n).collect::<String>().chars().rev().collect();
    let new = format!("{current}{suffix}");
    return generate_string(&new, size, n + 1);
}

fn generate_string_2(seed: &str, size: usize, password_begin: usize) -> (usize, String) {
    let mut head = seed.to_string();
    let mut tail = "".to_string();
    let mut offset_tail = seed.len();
    let mut n = 1;
    let n_max_approx = 2 * (size as f64).sqrt() as usize + 1;
    
    while tail.len() + offset_tail < size {
        if 2*n_max_approx > head.len() {
            let new_suffix: String = head.chars().skip(n-1).take(n).collect::<String>().chars().rev().collect();
            head = format!("{head}{new_suffix}");
        }
        if password_begin <= offset_tail + n {
            let new_suffix: String = head.chars().skip(n-1).take(n).collect::<String>().chars().rev().collect();
            tail = format!("{tail}{new_suffix}");
        } else {
            offset_tail +=  n;
        };
        n += 1;
    }
    return (offset_tail, tail.to_string());
}