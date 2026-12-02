use std::{collections::HashMap, fs, iter};

#[repr(u32)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn main() {
    let content = fs::read_to_string("./input.txt").expect("Failed to read file");
    let line = content.lines().next().unwrap_or("");
    let mut prev_char: char = 'r';
    let mut result = 0;

    for c in line.chars() {
        let next_char = c;
        result += colour_jump(prev_char, next_char);
        prev_char = next_char;
    }

    println!("part 1: {}", result);

    let mut freq: HashMap<char, u32> = HashMap::new();

    for c in line.chars() {
        *freq.entry(c).or_insert(0) += 1
    }

    let program_string = build_optimal_program(freq);
    println!("optimal string: {}", program_string);
    prev_char = 'r';
    result = 0;

    for c in program_string.chars() {
        let next_char = c;
        result += colour_jump(prev_char, next_char);
        prev_char = next_char;
    }

    println!("part 2: {}", result);
}

fn build_optimal_program(freq: HashMap<char, u32>) -> String {
    // best shape is r -> v -> b -> g -> y -> o
    let mut program: String = Default::default();
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = freq.get(&c).copied().unwrap_or(0);
        program.extend(iter::repeat_n(c, count as usize));
    }

    program
}

fn colour_jump(prev_colour: char, next_colour: char) -> u32 {
    let prev_waypoint = char_to_waypoint(prev_colour);
    let next_waypoint = char_to_waypoint(next_colour);

    let jump = next_waypoint as i32 - prev_waypoint as i32;
    let true_jump = jump.rem_euclid(6);
    match true_jump {
        0 => 6,
        _ => true_jump as u32,
    }
}

fn char_to_waypoint(curr: char) -> Waypoint {
    match curr {
        'r' => Waypoint::Red,
        'o' => Waypoint::Orange,
        'y' => Waypoint::Yellow,
        'g' => Waypoint::Green,
        'b' => Waypoint::Blue,
        'v' => Waypoint::Violet,
        _ => todo!(),
    }
}
