use std::ops::RangeInclusive;

type Assignment = RangeInclusive<u64>;

fn main() {
    aoc::run(2022, 4, part_one, part_two);
}

fn part_one(input: &str) -> usize {
    parse_pairs(input)
        .filter(|(a, b)| fully_contains(a, b) || fully_contains(b, a))
        .count()
}

fn part_two(input: &str) -> usize {
    parse_pairs(input)
        .filter(|(a, b)| overlaps(a, b) || overlaps(b, a))
        .count()
}

fn parse_pairs(input: &str) -> impl Iterator<Item = (Assignment, Assignment)> {
    input.lines().map(parse_pair)
}

fn parse_pair(line: &str) -> (Assignment, Assignment) {
    let (a, b) = line.split_once(',').expect("line should a comma");

    (parse_assignment(a), parse_assignment(b))
}

fn parse_assignment(assignment: &str) -> Assignment {
    let (start, end) = assignment
        .split_once('-')
        .expect("assignment should have a dash");
    let start = start.parse().expect("start should be a number");
    let end = end.parse().expect("end should be a number");
    start..=end
}

fn fully_contains(outer: &Assignment, inner: &Assignment) -> bool {
    outer.contains(inner.start()) && outer.contains(inner.end())
}

fn overlaps(outer: &Assignment, inner: &Assignment) -> bool {
    inner.clone().any(|section| outer.contains(&section))
}
