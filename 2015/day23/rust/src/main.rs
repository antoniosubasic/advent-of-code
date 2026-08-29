use std::{collections::HashMap, fs};

fn execute_program(program: &Vec<&str>, registers: &mut HashMap<char, u32>) {
    let mut i = 0;
    while i < program.len() {
        let (op, args) = program[i].split_once(' ').unwrap();
        match op {
            "hlf" | "tpl" | "inc" => {
                registers
                    .entry(args.chars().next().unwrap())
                    .and_modify(|value| match op {
                        "hlf" => *value /= 2,
                        "tpl" => *value *= 3,
                        "inc" => *value += 1,
                        _ => unreachable!(),
                    });
                i += 1;
            }
            "jmp" => i = i.strict_add_signed(args.parse().unwrap()),
            "jie" | "jio" => {
                let (register, offset) = args.split_once(", ").unwrap();

                let register = registers.get(&register.chars().next().unwrap()).unwrap();
                let mut offset = offset.parse().unwrap();

                if op == "jie" && register % 2 == 1 || op == "jio" && *register != 1 {
                    offset = 1;
                }

                i = i.strict_add_signed(offset);
            }
            _ => break,
        }
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();
    let input: Vec<&str> = input.lines().collect();

    let mut registers: HashMap<char, u32> = HashMap::from([('a', 0), ('b', 0)]);
    execute_program(&input, &mut registers);
    println!("{}", registers.get(&'b').unwrap());

    registers.extend([('a', 1), ('b', 0)]);
    execute_program(&input, &mut registers);
    println!("{}", registers.get(&'b').unwrap());
}
