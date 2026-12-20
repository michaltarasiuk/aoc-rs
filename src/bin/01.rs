fn main() {
    aoc::run(1, part_one, part_two);
}

fn part_one(_input: &str) -> Option<u64> {
    None
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(1)), None);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(1)), None);
    }
}
