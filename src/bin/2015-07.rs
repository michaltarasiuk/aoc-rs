use std::collections::{HashMap, VecDeque};

type Instruction<'a> = (Vec<&'a str>, &'a str);

fn main() {
    aoc::run(2015, 7, part_one, part_two);
}

fn part_one(input: &str) -> Option<u16> {
    let mut signals = HashMap::new();
    let instructions = parse_instructions(input);
    run_instructions(&instructions, &mut signals);
    let a = *signals.get("a").expect("wire a should have a signal");
    Some(a)
}

fn part_two(input: &str) -> Option<u16> {
    let mut signals = HashMap::new();
    let instructions = parse_instructions(input);
    run_instructions(&instructions, &mut signals);
    let a = *signals.get("a").expect("wire a should have a signal");
    let mut signals = HashMap::from([("b", a)]);
    run_instructions(&instructions, &mut signals);
    let a = *signals.get("a").expect("wire a should have a signal");
    Some(a)
}

fn run_instructions<'a>(instructions: &[Instruction<'a>], signals: &mut HashMap<&'a str, u16>) {
    let mut queue: VecDeque<_> = instructions.iter().collect();
    let mut skipped: usize = 0;

    while let Some(instruction) = queue.pop_front() {
        let (tokens, target) = instruction;
        let signal = match tokens[..] {
            [operand] => resolve(operand, signals),
            ["NOT", operand] => resolve(operand, signals).map(|signal| !signal),

            [left, "AND", right] => resolve(left, signals)
                .zip(resolve(right, signals))
                .map(|(left, right)| left & right),

            [left, "OR", right] => resolve(left, signals)
                .zip(resolve(right, signals))
                .map(|(left, right)| left | right),

            [left, "LSHIFT", amount] => {
                let amount: u32 = amount.parse().expect("amount should be a number");
                resolve(left, signals).map(|left| left << amount)
            }
            [left, "RSHIFT", amount] => {
                let amount: u32 = amount.parse().expect("amount should be a number");
                resolve(left, signals).map(|left| left >> amount)
            }

            _ => panic!("unknown expression: {tokens:?}"),
        };

        if let Some(signal) = signal {
            signals.entry(*target).or_insert(signal);
            skipped = 0;
        } else {
            skipped += 1;
            queue.push_back(instruction);
            assert!(skipped < queue.len(), "some wires never get a signal");
        }
    }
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
