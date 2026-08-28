use std::fs;

fn main() {
    let input: u32 = fs::read_to_string("../input.txt").unwrap().parse().unwrap();

    let mut houses = (
        vec![0u32; (input / 10 + 1) as usize],
        vec![0u32; (input / 11 + 1) as usize],
    );

    for elf in 1..houses.0.len().max(houses.1.len()) {
        for house in houses.0.iter_mut().skip(elf - 1).step_by(elf) {
            *house += elf as u32 * 10;
        }

        for house in houses.1.iter_mut().skip(elf - 1).step_by(elf).take(50) {
            *house += elf as u32 * 11;
        }
    }

    println!(
        "{}\n{}",
        houses.0.iter().position(|&house| house >= input).unwrap() + 1,
        houses.1.iter().position(|&house| house >= input).unwrap() + 1
    );
}
