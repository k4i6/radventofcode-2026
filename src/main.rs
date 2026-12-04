use std::fs::read_to_string;

use crate::{day1::solve_day_1, day2::solve_day_2, day3::solve_day_3, day4::solve_day_4};

mod day1;
mod day2;
mod day3;
mod day4;

fn main() {
    //solve_day_1();
    //solve_day_2();
    //solve_day_3();
    solve_day_4();
}

pub fn read_input_lines(name: &str) -> Vec<String> {
    return read_to_string(format!("assets/{name}.txt")).unwrap()
        .split("\n")
        .map(|s| s.to_string())
        .collect();
}
