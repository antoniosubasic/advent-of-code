use std::fs;

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let mut input: Vec<(u32, u16)> = input
        .lines()
        .map(|line| (line.parse().unwrap(), 1))
        .collect();

    input.sort_unstable_by_key(|(id, _)| *id);

    let mut i = 0;
    while i < input.len() - 1 {
        if input[i].0 == input[i + 1].0 {
            input[i].1 += 1;
            input.remove(i + 1);
        } else {
            i += 1;
        }
    }

    input.sort_unstable_by_key(|(_, count)| *count);

    let least: u32 = input.iter().take(3).map(|(id, _)| *id).product();
    let most: u32 = input.iter().rev().take(3).map(|(id, _)| *id).product();

    println!("{}\n{}", most, least);
}
