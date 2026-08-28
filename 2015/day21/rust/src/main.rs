use std::{fs, ops::Add};

#[derive(Clone, Copy)]
struct Stats {
    hit_points: u16,
    damage: u16,
    armor: u16,
}

#[derive(Clone, Copy)]
struct Item {
    cost: u16,
    damage: u16,
    armor: u16,
}

impl Add<Item> for Stats {
    type Output = Stats;

    fn add(self, item: Item) -> Stats {
        Stats {
            hit_points: self.hit_points,
            damage: self.damage + item.damage,
            armor: self.armor + item.armor,
        }
    }
}

impl Add for Item {
    type Output = Item;

    fn add(self, other: Item) -> Item {
        Item {
            cost: self.cost + other.cost,
            damage: self.damage + other.damage,
            armor: self.armor + other.armor,
        }
    }
}

impl Item {
    const DEFAULT: Item = Item {
        cost: 0,
        damage: 0,
        armor: 0,
    };
}

macro_rules! items {
    ($(($($field:ident: $value:expr),* $(,)?)),* $(,)?) => {
        [$(Item { $($field: $value,)* ..Item::DEFAULT }),*]
    };
}

const WEAPONS: [Item; 5] = items![
    (cost: 8, damage: 4),
    (cost: 10, damage: 5),
    (cost: 25, damage: 6),
    (cost: 40, damage: 7),
    (cost: 74, damage: 8),
];

// armor and rings are optional, so they carry "empty" slots
const ARMOR: [Item; 6] = items![
    (),
    (cost: 13, armor: 1),
    (cost: 31, armor: 2),
    (cost: 53, armor: 3),
    (cost: 75, armor: 4),
    (cost: 102, armor: 5),
];
const RINGS: [Item; 8] = items![
    // two empty slots to allow for 0-2 rings
    (),
    (),
    (cost: 25, damage: 1),
    (cost: 50, damage: 2),
    (cost: 100, damage: 3),
    (cost: 20, armor: 1),
    (cost: 40, armor: 2),
    (cost: 80, armor: 3),
];

fn player_wins(player: Stats, boss: Stats) -> bool {
    let turns_to_kill = |attacker: Stats, defender: Stats| {
        defender
            .hit_points
            .div_ceil(attacker.damage.saturating_sub(defender.armor).max(1))
    };

    turns_to_kill(player, boss) <= turns_to_kill(boss, player)
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let [hit_points, damage, armor] = input
        .lines()
        .map(|line| line.split_whitespace().last().unwrap().parse().unwrap())
        .collect::<Vec<u16>>()
        .try_into()
        .unwrap();

    let boss = Stats {
        hit_points,
        damage,
        armor,
    };

    let player = Stats {
        hit_points: 100,
        damage: 0,
        armor: 0,
    };

    let mut gold_spent = (u16::MAX, u16::MIN);

    for weapon in WEAPONS {
        for armor in ARMOR {
            for (index, &ring1) in RINGS.iter().enumerate() {
                for &ring2 in RINGS.iter().skip(index + 1) {
                    let loadout = weapon + armor + ring1 + ring2;

                    if player_wins(player + loadout, boss) {
                        gold_spent.0 = gold_spent.0.min(loadout.cost);
                    } else {
                        gold_spent.1 = gold_spent.1.max(loadout.cost);
                    }
                }
            }
        }
    }

    println!("{}\n{}", gold_spent.0, gold_spent.1);
}
