use std::{collections::HashSet, fs, iter};

const MAX_BUTTON_PRESSES: usize = 3;
const MAX_DIGITS: usize = 4;

#[derive(Debug)]
enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Map(usize, usize),
    Octal,
    RemoveRight,
}

impl Instruction {
    fn apply(&self, num: &mut usize) {
        match self {
            Self::Append(a) => {
                *num *= 10;
                *num += a;
            }
            Self::Multiply(a) => {
                *num *= a;
            }
            Self::Divide(a) => {
                *num /= a;
            }
            Self::Map(a, b) => {
                let num_length = length_of_number(*num);
                for i in 0..num_length {
                    let digit = (*num / 10usize.pow(i as u32)) % 10;
                    if digit == *a {
                        let diff = (*b as isize) - (*a as isize);
                        *num = num.strict_add_signed(diff * 10isize.pow(i as u32));
                    }
                }
            }
            Self::Octal => {
                let mut new_num = 0;
                let mut digits_added = 0;
                while *num > 0 {
                    new_num += 10usize.pow(digits_added) * (*num % 8);
                    digits_added += 1;
                    *num /= 8;
                }
                *num = new_num;
            }
            Self::RemoveRight => {
                *num /= 10;
            }
        }
    }
}

fn length_of_number(num: usize) -> usize {
    if num < 10 {
        1
    } else {
        ((num as f64).log10().floor() as usize) + 1
    }
}

fn permute_instructions(
    instructions: &Vec<Instruction>,
    nth_permutation: usize,
    num: &mut usize,
    numbers_part1: &mut HashSet<usize>,
    numbers_part2: &mut HashSet<usize>,
) -> (usize, usize) {
    for (instruction, mut num) in instructions.iter().zip(iter::repeat(num.clone())) {
        instruction.apply(&mut num);

        let valid_part1 = nth_permutation <= MAX_BUTTON_PRESSES;
        let valid_part2 = numbers_part2.get(&num).is_none() && length_of_number(num) <= MAX_DIGITS;

        if valid_part1 {
            numbers_part1.insert(num);
        }

        if valid_part2 {
            numbers_part2.insert(num);
        }

        if (valid_part1 && nth_permutation != MAX_BUTTON_PRESSES) || valid_part2 {
            permute_instructions(
                instructions,
                nth_permutation + 1,
                &mut num,
                numbers_part1,
                numbers_part2,
            );
        }
    }

    (numbers_part1.iter().sum(), numbers_part2.iter().sum())
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let input: Vec<Instruction> = input
        .split_whitespace()
        .map(|instruction| {
            let instruction = instruction.trim_matches(['[', ']']);
            if instruction.contains("->") {
                let mut parts = instruction.split("->");
                Instruction::Map(
                    parts.next().unwrap().parse().unwrap(),
                    parts.next().unwrap().parse().unwrap(),
                )
            } else if instruction.starts_with('*') {
                Instruction::Multiply(instruction[1..].parse().unwrap())
            } else if instruction.starts_with('/') {
                Instruction::Divide(instruction[1..].parse().unwrap())
            } else if instruction == "oct" {
                Instruction::Octal
            } else if instruction == "bksp" {
                Instruction::RemoveRight
            } else {
                Instruction::Append(instruction.parse().unwrap())
            }
        })
        .collect();

    let sum = permute_instructions(&input, 1, &mut 0, &mut HashSet::new(), &mut HashSet::new());
    println!("{}\n{}", sum.0, sum.1);
}
