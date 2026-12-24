fn main() {
    aoc::run(2015, 1, part_one, part_two);
}

fn part_one(input: &str) -> Option<i64> {
    let floor = input
        .chars()
        .map(|instruction| match instruction {
            '(' => 1,
            ')' => -1,
            _ => panic!("unknown instruction: {instruction:?}"),
        })
        .sum();
    Some(floor)
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_cases() {
        let cases = [
            ("(())", 0),
            ("(()(()(", 3),
            ("))(((((", 3),
            ("())", -1),
            (")())())", -3),
        ];
        for (input, expected) in cases {
            assert_eq!(part_one(input), Some(expected), "input:\n{input}");
        }
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(2015, 1)), None);
    }
}
