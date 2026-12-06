use std::{collections::HashSet, fs};

fn main() {
    let buttons: Vec<String> = fs::read_to_string("./input.txt")
        .expect("Failed to read file")
        .split(' ')
        .map(str::to_string)
        .collect();

    let mut result: u64 = 0;
    let mut set: HashSet<u64> = HashSet::new();

    let mut time: u64 = 0;
    for i in 0..buttons.len() {
        time = process_button(time, &buttons[i]);
        for j in 0..buttons.len() {
            let time_before = time;
            time = process_button(time, &buttons[j]);
            for k in 0..buttons.len() {
                let time_before = time;
                time = process_button(time, &buttons[k]);
                if !set.contains(&time) {
                    result += time;
                    set.insert(time);
                }
                time = time_before;
            }
            time = time_before;
        }
        time = 0;
    }

    println!("part 1: {}", result);

    let mut result = 0;
    let mut set: HashSet<u64> = HashSet::new();
    let mut pending: Vec<u64> = vec![0];

    while let Some(start) = pending.pop() {
        for action in &buttons {
            let time = process_button(start, action);
            if start == time || time >= 10000 {
                continue;
            }
            if set.insert(time) {
                pending.push(time);
                result += time;
            }
        }
    }

    println!("part 2: {}", result);
}

fn process_button(mut time: u64, action: &str) -> u64 {
    if action.starts_with("[*") {
        let multiplier: u64 = action
            .strip_prefix("[*")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        time * multiplier
    } else if action.starts_with("[/") {
        let divisor: u64 = action
            .strip_prefix("[/")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        time / divisor
    } else if action == "[bksp]" {
        time / 10
    } else if action == "[oct]" {
        let mut res: u64 = 0;
        let mut mult: u64 = 1;
        while time != 0 {
            let rem = time % 8;
            time /= 8;
            res += rem * mult;
            mult *= 10;
        }

        res
    } else if action.contains("->") {
        let replace_sequence: Vec<String> = action
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap_or("0")
            .split("->")
            .map(str::to_string)
            .collect();

        let find: u64 = replace_sequence[0].parse().unwrap_or(0);
        let replace: u64 = replace_sequence[1].parse().unwrap_or(0);
        if find == time {
            return replace;
        }
        let mut res = 0;
        let mut mult = 1;
        while time != 0 {
            let rem = time % 10;
            if rem == find {
                res += replace * mult;
            } else {
                res += rem * mult;
            }
            time /= 10;
            mult *= 10;
        }

        res
    } else {
        let num: u64 = action
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        if time == 0 { num } else { time * 10 + num }
    }
}
