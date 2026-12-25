fn main() {
    aoc::run(2015, 1, part_one, part_two);
}

fn part_one(input: &str) -> Option<i64> {
    Some(input.chars().map(floor_change).sum())
}

fn part_two(input: &str) -> Option<usize> {
    let mut floor = 0;
    for (position, instruction) in (1..).zip(input.chars()) {
        floor += floor_change(instruction);
        if floor == -1 {
            return Some(position);
        }
    }
    panic!("never enters the basement")
}

fn floor_change(instruction: char) -> i64 {
    match instruction {
        '(' => 1,
        ')' => -1,
        _ => panic!("unknown instruction: {instruction:?}"),
    }
}
