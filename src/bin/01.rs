use std::collections::HashMap;

fn main() {
    aoc::run(1, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    Some(ids_by_count(input)?.iter().rev().take(3).product())
}

fn part_two(input: &str) -> Option<u64> {
    Some(ids_by_count(input)?.iter().take(3).product())
}

fn ids_by_count(input: &str) -> Option<Vec<u64>> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id = line.parse().expect("invalid id");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(u64, u64)> = counts.into_iter().collect();
    if by_count.len() < 3 {
        return None;
    }
    by_count.sort_unstable_by_key(|&(id, count)| (count, id));

    Some(by_count.into_iter().map(|(id, _)| id).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(1)), Some(186_276));
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(1)), Some(193_050));
    }
}
