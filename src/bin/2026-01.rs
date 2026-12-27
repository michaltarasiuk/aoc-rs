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
        let id = line.parse().expect("id should be a number");
        *counts.entry(id).or_default() += 1;
    }

    let mut by_count: Vec<(u64, u64)> = counts.into_iter().collect();
    assert!(by_count.len() >= 3, "need at least 3 distinct ids");
    by_count.sort_unstable_by_key(|&(id, count)| (count, id));

    by_count.into_iter().map(|(id, _)| id).collect()
}
