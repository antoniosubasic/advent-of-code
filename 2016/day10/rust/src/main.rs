use std::{collections::HashMap, fs};

#[derive(Clone, Copy)]
enum Target {
    Bot(u8),
    Output(u8),
}

fn target(kind: &str, num: &str) -> Target {
    let num = num.parse().unwrap();
    match kind {
        "output" => Target::Output(num),
        _ => Target::Bot(num),
    }
}

fn main() {
    let mut rules: HashMap<u8, (Target, Target)> = HashMap::new();
    let mut queue: Vec<(u8, u16)> = vec![];

    for line in fs::read_to_string("../input.txt").unwrap().lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts[0] == "value" {
            queue.push((parts[5].parse().unwrap(), parts[1].parse().unwrap()));
        } else {
            rules.insert(
                parts[1].parse().unwrap(),
                (target(parts[5], parts[6]), target(parts[10], parts[11])),
            );
        }
    }

    let mut bots: HashMap<u8, Vec<u16>> = HashMap::new();
    let mut outputs: HashMap<u8, u16> = HashMap::new();
    let mut part1 = None;

    while let Some((bot, val)) = queue.pop() {
        let held = bots.entry(bot).or_default();
        held.push(val);

        if held.len() == 2 {
            let (low, high) = (held[0].min(held[1]), held[0].max(held[1]));
            if (low, high) == (17, 61) {
                part1 = Some(bot);
            }

            let (low_target, high_target) = rules[&bot];
            for (val, target) in [(low, low_target), (high, high_target)] {
                match target {
                    Target::Bot(bot) => queue.push((bot, val)),
                    Target::Output(output) => {
                        outputs.insert(output, val);
                    }
                }
            }
        }
    }

    println!("{}", part1.unwrap());
    println!("{}", outputs[&0] * outputs[&1] * outputs[&2]);
}
