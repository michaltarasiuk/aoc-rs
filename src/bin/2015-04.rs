const BITS_PER_HEX_DIGIT: u32 = 4;

fn main() {
    aoc::run(2015, 4, part_one, part_two);
}

fn part_one(input: &str) -> u64 {
    lowest_number(input, 5)
}

fn part_two(input: &str) -> u64 {
    lowest_number(input, 6)
}

fn lowest_number(secret_key: &str, hex_zeros: u32) -> u64 {
    (1..=u64::MAX)
        .find(|number| {
            let digest = md5::compute(format!("{secret_key}{number}"));
            let bits = u128::from_be_bytes(digest.0);
            bits.leading_zeros() >= hex_zeros * BITS_PER_HEX_DIGIT
        })
        .expect("some number should give a hash with enough leading zeros")
}
