fn main() {
    aoc::run(2015, 2, part_one, part_two);
}

fn part_one(input: &str) -> u64 {
    let paper: u64 = input
        .lines()
        .map(parse_box)
        .map(|(l, w, h)| {
            let (a, b, c) = (l * w, w * h, h * l);
            2 * a + 2 * b + 2 * c + a.min(b).min(c)
        })
        .sum();
    paper
}

fn part_two(input: &str) -> u64 {
    let ribbon: u64 = input
        .lines()
        .map(parse_box)
        .map(|(l, w, h)| 2 * (l + w).min(w + h).min(h + l) + l * w * h)
        .sum();
    ribbon
}

fn parse_box(line: &str) -> (u64, u64, u64) {
    let dimensions: Vec<u64> = line
        .split('x')
        .map(|dimension| dimension.parse().expect("dimension should be a number"))
        .collect();
    let [l, w, h] = dimensions[..] else {
        panic!("box should have 3 dimensions: {line:?}")
    };
    (l, w, h)
}
