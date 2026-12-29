fn main() {
    aoc::run(2015, 1, part_one, part_two);
}

fn part_one(input: &str) -> i64 {
    input.chars().map(floor_change).sum()
}

fn part_two(input: &str) -> usize {
    input
        .chars()
        .scan(0, |floor, instruction| {
            *floor += floor_change(instruction);
            Some(*floor)
        })
        .position(|floor| floor == -1)
        .map(|index| index + 1)
        .expect("never enters the basement")
}

fn floor_change(instruction: char) -> i64 {
    match instruction {
        '(' => 1,
        ')' => -1,
        _ => panic!("unknown instruction: {instruction:?}"),
    }
}
