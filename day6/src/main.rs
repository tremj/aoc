use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{self, BufRead},
    path::Path,
};

#[derive(Debug)]
struct Node {
    neighbours: Vec<i32>,
}

#[derive(Debug)]
struct Graph {
    nodes: HashMap<i32, Node>,
}

impl Graph {
    fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    fn get_or_insert_node(&mut self, id: i32) -> &mut Node {
        self.nodes.entry(id).or_insert_with(|| Node {
            neighbours: Vec::new(),
        })
    }

    fn add_edge(&mut self, id_a: i32, id_b: i32) {
        let node_a = self.get_or_insert_node(id_a);
        node_a.neighbours.push(id_b);
        let node_b = self.get_or_insert_node(id_b);
        node_b.neighbours.push(id_a);
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

// findiing middle node:
// 1. construct graph
// 2. iterate over all nodes (BFS from each node)
// 3. track how many iterations it takes to get to the outside
// 4. find node with max "iterations" -> that's the middle
fn main() {
    let mut graph = Graph::new();
    if let Ok(lines) = read_lines("./input.txt") {
        lines.for_each(|line| {
            let input: Vec<String> = line
                .unwrap_or("".to_string())
                .split('-')
                .map(str::to_string)
                .collect();
            let id: i32 = input[0].parse().unwrap_or(0);
            input[1].split(',').for_each(|item| {
                let item = item.to_string().parse().unwrap_or(0);
                graph.add_edge(id, item);
            });
        });
    }

    let mut max_dist = 0;
    let mut max_node_id = 0;

    for (&id, node) in &graph.nodes {
        if node.neighbours.len() < 4 {
            continue;
        }
        let mut queue: VecDeque<(i32, i32)> = VecDeque::from([(id, 0)]);
        let mut set: HashSet<i32> = HashSet::from([id]);
        while let Some((curr, dist)) = queue.pop_front() {
            let node = &graph.nodes[&curr];
            if node.neighbours.len() < 4 {
                if dist > max_dist {
                    max_dist = dist;
                    max_node_id = id;
                }
                break;
            }
            for neighbour in &node.neighbours {
                if set.insert(*neighbour) {
                    queue.push_back((*neighbour, dist + 1));
                }
            }
        }
    }

    println!("part 1: {}", max_node_id);

    let distance_from = |start: i32| -> HashMap<i32, i32> {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(curr) = queue.pop_front() {
            let next_distance = distances[&curr] + 1;

            for neighbour in &graph.nodes[&curr].neighbours {
                if !distances.contains_key(neighbour) {
                    distances.insert(*neighbour, next_distance);
                    queue.push_back(*neighbour);
                }
            }
        }

        distances
    };

    let coords = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let target = 2026;
    let mut candidates = HashSet::new();
    let from_target = distance_from(target);

    for (i, (light, (ax, ay))) in coords.iter().enumerate() {
        let from_anchor = distance_from(*light);
        let distance = from_anchor[&target];
        let count = from_anchor
            .keys()
            .filter(|&id| from_anchor[id] + from_target[id] == distance)
            .count() as i32;

        if i == 0 {
            for dx in -distance..=distance {
                let dy = distance - dx.abs();
                candidates.insert((ax + dx, ay + dy));
                candidates.insert((ax + dx, ay - dy));
            }
        }

        candidates.retain(|(x, y)| {
            let dx = (x - ax).abs();
            let dy = (y - ay).abs();
            dx + dy == distance && (dx + 1) * (dy + 1) == count
        });
    }

    let (x, y) = candidates.into_iter().next().unwrap();

    println!("part 2: ({}, {})", x, y);
}
