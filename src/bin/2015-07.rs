use std::collections::{HashMap, VecDeque};

type Instruction<'a> = (Vec<&'a str>, &'a str);

fn main() {
    aoc::run(2015, 7, part_one, part_two);
}

fn part_one(input: &str) -> Option<u16> {
    let mut signals: HashMap<&str, u16> = HashMap::new();
    let mut queue = VecDeque::from(parse_instructions(input));

    while let Some((tokens, target)) = queue.pop_front() {
        let signal = match tokens[..] {
            [operand] => resolve(operand, &signals),
            ["NOT", operand] => resolve(operand, &signals).map(|signal| !signal),

            [left, "AND", right] => resolve(left, &signals)
                .zip(resolve(right, &signals))
                .map(|(left, right)| left & right),

            [left, "OR", right] => resolve(left, &signals)
                .zip(resolve(right, &signals))
                .map(|(left, right)| left | right),

            [left, "LSHIFT", amount] => {
                let amount: u32 = amount.parse().expect("amount should be a number");
                resolve(left, &signals).map(|left| left << amount)
            }
            [left, "RSHIFT", amount] => {
                let amount: u32 = amount.parse().expect("amount should be a number");
                resolve(left, &signals).map(|left| left >> amount)
            }

            _ => panic!("unknown expression: {tokens:?}"),
        };

        if let Some(signal) = signal {
            signals.insert(target, signal);
        } else {
            queue.push_back((tokens, target));
        }
    }

    signals.get("a").copied()
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn resolve(operand: &str, signals: &HashMap<&str, u16>) -> Option<u16> {
    operand
        .parse()
        .ok()
        .or_else(|| signals.get(operand).copied())
}

fn parse_instructions(input: &str) -> Vec<Instruction<'_>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Instruction<'_> {
    let Some((expression, target)) = line.split_once(" -> ") else {
        panic!("invalid instruction: {line:?}");
    };
    (expression.split_whitespace().collect(), target)
}
