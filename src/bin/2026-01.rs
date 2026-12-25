use std::collections::HashMap;

fn main() {
    aoc::run(2026, 1, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    Some(ids_by_count(input).iter().rev().take(3).product())
}

fn part_two(input: &str) -> Option<u64> {
    Some(ids_by_count(input).iter().take(3).product())
}

fn ids_by_count(input: &str) -> Vec<u64> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let id = line.parse().expect("invalid id");
        *counts.entry(id).or_default() += 1;
    }

    let mut by_count: Vec<(u64, u64)> = counts.into_iter().collect();
    assert!(by_count.len() >= 3, "need at least 3 distinct ids");
    by_count.sort_unstable_by_key(|&(id, count)| (count, id));

    by_count.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_one_examples() {
        aoc::check(part_one, &[(EXAMPLE, 186_276)]);
    }

    #[test]
    fn part_two_examples() {
        aoc::check(part_two, &[(EXAMPLE, 193_050)]);
    }
}
