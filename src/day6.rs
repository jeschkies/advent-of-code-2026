use std::collections::{HashMap, VecDeque};
use std::{fs, io};

/// Light ID -> IDs of the lights it is wired to (stored in both directions).
type Graph = HashMap<u32, Vec<u32>>;

/// Parse lines like `6-9,8` into an undirected graph.
fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (light, neighbours) = line.trim().split_once('-').unwrap();
        let light: u32 = light.parse().unwrap();
        for n in neighbours.split(',') {
            let n: u32 = n.parse().unwrap();
            graph.entry(light).or_default().push(n);
            graph.entry(n).or_default().push(light);
        }
    }
    graph
}

/// Steps from `start` to every light reachable from it (breadth-first search).
fn distances_from(graph: &Graph, start: u32) -> HashMap<u32, u32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &next in &graph[&light] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

/// ID of the light in the middle of the grid.
fn find_middle(graph: &Graph) -> u32 {
    let mut min_distance = None;
    let mut middle_light = 0;
    for light in graph.keys() {
        let distance: u32 = distances_from(graph, *light).values().sum();
        match min_distance {
            Some(other) if other > distance => {
                min_distance = Some(distance);
                middle_light = *light;
            }
            None => {
                min_distance = Some(distance);
                middle_light = *light;
            }
            _ => (),
        }
    }
    middle_light
}

pub fn run() -> io::Result<()> {
    let input = fs::read_to_string("day6.txt")?;
    let graph = parse(&input);

    println!("Results: {}", find_middle(&graph));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let graph = parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n");
        assert_eq!(find_middle(&graph), 6);
    }
}
