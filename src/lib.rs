use std::fmt::Display;
use std::fs;
use std::time::Instant;

pub fn run<A: Display, B: Display>(
    year: u32,
    day: u32,
    part_one: impl Fn(&str) -> Option<A>,
    part_two: impl Fn(&str) -> Option<B>,
) {
    let input = read("inputs", year, day);

    print_part(1, &input, part_one);
    print_part(2, &input, part_two);
}

#[must_use]
pub fn example(year: u32, day: u32) -> String {
    read("examples", year, day)
}

fn read(dir: &str, year: u32, day: u32) -> String {
    let path = format!("{}/{dir}/{year}-{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {path}: {err}"))
        .trim_end()
        .to_string()
}

fn print_part<T: Display>(part: u32, input: &str, solve: impl Fn(&str) -> Option<T>) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = start.elapsed();

    match answer {
        Some(answer) => println!("Part {part}: {answer} ({elapsed:.1?})"),
        None => println!("Part {part}: not solved yet"),
    }
}
