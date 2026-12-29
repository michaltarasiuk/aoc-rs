fn main() {
    aoc::run(2015, 10, part_one, part_two);
}

fn part_one(input: &str) -> usize {
    look_and_say_times(input, 40).len()
}

fn part_two(input: &str) -> usize {
    look_and_say_times(input, 50).len()
}

fn look_and_say_times(input: &str, times: usize) -> Vec<char> {
    let mut digits: Vec<_> = input.chars().collect();
    for _ in 0..times {
        digits = look_and_say(&digits);
    }
    digits
}

fn look_and_say(digits: &[char]) -> Vec<char> {
    let mut next = Vec::new();
    for run in digits.chunk_by(|a, b| a == b) {
        next.extend(run.len().to_string().chars());
        next.push(run[0]);
    }
    next
}
