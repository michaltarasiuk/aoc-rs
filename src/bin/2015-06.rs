use std::collections::HashSet;

#[derive(PartialEq, Eq, Hash)]
struct Point {
    x: u64,
    y: u64,
}

struct Range {
    from: Point,
    to: Point,
}

enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

struct Instruction {
    action: Action,
    range: Range,
}

fn main() {
    aoc::run(2015, 6, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let mut lit_lights = HashSet::new();
    for Instruction { action, range } in parse_instructions(input) {
        for x in range.from.x..=range.to.x {
            for y in range.from.y..=range.to.y {
                let light = Point { x, y };
                match action {
                    Action::TurnOn => {
                        lit_lights.insert(light);
                    }
                    Action::TurnOff => {
                        lit_lights.remove(&light);
                    }
                    Action::Toggle => {
                        if !lit_lights.remove(&light) {
                            lit_lights.insert(light);
                        }
                    }
                }
            }
        }
    }
    Some(lit_lights.len())
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Instruction {
    let (action, range_text) = if let Some(rest) = line.strip_prefix("turn on ") {
        (Action::TurnOn, rest)
    } else if let Some(rest) = line.strip_prefix("turn off ") {
        (Action::TurnOff, rest)
    } else if let Some(rest) = line.strip_prefix("toggle ") {
        (Action::Toggle, rest)
    } else {
        panic!("unknown action: {line:?}")
    };

    let range = parse_range(range_text).unwrap_or_else(|| panic!("invalid range: {line:?}"));
    Instruction { action, range }
}

fn parse_range(range: &str) -> Option<Range> {
    let (from, to) = range.split_once(" through ")?;
    Some(Range {
        from: parse_point(from)?,
        to: parse_point(to)?,
    })
}

fn parse_point(point: &str) -> Option<Point> {
    let (x, y) = point.split_once(',')?;
    Some(Point {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}
