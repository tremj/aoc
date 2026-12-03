use std::{
    cmp::min,
    fs::File,
    io::{self, BufRead},
    path::Path,
};

fn main() {
    let trees: Vec<Vec<bool>> = read_lines("./input.txt")
        .expect("File failed to open.")
        .map(|line| {
            line.unwrap_or(String::from(""))
                .chars()
                .map(|c| c == '#')
                .collect()
        })
        .collect();

    let mut normal_squares = 0;

    for i in 0..=(trees.len() - 2) {
        for j in 0..=(trees[0].len() - 2) {
            if trees[i][j] {
                let mut tmp_i = i + 1;
                let mut tmp_j = j + 1;
                while tmp_i < trees.len() && tmp_j < trees[0].len() {
                    if trees[tmp_i][tmp_j] && trees[i][tmp_j] && trees[tmp_i][j] {
                        normal_squares += 1;
                        println!("Square found!");
                        println!("({}, {})   ({}, {})", i, j, i, tmp_j);
                        println!("({}, {})   ({}, {})", tmp_i, j, tmp_i, tmp_j);
                    }
                    tmp_i += 1;
                    tmp_j += 1;
                }
            }
        }
    }

    println!("part 1: {}", normal_squares);

    let mut shifted_squares = 0;

    println!("part 2: {}", normal_squares + shifted_squares);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
