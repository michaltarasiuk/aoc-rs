use std::collections::HashSet;

fn main() {
    aoc::run(2015, 3, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let mut position = initial_position();
    let mut visited = HashSet::from([position]);
    for direction in input.chars() {
        step(&mut position, direction);
        visited.insert(position);
    }
    Some(visited.len())
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn initial_position() -> (i64, i64) {
    (0, 0)
}

fn step((x, y): &mut (i64, i64), direction: char) {
    match direction {
        '^' => *y += 1,
        'v' => *y -= 1,
        '>' => *x += 1,
        '<' => *x -= 1,
        _ => panic!("unknown direction: {direction:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(">"), Some(2));
        assert_eq!(part_one("^>v<"), Some(4));
        assert_eq!(part_one("^v^v^v^v^v"), Some(2));
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(2015, 3)), None);
    }
}
