const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];
const FORBIDDEN_PAIRS: [&str; 4] = ["ab", "cd", "pq", "xy"];
const MIN_VOWELS: usize = 3;

fn main() {
    aoc::run(2015, 5, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    Some(input.lines().filter(|line| is_nice(line)).count())
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn is_nice(s: &str) -> bool {
    has_enough_vowels(s) && has_double_letter(s) && !has_forbidden_pair(s)
}

fn has_enough_vowels(s: &str) -> bool {
    s.chars().filter(|char| VOWELS.contains(char)).count() >= MIN_VOWELS
}

fn has_double_letter(s: &str) -> bool {
    s.as_bytes().array_windows().any(|[a, b]| a == b)
}

fn has_forbidden_pair(s: &str) -> bool {
    FORBIDDEN_PAIRS.into_iter().any(|pair| s.contains(pair))
}
