const TREE: char = '#';

fn main() {
    aoc::run(2026, 3, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    let grid = parse_grid(input);

    let mut squares = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell != TREE {
                continue;
            }
            for size in 1.. {
                let corners = [(x + size, y), (x, y + size), (x + size, y + size)];
                let cells = corners_at(&grid, corners);
                match cells {
                    Some([TREE, TREE, TREE]) => squares += 1,
                    Some(_) => {}
                    None => break,
                }
            }
        }
    }
    Some(squares)
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn corners_at(grid: &[Vec<char>], corners: [(usize, usize); 3]) -> Option<[char; 3]> {
    let [a, b, c] = corners.map(|(x, y)| grid.get(y)?.get(x).copied());
    Some([a?, b?, c?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(2026, 3)), Some(5));
    }

    #[test]
    fn part_one_cases() {
        let cases = [
            ("", 0),
            ("#", 0),
            ("##\n##", 1),
            ("##\n#.", 0),
            ("#.#\n...\n#.#", 1),
            ("###\n###\n###", 5),
        ];
        for (input, expected) in cases {
            assert_eq!(part_one(input), Some(expected), "input:\n{input}");
        }
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(2026, 3)), None);
    }
}
