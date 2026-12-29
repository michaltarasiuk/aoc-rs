fn main() {
    aoc::run(2015, 10, part_one, part_two);
}

fn part_one(input: &str) -> usize {
    let mut digits: Vec<_> = input.chars().collect();
    for _ in 0..40 {
        digits = look_and_say(&digits);
    }
    digits.len()
}

fn part_two(_input: &str) -> u64 {
    todo!()
}

fn look_and_say(digits: &[char]) -> Vec<char> {
    let mut next = Vec::new();
    for run in digits.chunk_by(|a, b| a == b) {
        next.extend(run.len().to_string().chars());
        next.push(run[0]);
    }
    next
}
