use std::{
    cmp::max,
    collections::HashSet,
    fs::File,
    io::{self, BufRead},
    ops::ControlFlow::{Break, Continue},
    path::Path,
};

fn main() {
    let mut result = 0;
    let mut merged = String::new();
    let lines = read_lines("./input.txt");
    if let Ok(lines) = lines {
        lines.into_iter().for_each(|line| {
            let line = line.expect("Line does not exist.");
            merged.push_str(&line);
            result += shortest_barcode(line);
        });
    }

    println!("part 1: {}", result);

    result = shortest_barcode(merged);

    println!("part 2: {}", result);
}

fn shortest_barcode(line: String) -> u32 {
    let mut set = HashSet::new();
    line.chars().for_each(|c| {
        set.insert(c);
    });
    let mut baseline: u32 = set.len() as u32;
    if baseline == 1 {
        return 1;
    }
    if set.contains(&'?') {
        baseline -= 1;
    }

    let mut result: u32 = 0;
    for p in max(1, baseline as usize)..line.len() {
        let mut pattern = vec![None::<char>; p];
        let outcome = line.chars().enumerate().try_for_each(|(i, char)| {
            if char == '?' {
                return Continue(());
            }

            if pattern[i % p].is_some() && char != pattern[i % p].unwrap() {
                return Break(i);
            }

            pattern[i % p] = Some(char);

            Continue(())
        });

        if !outcome.is_break() {
            result = p as u32;
            break;
        }
    }

    if result == 0 {
        result = line.len() as u32;
    }

    result
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
