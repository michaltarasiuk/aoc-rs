const UNKNOWN: char = '?';

fn main() {
    aoc::run(2026, 4, part_one, part_two);
}

fn part_one(input: &str) -> Option<usize> {
    let mut total_instructions = 0;
    for line in input.lines() {
        total_instructions += shortest_instructions(line);
    }
    Some(total_instructions)
}

fn part_two(input: &str) -> Option<usize> {
    let barcode = input.replace('\n', "");
    Some(shortest_instructions(&barcode))
}

fn shortest_instructions(barcode: &str) -> usize {
    let mut size = 1;
    let colors: Vec<char> = barcode.chars().collect();
    loop {
        let groups = group_by_slot(&colors, size);
        if matches(&groups) {
            break size;
        }
        size += 1;
    }
}

fn group_by_slot(colors: &[char], size: usize) -> Vec<Vec<char>> {
    let mut groups = vec![Vec::new(); size];
    for chunk in colors.chunks(size) {
        for (slot, &color) in chunk.iter().enumerate() {
            groups[slot].push(color);
        }
    }
    groups
}

fn matches(groups: &[Vec<char>]) -> bool {
    groups.iter().all(|group| {
        let known: Vec<char> = group
            .iter()
            .copied()
            .filter(|&color| color != UNKNOWN)
            .collect();
        all_equal(&known)
    })
}

fn all_equal(colors: &[char]) -> bool {
    colors.windows(2).all(|part| part[0] == part[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(2026, 4)), Some(16));
    }

    #[test]
    fn part_one_cases() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (input, expected) in cases {
            assert_eq!(part_one(input), Some(expected), "input:\n{input}");
        }
    }

    #[test]
    fn part_two_cases() {
        let cases = [(
            "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r",
            16,
        )];
        for (input, expected) in cases {
            assert_eq!(part_two(input), Some(expected), "input:\n{input}");
        }
    }
}
