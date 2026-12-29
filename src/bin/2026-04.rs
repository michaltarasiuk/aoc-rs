const UNKNOWN: char = '?';

fn main() {
    aoc::run(2026, 4, part_one, part_two);
}

fn part_one(input: &str) -> usize {
    input.lines().map(shortest_instructions).sum()
}

fn part_two(input: &str) -> usize {
    let barcode = input.replace('\n', "");
    shortest_instructions(&barcode)
}

fn shortest_instructions(barcode: &str) -> usize {
    let colors: Vec<char> = barcode.chars().collect();
    (1..=colors.len())
        .find(|&size| repeats_every(&colors, size))
        .expect("the whole barcode always fits")
}

fn repeats_every(colors: &[char], size: usize) -> bool {
    (0..size).all(|slot| {
        let mut known = colors
            .iter()
            .skip(slot)
            .step_by(size)
            .filter(|&&color| color != UNKNOWN);
        let first = known.next();
        known.all(|color| Some(color) == first)
    })
}
