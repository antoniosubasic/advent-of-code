use std::fs;

#[derive(Debug)]
struct Ingredient {
    capacity: i32,
    durability: i32,
    flavor: i32,
    texture: i32,
    calories: i32,
}

const TEASPOONS: i32 = 100;

fn main() {
    let input: [Ingredient; 4] = fs::read_to_string("../input.txt")
        .unwrap()
        .lines()
        .map(|line| {
            let [capacity, durability, flavor, texture, calories] = line
                .split_whitespace()
                .filter_map(|val| val.trim_end_matches(',').parse().ok())
                .collect::<Vec<i32>>()
                .try_into()
                .unwrap();

            Ingredient {
                capacity,
                durability,
                flavor,
                texture,
                calories,
            }
        })
        .collect::<Vec<Ingredient>>()
        .try_into()
        .unwrap();

    let mut best_score = (0, 0);

    for a in 0..=TEASPOONS {
        for b in 0..=(TEASPOONS - a) {
            for c in 0..=(TEASPOONS - a - b) {
                let amounts = [a, b, c, TEASPOONS - a - b - c];
                let total = |property: fn(&Ingredient) -> i32| {
                    input
                        .iter()
                        .zip(amounts)
                        .map(|(ingredient, amount)| amount * property(ingredient))
                        .sum::<i32>()
                        .max(0)
                };

                let score = total(|i| i.capacity)
                    * total(|i| i.durability)
                    * total(|i| i.flavor)
                    * total(|i| i.texture);

                best_score.0 = best_score.0.max(score);
                if total(|i| i.calories) == 500 {
                    best_score.1 = best_score.1.max(score);
                }
            }
        }
    }

    println!("{}\n{}", best_score.0, best_score.1);
}
