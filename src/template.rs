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
    fn part_one_examples() {
        aoc::check(part_one, &[]);
    }

    #[test]
    fn part_two_examples() {
        aoc::check(part_two, &[]);
    }
}
