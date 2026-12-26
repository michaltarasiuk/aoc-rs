fn main() {
    aoc::run(2015, 4, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    Some(find_number(input, "00000"))
}

fn part_two(input: &str) -> Option<u64> {
    Some(find_number(input, "000000"))
}

fn find_number(input: &str, prefix: &str) -> u64 {
    (1..=u64::MAX)
        .find(|number| {
            let hash = md5::compute(format!("{input}{number}"));
            format!("{hash:x}").starts_with(prefix)
        })
        .expect("some number should give a hash with the prefix")
}
