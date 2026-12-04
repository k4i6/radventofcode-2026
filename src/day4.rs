use crate::read_input_lines;

const UNKNOWN: char = '?';

pub fn solve_day_4() {
    let input = read_input_lines("day4");
    let instruction_count = input.iter().fold(0, |acc, code| acc + get_instruction_count(code));

    println!("stage 1: instruction count: {instruction_count}");

    let long_code_instruction_count = get_instruction_count(&input.iter().fold(String::new(), |mut acc, line| {
        acc += line;
        acc
    }));

    println!("stage 2: long code instruction count: {long_code_instruction_count}");
}

fn get_instruction_count(bar_code: &str) -> usize {
    let chars: Vec<char> = bar_code.chars().into_iter().collect();
    let mut instruction = Vec::<char>::new();
    for i in 0..bar_code.len() {
        instruction = [UNKNOWN].repeat(i);
        for (index, char) in chars.iter().enumerate() {
            if *char == UNKNOWN {
                continue;
            }
            if instruction.is_empty() {
                instruction.push(*char);
                continue;
            }
            let expected_index = index % instruction.len();
            if expected_index < instruction.len() && instruction[expected_index] == *char {
                continue;
            }
            if expected_index < instruction.len() && instruction[expected_index] == UNKNOWN {
                instruction[expected_index] = *char;
                continue;
            }
            let new_index = index % (instruction.len() + 1);
            instruction.insert(new_index, *char);
        }
        let mut ok = true;
        for (index, char) in chars.iter().enumerate() {
            if *char == UNKNOWN {
                continue;
            }
            let expected_index = index % instruction.len();
            if expected_index < instruction.len() && instruction[expected_index] == *char {
                continue;
            }
            ok = false;
            break;
        }
        if ok {
            break;
        }
    }
    return if instruction.is_empty() {
        1 
    } else {
        instruction.len()
    }
}