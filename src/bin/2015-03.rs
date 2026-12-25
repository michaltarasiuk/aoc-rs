use std::collections::HashSet;

fn main() {
    aoc::run(2015, 3, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let mut santa = initial_position();
    let mut visited_houses = HashSet::from([santa]);
    for direction in input.chars() {
        step(&mut santa, direction);
        visited_houses.insert(santa);
    }
    Some(visited_houses.len())
}

fn part_two(input: &str) -> Option<usize> {
    let mut santa = initial_position();
    let mut robo_santa = initial_position();
    let mut visited_houses = HashSet::from([santa, robo_santa]);
    for (turn, direction) in input.chars().enumerate() {
        let deliverer = if turn.is_multiple_of(2) {
            &mut santa
        } else {
            &mut robo_santa
        };
        step(deliverer, direction);
        visited_houses.insert(*deliverer);
    }
    Some(visited_houses.len())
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
    fn part_one_examples() {
        aoc::check(part_one, &[(">", 2), ("^>v<", 4), ("^v^v^v^v^v", 2)]);
    }

    #[test]
    fn part_two_examples() {
        aoc::check(part_two, &[("^v", 3), ("^>v<", 3), ("^v^v^v^v^v", 11)]);
    }
}
