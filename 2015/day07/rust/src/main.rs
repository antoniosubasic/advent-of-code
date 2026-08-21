use std::{collections::HashMap, fs};

#[derive(Clone, Copy)]
enum Value<'a> {
    Wire(&'a str),
    Literal(u16),
}

impl<'a> Value<'a> {
    fn parse(value: &'a str) -> Self {
        value.parse().map_or(Self::Wire(value), Self::Literal)
    }
}

enum Source<'a> {
    Direct(Value<'a>),
    Not(Value<'a>),
    And(Value<'a>, Value<'a>),
    Or(Value<'a>, Value<'a>),
    LShift(Value<'a>, u8),
    RShift(Value<'a>, u8),
}

fn lookup_value<'a>(
    val: Value<'a>,
    circuit: &HashMap<&'a str, Source<'a>>,
    memo: &mut HashMap<&'a str, u16>,
) -> u16 {
    match val {
        Value::Literal(literal) => literal,
        Value::Wire(wire) => {
            if let Some(val) = memo.get(wire) {
                return *val;
            }

            let val = match circuit.get(wire).unwrap() {
                Source::Direct(val) => lookup_value(*val, circuit, memo),
                Source::Not(val) => !lookup_value(*val, circuit, memo),
                Source::And(val1, val2) => {
                    lookup_value(*val1, circuit, memo) & lookup_value(*val2, circuit, memo)
                }
                Source::Or(val1, val2) => {
                    lookup_value(*val1, circuit, memo) | lookup_value(*val2, circuit, memo)
                }
                Source::LShift(val, lshift) => lookup_value(*val, circuit, memo) << lshift,
                Source::RShift(val, rshift) => lookup_value(*val, circuit, memo) >> rshift,
            };
            memo.insert(wire, val);
            val
        }
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();

    let mut circuit: HashMap<&str, Source> = input
        .lines()
        .map(|connection| {
            let (source, target) = connection.split_once(" -> ").unwrap();
            let source: Vec<&str> = source.split_whitespace().collect();
            (
                target,
                match source.len() {
                    1 => Source::Direct(Value::parse(source[0])),
                    2 => Source::Not(Value::parse(source[1])),
                    3 => {
                        let operand1_parsed = Value::parse(source[0]);
                        match source[1] {
                            "AND" => Source::And(operand1_parsed, Value::parse(source[2])),
                            "OR" => Source::Or(operand1_parsed, Value::parse(source[2])),
                            "LSHIFT" => Source::LShift(operand1_parsed, source[2].parse().unwrap()),
                            "RSHIFT" => Source::RShift(operand1_parsed, source[2].parse().unwrap()),
                            _ => panic!("unexpected operation: {}", source[1]),
                        }
                    }
                    _ => panic!("unexpected length for source"),
                },
            )
        })
        .collect();

    let wire_a = lookup_value(Value::Wire("a"), &circuit, &mut HashMap::new());
    println!("{wire_a}");

    circuit.insert("b", Source::Direct(Value::Literal(wire_a)));
    println!(
        "{}",
        lookup_value(Value::Wire("a"), &circuit, &mut HashMap::new())
    );
}
