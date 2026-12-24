const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const FURTHEST_FIRST: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn main() {
    aoc::run(2026, 2, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    Some(travel(input.chars()))
}

fn part_two(input: &str) -> Option<u64> {
    let mut program: Vec<char> = input.chars().collect();
    rearrange(&mut program);
    Some(travel(program))
}

fn travel(program: impl IntoIterator<Item = char>) -> u64 {
    let mut distance = 0;
    let mut position = 0;
    for instruction in program {
        assert!(
            WAYPOINTS.contains(&instruction),
            "unknown color: {instruction:?}"
        );
        loop {
            distance += 1;
            position = (position + 1) % WAYPOINTS.len();
            if WAYPOINTS[position] == instruction {
                break;
            }
        }
    }
    distance
}

fn rearrange(program: &mut [char]) {
    program.sort_unstable_by_key(|color| FURTHEST_FIRST.iter().position(|next| next == color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(2026, 2)), Some(16));
    }

    #[test]
    fn part_one_cases() {
        let cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (input, expected) in cases {
            assert_eq!(part_one(input), Some(expected), "input:\n{input}");
        }
    }

    #[test]
    fn part_two_cases() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in cases {
            assert_eq!(part_two(input), Some(expected), "input:\n{input}");
        }
    }
}
