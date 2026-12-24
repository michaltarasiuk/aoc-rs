fn main() {
    aoc::run(2015, 2, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    let paper: u64 = input
        .lines()
        .map(parse_box)
        .map(|(l, w, h)| {
            let (a, b, c) = (l * w, w * h, h * l);
            2 * a + 2 * b + 2 * c + a.min(b).min(c)
        })
        .sum();
    Some(paper)
}

fn part_two(input: &str) -> Option<u64> {
    let ribbon: u64 = input
        .lines()
        .map(parse_box)
        .map(|(l, w, h)| 2 * (l + w).min(w + h).min(h + l) + l * w * h)
        .sum();
    Some(ribbon)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one("2x3x4"), Some(58));
        assert_eq!(part_one("1x1x10"), Some(43));
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two("2x3x4"), Some(34));
        assert_eq!(part_two("1x1x10"), Some(14));
    }
}
