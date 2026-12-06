use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type Graph = HashMap<i32, HashSet<i32>>;

fn distances_from(graph: &Graph, sources: impl IntoIterator<Item = i32>) -> HashMap<i32, u32> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    for source in sources {
        distances.insert(source, 0);
        queue.push_back(source);
    }

    while let Some(node) = queue.pop_front() {
        for &neighbor in &graph[&node] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distances[&node] + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let input: Graph = input
        .lines()
        .flat_map(|line| {
            let (node, neighbours) = line.split_once('-').unwrap();
            let node = node.parse().unwrap();
            neighbours
                .split(',')
                .map(|node| node.parse().unwrap())
                .flat_map(move |neighbour| [(node, neighbour), (neighbour, node)])
        })
        .into_grouping_map()
        .collect();

    let corners = input
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&node, _)| node);

    let distances = distances_from(&input, corners);
    let (farthest_node, _) = distances
        .iter()
        .max_by_key(|(_, distance)| **distance)
        .unwrap();

    println!("{farthest_node}");
}
