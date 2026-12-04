use std::{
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
                    }
                    tmp_i += 1;
                    tmp_j += 1;
                }
            }
        }
    }

    println!("part 1: {}", normal_squares);

    let mut shifted_squares = 0;
    let x_len = trees.len();
    let y_len = trees[0].len();

    for i in 0..=(trees.len() - 2) {
        for j in 0..=(trees[0].len() - 2) {
            if !trees[i][j] {
                continue;
            }

            // find second corner below and to the right of first tree
            for x in (i + 1)..x_len {
                for y in (j + 1)..y_len {
                    if !trees[x][y] {
                        continue;
                    }

                    let x_shift = x - i;
                    let y_shift = y - j;
                    let mut corner = (x as isize + y_shift as isize, y as isize - x_shift as isize);
                    if !valid_coord(corner, x_len as isize, y_len as isize)
                        || !trees[corner.0 as usize][corner.1 as usize]
                    {
                        continue;
                    }

                    corner = (i as isize + y_shift as isize, j as isize - x_shift as isize);
                    if !valid_coord(corner, x_len as isize, y_len as isize)
                        || !trees[corner.0 as usize][corner.1 as usize]
                    {
                        continue;
                    }

                    shifted_squares += 1;
                }
            }
        }
    }

    println!("part 2: {}", normal_squares + shifted_squares);
}

fn valid_coord((row, col): (isize, isize), x_len: isize, y_len: isize) -> bool {
    row >= 0 && row < x_len && col >= 0 && col < y_len
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
