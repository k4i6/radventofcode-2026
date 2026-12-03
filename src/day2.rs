use crate::read_input_lines;

const PATH_LOOP: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve_day_2() {
    let prog = read_input_lines("day2").first().unwrap().to_string();
    let (distance, _) = prog.chars().fold((0, 'r'), |(distance, current_field), next_field| {
        (distance + calc_distance(&current_field, &next_field), next_field)
    });

    println!("stage 1: distance: {distance}");

    let mut program: Vec<char> = prog.chars().into_iter().collect();
    let mut current = 'r';
    let mut distance = 0;
    while program.len() > 0  {
        let mut distances: Vec<(&char, usize)> = PATH_LOOP.iter().map(|field| (field, calc_distance(&current, field))).collect();
        distances.sort_by(|(_, distance1), (_, distance2)| distance2.cmp(distance1));
        let (new_field, travelled_distance) = distances.iter().find(|(new_field, _)| program.contains(*new_field)).unwrap();
        program.remove(program.iter().position(|field| field == *new_field).unwrap());
        current = **new_field;
        distance += travelled_distance;
    }

    println!("stage 2: distance: {distance}");
}

fn calc_distance(current: &char, target: &char) -> usize {
    let current_index = PATH_LOOP.iter().position(|location| location == current).unwrap();
    let next_index = PATH_LOOP.iter().position(|location| location == target).unwrap();
    if current_index < next_index {
        return next_index - current_index
    }
    return PATH_LOOP.len() - current_index + next_index;
}