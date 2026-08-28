use std::fs;

enum Effect {
    Damage(u16),
    Heal(u16),
    Armor(u16),
    Mana(u16),
}

struct Spell {
    cost: u16,
    effects: &'static [Effect],
    lasting_turns: u16,
}

const SPELLS: [Spell; 5] = [
    Spell {
        cost: 53,
        effects: &[Effect::Damage(4)],
        lasting_turns: 0,
    },
    Spell {
        cost: 73,
        effects: &[Effect::Damage(2), Effect::Heal(2)],
        lasting_turns: 0,
    },
    Spell {
        cost: 113,
        effects: &[Effect::Armor(7)],
        lasting_turns: 6,
    },
    Spell {
        cost: 173,
        effects: &[Effect::Damage(3)],
        lasting_turns: 6,
    },
    Spell {
        cost: 229,
        effects: &[Effect::Mana(101)],
        lasting_turns: 5,
    },
];

#[derive(Clone, Copy)]
struct Player {
    hit_points: u16,
    mana: u16,
}

#[derive(Clone, Copy)]
struct Boss {
    hit_points: u16,
    damage: u16,
}

#[derive(Clone, Copy)]
struct GameEngine {
    player: Player,
    boss: Boss,
    mana_used: u16,
    timers: [u16; SPELLS.len()],
    player_turn: bool,
    part2: bool,
}

impl GameEngine {
    fn new(player: Player, boss: Boss, part2: bool) -> Self {
        Self {
            player,
            boss,
            mana_used: 0,
            timers: [0; SPELLS.len()],
            player_turn: true,
            part2,
        }
    }

    fn armor(&self) -> u16 {
        self.active_effects()
            .map(|effect| {
                if let Effect::Armor(armor) = effect {
                    *armor
                } else {
                    0
                }
            })
            .sum()
    }

    fn active_effects(&self) -> impl Iterator<Item = &'static Effect> {
        self.timers
            .iter()
            .zip(&SPELLS)
            .filter(|&(&timer, _)| timer > 0)
            .flat_map(|(_, spell)| spell.effects)
    }

    fn cast_spell(&mut self, index: usize) {
        let spell = &SPELLS[index];
        self.mana_used += spell.cost;
        self.player.mana -= spell.cost;
        if spell.lasting_turns == 0 {
            self.apply_effects(spell.effects);
        } else {
            self.timers[index] = spell.lasting_turns;
        }
    }

    fn apply_effects(&mut self, effects: &'static [Effect]) {
        for effect in effects {
            match effect {
                Effect::Damage(damage) => {
                    self.boss.hit_points = self.boss.hit_points.saturating_sub(*damage);
                }
                Effect::Heal(heal) => self.player.hit_points += heal,
                Effect::Mana(mana) => self.player.mana += mana,
                Effect::Armor(_) => {}
            }
        }
    }

    fn won(&self) -> Option<bool> {
        (self.player.hit_points == 0 || self.boss.hit_points == 0)
            .then_some(self.boss.hit_points == 0)
    }

    fn tick(&mut self, next_game_engines: &mut Vec<Self>) -> Option<bool> {
        if self.part2 && self.player_turn {
            self.player.hit_points = self.player.hit_points.saturating_sub(1);
            if self.won().is_some() {
                return self.won();
            }
        }

        for (index, spell) in SPELLS.iter().enumerate() {
            if self.timers[index] > 0 {
                self.timers[index] -= 1;
                self.apply_effects(spell.effects);
            }
        }

        if self.won().is_some() {
            return self.won();
        }

        if self.player_turn {
            next_game_engines.extend(
                SPELLS
                    .iter()
                    .enumerate()
                    .filter(|&(index, spell)| {
                        self.timers[index] == 0 && self.player.mana >= spell.cost
                    })
                    .map(|(index, _)| {
                        let mut game_engine = *self;
                        game_engine.cast_spell(index);
                        game_engine.player_turn = false;
                        game_engine
                    }),
            )
        } else {
            let damage = self.boss.damage.saturating_sub(self.armor()).max(1);
            self.player.hit_points = self.player.hit_points.saturating_sub(damage);
            self.player_turn = true;
            next_game_engines.push(*self);
        }

        self.won()
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let [hit_points, damage] = input
        .lines()
        .map(|line| line.split_whitespace().last().unwrap().parse().unwrap())
        .collect::<Vec<u16>>()
        .try_into()
        .unwrap();

    for part2 in [false, true] {
        let mut game_engines = vec![GameEngine::new(
            Player {
                hit_points: 50,
                mana: 500,
            },
            Boss { hit_points, damage },
            part2,
        )];

        let mut least_mana_used = u16::MAX;

        while !game_engines.is_empty() {
            let mut next_game_engines = Vec::new();

            for game_engine in &mut game_engines {
                if game_engine.mana_used < least_mana_used
                    && game_engine.tick(&mut next_game_engines) == Some(true)
                {
                    least_mana_used = least_mana_used.min(game_engine.mana_used);
                }
            }

            game_engines = next_game_engines;
        }

        println!("{least_mana_used}");
    }
}
