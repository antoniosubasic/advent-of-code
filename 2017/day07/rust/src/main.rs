use std::{collections::HashMap, fs, ops::ControlFlow};

struct RawNode<'a> {
    name: &'a str,
    weight: i32,
    child_names: Vec<&'a str>,
}

struct ProcessedNode<'a> {
    name: &'a str,
    weight: i32,
    children: Vec<ProcessedNode<'a>>,
}

fn get_total_weight(node: &ProcessedNode) -> ControlFlow<i32, i32> {
    // len() == 0 means there's no children, i.e. no imbalance is possible
    // len() == 1 means there's exactly 1 child, i.e. no imbalance is possible
    // len() == 2 means there are exactly 2 children - an imbalance is possible, but would result in 2 possible correct values:
    // let's assume the 2 children are imbalanced and have weights of 58 and 60. given that,
    // there would be 2 possible corrections to make (add 2 to the first child or subtract
    // 2 from the second child) and 2 possible outcomes would mean there's 2 different
    // solutions to part 2, which is impossible, as there must be a singular solution to
    // each puzzle's part in advent of code. from length 3 onwards there's always going
    // to be 1 clear outlier and len() - 1 equal weights

    if node.children.len() <= 2 {
        return node.children.iter().try_fold(node.weight, |total, child| {
            ControlFlow::Continue(total + get_total_weight(child)?)
        });
    }

    let mut child_weights = Vec::with_capacity(node.children.len());
    for child in &node.children {
        child_weights.push(get_total_weight(child)?);
    }

    let mut occurences = HashMap::<i32, u8>::new();

    for &child_weight in &child_weights {
        *occurences.entry(child_weight).or_default() += 1;
    }

    match occurences.len() {
        1 => ControlFlow::Continue(node.weight + child_weights.iter().sum::<i32>()),
        2 => {
            let outlier_weight = *occurences.iter().find(|(_, count)| **count == 1).unwrap().0;
            let normal_weight = *occurences.iter().find(|(_, count)| **count != 1).unwrap().0;

            let outlier = node
                .children
                .iter()
                .zip(&child_weights)
                .find(|(_, child_weight)| **child_weight == outlier_weight)
                .unwrap()
                .0;

            ControlFlow::Break(outlier.weight + (normal_weight - outlier_weight))
        }
        _ => panic!(
            "can't have more than 1 outlier; would mean that there are multiple possible solutions"
        ),
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let mut raw_nodes: Vec<RawNode> = input
        .lines()
        .map(|line| {
            let mut parts = line.split(' ');
            RawNode {
                name: parts.next().unwrap(),
                weight: parts
                    .next()
                    .unwrap()
                    .trim_matches(['(', ')'])
                    .parse()
                    .unwrap(),
                child_names: parts
                    .skip(1)
                    .map(|child_name| child_name.trim_end_matches(','))
                    .collect(),
            }
        })
        .collect();

    let mut forest: Vec<ProcessedNode> = vec![];

    let mut raw_nodes_previous_len = raw_nodes.len();
    while raw_nodes.len() > 0 {
        let mut i = 0;
        while i < raw_nodes.len() {
            if raw_nodes[i]
                .child_names
                .iter()
                .all(|&child_name| forest.iter().any(|node| node.name == child_name))
            {
                let processed_children: Vec<ProcessedNode> = raw_nodes[i]
                    .child_names
                    .iter()
                    .map(|child_name| {
                        forest
                            .extract_if(.., |node| &node.name == child_name)
                            .next()
                            .unwrap()
                    })
                    .collect();

                forest.push(ProcessedNode {
                    name: raw_nodes[i].name,
                    weight: raw_nodes[i].weight,
                    children: processed_children,
                });
                raw_nodes.remove(i);
            } else {
                i += 1;
            }
        }

        assert!(
            raw_nodes.len() < raw_nodes_previous_len,
            "the tree nodes can't fold into a single root; this should never happen"
        );

        raw_nodes_previous_len = raw_nodes.len();
    }

    assert_eq!(
        forest.len(),
        1,
        "there shouldn't be any stale tree nodes left; this should never happen"
    );

    let root = forest.get(0).unwrap();

    println!("{}", root.name);

    match get_total_weight(root) {
        ControlFlow::Break(corrected_weight) => println!("{corrected_weight}"),
        ControlFlow::Continue(_) => panic!("the weights don't contain an imbalance"),
    }
}
