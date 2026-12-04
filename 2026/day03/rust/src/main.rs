use std::fs;

struct Coordinate {
    x: i32,
    y: i32,
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let input: Vec<Coordinate> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.char_indices().filter_map(move |(x, point)| {
                (point == '#').then_some(Coordinate {
                    x: x as i32,
                    y: y as i32,
                })
            })
        })
        .collect();

    let mut squares = (0, 0);

    for (i, tree1) in input.iter().enumerate() {
        for tree2 in input.iter().skip(i + 1) {
            let (dx, dy) = (tree2.x - tree1.x, tree2.y - tree1.y);
            if dx > 0
                && input
                    .iter()
                    .any(|tree| tree.x == tree1.x - dy && tree.y == tree1.y + dx)
                && input
                    .iter()
                    .any(|tree| tree.x == tree2.x - dy && tree.y == tree2.y + dx)
            {
                if dy == 0 {
                    squares.0 += 1;
                }
                squares.1 += 1;
            }
        }
    }

    println!("{}\n{}", squares.0, squares.1);
}
