use std::fmt::Display;
use std::fs;
use std::time::Instant;

pub fn run<A: Display, B: Display>(
    year: u32,
    day: u32,
    part_one: impl FnOnce(&str) -> Option<A>,
    part_two: impl FnOnce(&str) -> Option<B>,
) {
    let input = read_input(year, day);

    print_part(1, &input, part_one);
    print_part(2, &input, part_two);
}

fn read_input(year: u32, day: u32) -> String {
    let path = format!("{}/inputs/{year}-{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {path}: {err}"))
        .trim_end()
        .to_string()
}

fn print_part<T: Display>(part: u32, input: &str, solve: impl FnOnce(&str) -> Option<T>) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = start.elapsed();

    match answer {
        Some(answer) => println!("Part {part}: {answer} ({elapsed:.1?})"),
        None => println!("Part {part}: not solved yet"),
    }
}
