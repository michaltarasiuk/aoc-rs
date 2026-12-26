const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];
const FORBIDDEN_PAIRS: [&str; 4] = ["ab", "cd", "pq", "xy"];
const MIN_VOWELS: usize = 3;

fn main() {
    aoc::run(2015, 5, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let nice = input
        .lines()
        .filter(|s| has_enough_vowels(s) && has_double_letter(s) && !has_forbidden_pair(s));
    Some(nice.count())
}

fn part_two(input: &str) -> Option<usize> {
    let nice = input
        .lines()
        .filter(|s| has_repeated_pair(s) && has_letter_sandwich(s));
    Some(nice.count())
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

fn has_repeated_pair(s: &str) -> bool {
    s.as_bytes()
        .windows(2)
        .enumerate()
        .any(|(i, pair)| s.as_bytes()[i + 2..].windows(2).any(|other| other == pair))
}

fn has_letter_sandwich(s: &str) -> bool {
    s.as_bytes().array_windows().any(|[a, _, b]| a == b)
}
