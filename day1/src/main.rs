use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut freq: HashMap<usize, usize> = HashMap::new();
    let mut file_size = 0;
    if let Ok(lines) = read_lines("./input.txt") {
        for line in lines.map_while(Result::ok) {
            file_size += 1;
            let num = line.parse().unwrap_or(0);
            match freq.get(&num) {
                Some(count) => {
                    freq.insert(num, count + 1);
                }
                None => {
                    freq.insert(num, 1);
                }
            }
        }
    }

    let mut buckets = vec![Vec::new(); file_size];
    for (num, count) in freq.iter() {
        buckets[*count].push(*num);
    }

    let mut result = 1;
    let mut used = 0;
    'outer: for num_vec in buckets.iter().rev() {
        if num_vec.is_empty() {
            continue;
        }

        for num in num_vec {
            result *= *num;
            used += 1;

            if used == 3 {
                break 'outer;
            }
        }
    }

    println!("part 1: {}", result);

    result = 1;
    used = 0;
    'outer: for num_vec in buckets.iter() {
        if num_vec.is_empty() {
            continue;
        }

        for num in num_vec {
            result *= *num;
            used += 1;

            if used == 3 {
                break 'outer;
            }
        }
    }

    println!("part 2: {}", result);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
