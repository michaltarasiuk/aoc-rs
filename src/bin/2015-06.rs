const SIZE: usize = 1000;

struct Point {
    x: usize,
    y: usize,
}

struct Rect {
    from: Point,
    to: Point,
}

impl Rect {
    fn points(&self) -> impl Iterator<Item = Point> {
        let Rect { from, to } = self;
        (from.y..=to.y).flat_map(move |y| (from.x..=to.x).map(move |x| Point { x, y }))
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
    Some(lights.into_iter().filter(|&light| light).count())
}

fn part_two(input: &str) -> Option<u64> {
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
    Some(lights.iter().sum())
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
    Some(Point {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}
