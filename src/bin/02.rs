const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const FURTHEST_FIRST: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn main() {
    aoc::run(2, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    let program: Vec<char> = input.chars().collect();
    Some(travel(&program))
}

fn part_two(input: &str) -> Option<u64> {
    let mut program: Vec<char> = input.chars().collect();
    rearrange(&mut program);
    Some(travel(&program))
}

fn travel(program: &[char]) -> u64 {
    let mut distance: u64 = 0;
    let mut position: usize = 0;
    for instruction in program {
        loop {
            distance += 1;
            position = (position + 1) % WAYPOINTS.len();
            if WAYPOINTS[position] == *instruction {
                break;
            }
        }
    }
    distance
}

fn rearrange(program: &mut [char]) {
    program.sort_unstable_by_key(|color| FURTHEST_FIRST.iter().position(|next| next == color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(2)), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
