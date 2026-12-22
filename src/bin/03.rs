const TREE: char = '#';

#[derive(Clone, Copy)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn step_x(mut self) -> Self {
        self.x += 1;
        self
    }

    fn step_y(mut self) -> Self {
        self.y += 1;
        self
    }
}

struct Square {
    points: [Point; 4],
}

impl Square {
    fn new(x: usize, y: usize) -> Self {
        Self {
            points: [Point { x, y }; 4],
        }
        .grow()
    }

    fn grow(self) -> Self {
        let [ts, te, bs, be] = self.points;
        Self {
            points: [ts, te.step_x(), bs.step_y(), be.step_x().step_y()],
        }
    }
}

fn main() {
    aoc::run(3, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    let grid = parse_grid(input);

    let mut squares: u64 = 0;
    for Point { x, y } in trees(input) {
        let mut square = Square::new(x, y);
        while let Some(cells) = corner_cells(&grid, &square) {
            let all_trees = cells.into_iter().all(|&cell| cell == TREE);
            if all_trees {
                squares += 1;
            }
            square = square.grow();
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

fn trees(input: &str) -> impl Iterator<Item = Point> {
    input.lines().enumerate().flat_map(|(y, line)| {
        line.chars()
            .enumerate()
            .filter(|&(_, cell)| cell == TREE)
            .map(move |(x, _)| Point { x, y })
    })
}

fn corner_cells<'a>(grid: &'a [Vec<char>], square: &Square) -> Option<[&'a char; 4]> {
    let [a, b, c, d] = square.points.map(|Point { x, y }| grid.get(y)?.get(x));
    Some([a?, b?, c?, d?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(3)), Some(5));
    }

    #[test]
    fn counts_small_and_large_squares() {
        let cases = [
            ("", 0),
            ("#", 0),
            ("##\n##", 1),
            ("##\n#.", 0),
            ("#.#\n...\n#.#", 1),
            ("###\n###\n###", 5),
        ];
        for (map, expected) in cases {
            assert_eq!(part_one(map), Some(expected), "map:\n{map}");
        }
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(3)), None);
    }
}
