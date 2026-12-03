use std::fs;

struct Coordinate {
    pub x: usize,
    pub y: usize,
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let input: Vec<Vec<Coordinate>> = input
        .lines()
        .enumerate()
        .filter_map(|(y, line)| {
            let filtered_line: Vec<Coordinate> = line
                .char_indices()
                .filter_map(|(x, point)| (point == '#').then_some(Coordinate { x, y }))
                .collect();
            (filtered_line.len() > 0).then_some(filtered_line)
        })
        .collect();

    let mut squares = (0, 0);

    for y1 in 0..(input.len() - 1) {
        for x1 in 0..input[y1].len() {
            for y2 in y1..input.len() {
                let x_start = if y2 == y1 { x1 + 1 } else { 0 };
                for x2 in x_start..input[y2].len() {
                    let tree1 = &input[y1][x1];
                    let tree2 = &input[y2][x2];

                    let y_diff = tree2.y - tree1.y;

                    if tree2.x > tree1.x {
                        let x_diff = tree2.x - tree1.x;
                        if tree1.x >= y_diff
                            && tree2.x >= y_diff
                            && input.iter().flatten().any(|tree| {
                                tree.y == tree2.y + x_diff && tree.x == tree2.x - y_diff
                            })
                            && input.iter().flatten().any(|tree| {
                                tree.y == tree1.y + x_diff && tree.x == tree1.x - y_diff
                            })
                        {
                            if y_diff == 0 {
                                squares.0 += 1;
                            }
                            squares.1 += 1;
                        }
                    } else {
                        let x_diff = tree1.x - tree2.x;
                        if input
                            .iter()
                            .flatten()
                            .any(|tree| tree.y == tree2.y + x_diff && tree.x == tree2.x + y_diff)
                            && input.iter().flatten().any(|tree| {
                                tree.y == tree1.y + x_diff && tree.x == tree1.x + y_diff
                            })
                        {
                            if y_diff == 0 {
                                squares.0 += 1;
                            }
                            squares.1 += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{}\n{}", squares.0, squares.1 / 2);
}
