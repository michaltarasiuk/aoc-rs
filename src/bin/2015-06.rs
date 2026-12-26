use std::collections::{HashMap, HashSet};

type Point = (u64, u64);

struct Rect {
    from: Point,
    to: Point,
}

impl Rect {
    fn points(&self) -> impl Iterator<Item = Point> {
        let (from_x, from_y) = self.from;
        let (to_x, to_y) = self.to;
        (from_x..=to_x).flat_map(move |x| (from_y..=to_y).map(move |y| (x, y)))
    }
}

enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

struct Instruction {
    action: Action,
    rect: Rect,
}

fn main() {
    aoc::run(2015, 6, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let mut lit_lights = HashSet::new();
    for Instruction { action, rect } in parse_instructions(input) {
        for light in rect.points() {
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
    Some(lit_lights.len())
}

fn part_two(input: &str) -> Option<u64> {
    let mut brightness: HashMap<Point, u64> = HashMap::new();
    for Instruction { action, rect } in parse_instructions(input) {
        for light in rect.points() {
            match action {
                Action::TurnOn => {
                    *brightness.entry(light).or_default() += 1;
                }
                Action::TurnOff => {
                    let light_brightness = brightness.entry(light).or_default();
                    *light_brightness = light_brightness.saturating_sub(1);
                }
                Action::Toggle => {
                    *brightness.entry(light).or_default() += 2;
                }
            }
        }
    }
    Some(brightness.values().sum())
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Instruction {
    let (action, rect_text) = if let Some(rest) = line.strip_prefix("turn on ") {
        (Action::TurnOn, rest)
    } else if let Some(rest) = line.strip_prefix("turn off ") {
        (Action::TurnOff, rest)
    } else if let Some(rest) = line.strip_prefix("toggle ") {
        (Action::Toggle, rest)
    } else {
        panic!("unknown action: {line:?}")
    };

    let rect = parse_rect(rect_text).unwrap_or_else(|| panic!("invalid rect: {line:?}"));
    Instruction { action, rect }
}

fn parse_rect(rect: &str) -> Option<Rect> {
    let (from, to) = rect.split_once(" through ")?;
    Some(Rect {
        from: parse_point(from)?,
        to: parse_point(to)?,
    })
}

fn parse_point(point: &str) -> Option<Point> {
    let (x, y) = point.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}
