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

#[derive(Clone, Copy)]
enum Source<'a> {
    Direct(Value<'a>),
    Not(Value<'a>),
    And(Value<'a>, Value<'a>),
    Or(Value<'a>, Value<'a>),
    LShift(Value<'a>, u8),
    RShift(Value<'a>, u8),
}

struct Circuit<'a> {
    wires: HashMap<&'a str, Source<'a>>,
    memo: HashMap<&'a str, u16>,
}

impl<'a> Circuit<'a> {
    fn resolve(&mut self, v: Value<'a>) -> u16 {
        match v {
            Value::Literal(literal) => literal,
            Value::Wire(wire) => {
                if let Some(&val) = self.memo.get(wire) {
                    return val;
                }

                let source = *self.wires.get(wire).unwrap();
                let val = match source {
                    Source::Direct(val) => self.resolve(val),
                    Source::Not(val) => !self.resolve(val),
                    Source::And(val1, val2) => self.resolve(val1) & self.resolve(val2),
                    Source::Or(val1, val2) => self.resolve(val1) | self.resolve(val2),
                    Source::LShift(val, lshift) => self.resolve(val) << lshift,
                    Source::RShift(val, rshift) => self.resolve(val) >> rshift,
                };
                self.memo.insert(wire, val);
                val
            }
        }
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();

    let wires: HashMap<&str, Source> = input
        .lines()
        .map(|connection| {
            let (source, target) = connection.split_once(" -> ").unwrap();
            let source: Vec<&str> = source.split_whitespace().collect();
            (
                target,
                match source[..] {
                    [val] => Source::Direct(Value::parse(val)),
                    ["NOT", val] => Source::Not(Value::parse(val)),
                    [val1, "AND", val2] => Source::And(Value::parse(val1), Value::parse(val2)),
                    [val1, "OR", val2] => Source::Or(Value::parse(val1), Value::parse(val2)),
                    [val1, "LSHIFT", val2] => Source::LShift(Value::parse(val1), val2.parse().unwrap()),
                    [val1, "RSHIFT", val2] => Source::RShift(Value::parse(val1), val2.parse().unwrap()),
                    _ => panic!("bad instruction: {connection}"),
                },
            )
        })
        .collect();

    let mut circuit = Circuit {
        wires,
        memo: HashMap::new(),
    };

    let wire_a = circuit.resolve(Value::Wire("a"));
    println!("{wire_a}");

    circuit.memo.clear();
    circuit.wires.insert("b", Source::Direct(Value::Literal(wire_a)));
    println!("{}", circuit.resolve(Value::Wire("a")));
}
