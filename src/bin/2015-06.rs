const SIZE: usize = 1000;

struct Point {
    x: usize,
    y: usize,
}

struct Rect {
    a: Point,
    b: Point,
}

impl Rect {
    fn points(&self) -> impl Iterator<Item = Point> {
        let Rect { a, b } = self;
        (a.y..=b.y).flat_map(move |y| (a.x..=b.x).map(move |x| Point { x, y }))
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

fn part_one(input: &str) -> usize {
    let mut lights = vec![false; SIZE * SIZE];
    for Instruction { action, rect } in parse_instructions(input) {
        for Point { x, y } in rect.points() {
            let light = &mut lights[x + y * SIZE];
            *light = match action {
                Action::TurnOn => true,
                Action::TurnOff => false,
                Action::Toggle => !*light,
            };
        }
    }
    lights.into_iter().filter(|&light| light).count()
}

fn part_two(input: &str) -> u64 {
    let mut lights = vec![0_u64; SIZE * SIZE];
    for Instruction { action, rect } in parse_instructions(input) {
        for Point { x, y } in rect.points() {
            let light = &mut lights[x + y * SIZE];
            *light = match action {
                Action::TurnOn => *light + 1,
                Action::TurnOff => light.saturating_sub(1),
                Action::Toggle => *light + 2,
            };
        }
    }
    lights.iter().sum()
}

fn parse_instructions(input: &str) -> impl Iterator<Item = Instruction> {
    input.lines().map(parse_instruction)
}

fn parse_instruction(line: &str) -> Instruction {
    let (action, rect) = if let Some(rest) = line.strip_prefix("turn on ") {
        (Action::TurnOn, rest)
    } else if let Some(rest) = line.strip_prefix("turn off ") {
        (Action::TurnOff, rest)
    } else if let Some(rest) = line.strip_prefix("toggle ") {
        (Action::Toggle, rest)
    } else {
        panic!("unknown action: {line:?}")
    };

    Instruction {
        action,
        rect: parse_rect(rect),
    }
}

fn parse_rect(rect: &str) -> Rect {
    let (from, to) = rect
        .split_once(" through ")
        .expect("rect should have two corners");
    Rect {
        a: parse_point(from),
        b: parse_point(to),
    }
}

fn parse_point(point: &str) -> Point {
    let (x, y) = point.split_once(',').expect("point should have a comma");
    Point {
        x: x.parse().expect("x should be a number"),
        y: y.parse().expect("y should be a number"),
    }
}
