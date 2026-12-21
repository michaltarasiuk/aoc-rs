const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    aoc::run(2, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    Some(travel(input))
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

fn travel(program: &str) -> u64 {
    let mut distance: u64 = 0;
    let mut position: usize = 0;
    for instruction in program.chars() {
        loop {
            distance += 1;
            position = (position + 1) % WAYPOINTS.len();
            if WAYPOINTS[position] == instruction {
                break;
            }
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(2)), Some(16));
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(2)), None);
    }
}
