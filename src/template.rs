fn main() {
    aoc::run(YEAR, DAY, part_one, part_two);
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
        assert_eq!(part_one(&aoc::example(YEAR, DAY)), None);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(YEAR, DAY)), None);
    }
}
