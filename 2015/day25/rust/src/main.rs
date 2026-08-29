use std::fs;

const FIRST_CODE: u64 = 20151125;
const MULTIPLICATOR: u64 = 252533;
const MODULO: u64 = 33554393;

fn mod_pow(mut base: u64, mut exponent: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % MODULO;
        }
        base = base * base % MODULO;
        exponent /= 2;
    }
    result
}

fn main() {
    let [row, column] = fs::read_to_string("../input.txt")
        .unwrap()
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let diagonal = row + column - 2;
    let n = diagonal * (diagonal + 1) / 2 + column;

    println!("{}", FIRST_CODE * mod_pow(MULTIPLICATOR, n - 1) % MODULO);
}
