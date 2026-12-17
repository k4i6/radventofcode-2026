use std::fs::read_to_string;

use crate::{day1::solve_day_1, day2::solve_day_2, day3::solve_day_3, day4::solve_day_4, day5::solve_day_5, day6::solve_day_6, day7::solve_day_7, day8::solve_day_8, day9::solve_day_9, day10::solve_day_10, day11::solve_day_11, day12::solve_day_12};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

fn main() {
    //solve_day_1();
    //solve_day_2();
    //solve_day_3();
    //solve_day_4();
    //solve_day_5();
    //solve_day_6();
    //solve_day_7();
    //solve_day_8();
    //solve_day_9();
    //solve_day_10();
    //solve_day_11();
    solve_day_12();
}

pub fn read_input_lines(name: &str) -> Vec<String> {
    return read_to_string(format!("assets/{name}.txt")).unwrap()
        .split("\n")
        .map(|s| s.to_string())
        .collect();
}
