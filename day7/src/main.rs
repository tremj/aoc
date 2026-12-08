use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::{self, BufRead},
    path::Path,
};

#[derive(Debug)]
enum Entry {
    At(i32, i32),
    Offset { delta: (i32, i32), from: String },
    Between(String, String),
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn build_entry_from_line(line: &str) -> (String, Entry) {
    if let Some((id, coordinate)) = line.split_once(" is at ") {
        let (x, y) = coordinate.split_once(",").expect("Should be a comma");
        let x = x.parse().expect("Expected a number.");
        let y = y.parse().expect("Expected a number.");

        (id.to_string(), Entry::At(x, y))
    } else if let Some((change, base)) = line.split_once(" from ") {
        let base = base.parse().expect("Expected one letter.");
        let (id, delta) = change.split_once(" is ").expect("Missing ' is '");
        let (dx, dy) = delta.split_once(",").expect("Should be a comma.");
        let dx = dx.parse().expect("Expected a number.");
        let dy = dy.parse().expect("Expected a number");

        (
            id.to_string(),
            Entry::Offset {
                delta: (dx, dy),
                from: base,
            },
        )
    } else {
        let (id, edge) = line.split_once(" is between ").expect("Wrong format.");
        let (start, end) = edge.split_once(" and ").expect("Wrong format.");
        let start = start.parse().expect("Expected one letter.");
        let end = end.parse().expect("Expected one letter.");

        (id.to_string(), Entry::Between(start, end))
    }
}

fn main() {
    let mut instructions: HashMap<String, Vec<Entry>> = HashMap::new();
    if let Ok(lines) = read_lines("./input.txt") {
        lines.for_each(|line| {
            let line = line.unwrap_or("".to_string());
            let (id, entry) = build_entry_from_line(&line);
            instructions.entry(id).or_default().push(entry);
        });
    }

    if let Some((x, y)) = solve_location(&instructions, "SHOVEL") {
        println!("part 1: ({}, {})", x, y);
    }

    if let Some((x, y)) = solve_location(&instructions, "X") {
        println!("part 2: ({}, {})", x, y)
    }
}

fn solve_location(
    instructions: &HashMap<String, Vec<Entry>>,
    target: &str,
) -> Option<(i128, i128)> {
    type Equation<'a> = (BTreeMap<&'a str, i128>, (i128, i128));
    let mut pivots: HashMap<&str, Equation<'_>> = HashMap::new();

    for (name, entries) in instructions {
        'rules: for entry in entries {
            let name = name.as_str();
            let (terms, (x, y)) = match entry {
                Entry::At(x, y) => (vec![(name, 1)], (*x, *y)),
                Entry::Offset { delta, from } => (vec![(name, 1), (from.as_str(), -1)], *delta),
                Entry::Between(a, b) => {
                    (vec![(name, 2), (a.as_str(), -1), (b.as_str(), -1)], (0, 0))
                }
            };

            let (mut x, mut y) = (i128::from(x), i128::from(y));
            let mut row = BTreeMap::new();

            for (id, coeff) in terms {
                *row.entry(id).or_insert(0_i128) += coeff;
            }

            row.retain(|_, coeff| *coeff != 0);

            while let Some(variable) = row.keys().copied().find(|&id| id != target) {
                let Some((pivot, (px, py))) = pivots.get(variable) else {
                    pivots.insert(variable, (row, (x, y)));
                    continue 'rules;
                };

                let a = pivot[variable];
                let b = row[variable];

                for coeff in row.values_mut() {
                    *coeff *= a;
                }
                for (&id, &coeff) in pivot {
                    *row.entry(id).or_insert(0) -= b * coeff;
                }

                x = a * x - b * px;
                y = a * y - b * py;
                row.retain(|_, coeff| *coeff != 0);

                let divisor = row.values().copied().fold(gcd(x, y), gcd);
                if divisor > 1 {
                    for coeff in row.values_mut() {
                        *coeff /= divisor;
                    }
                    x /= divisor;
                    y /= divisor;
                }
            }

            if let Some(&coeff) = row.get(target) {
                assert!(x % coeff == 0 && y % coeff == 0);
                return Some((x / coeff, y / coeff));
            }
        }
    }

    None
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }

    a.abs()
}
