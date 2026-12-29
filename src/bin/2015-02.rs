fn main() {
    aoc::run(2015, 2, part_one, part_two);
}

fn part_one(input: &str) -> u64 {
    input
        .lines()
        .map(parse_sorted_box)
        .map(|(a, b, c)| {
            let [ab, bc, ca] = [a * b, b * c, c * a];
            2 * (ab + bc + ca) + ab
        })
        .sum()
}

fn part_two(input: &str) -> u64 {
    input
        .lines()
        .map(parse_sorted_box)
        .map(|(a, b, c)| 2 * (a + b) + a * b * c)
        .sum()
}

fn parse_sorted_box(line: &str) -> (u64, u64, u64) {
    let mut dimensions: Vec<u64> = line
        .split('x')
        .map(|dimension| dimension.parse().expect("dimension should be a number"))
        .collect();
    dimensions.sort_unstable();
    let [a, b, c] = dimensions[..] else {
        panic!("box should have 3 dimensions: {line:?}")
    };
    (a, b, c)
}
