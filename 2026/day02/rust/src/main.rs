use std::fs;

const WAYPOINTS: &str = "roygbv";

fn distance(from: usize, to: usize) -> usize {
    if to <= from {
        WAYPOINTS.len() - (from - to)
    } else {
        to - from
    }
}

fn main() {
    let mut input: Vec<usize> = fs::read_to_string("../input.txt")
        .unwrap()
        .chars()
        .map(|c| WAYPOINTS.find(c).unwrap())
        .collect();

    println!(
        "{}",
        std::iter::once(&0)
            .chain(&input)
            .zip(&input)
            .map(|(&from, &to)| distance(from, to))
            .sum::<usize>()
    );

    let mut total_distance = 0;
    let mut position = 0;

    while let Some((i, &next)) = input
        .iter()
        .enumerate()
        .max_by_key(|&(_, &to)| distance(position, to))
    {
        total_distance += distance(position, next);
        position = next;
        input.swap_remove(i);
    }

    println!("{total_distance}");
}
