# Advent of Code in Rust

## Setup

1. Install [just](https://github.com/casey/just): `brew install just`
2. `cp .env.example .env` and set `session` to the `session` cookie from [adventofcode.com](https://adventofcode.com)

## Usage

```sh
just new 2      # create src/bin/2026-02.rs and download the input
just test 2     # run the example tests
just run 2      # run on the real input, in release mode
just check      # fmt, clippy and all tests, same as CI
```

The year defaults to `default_year` in the `justfile`. Add another year after the
day: `just new 2 2025`, `just run 2 2025`.

Shared helpers live in `src/lib.rs`. Inputs are not committed, as the
[AoC author asks](https://adventofcode.com/about).

Number types: `u64` for puzzle values and answers, `usize` for indexes and
lengths, and `i64` only when a value can be negative.

## Tests

Each day has `part_one_examples` and `part_two_examples`, which pass every
example from the puzzle text to `aoc::check` as `(input, expected)` pairs:

```rust
const EXAMPLE: &str = "\
#.#.#
.....
#.#.#";

#[test]
fn part_one_examples() {
    aoc::check(part_one, &[(EXAMPLE, 5), ("##\n##", 1)]);
}
```

- Name a multi-line example `EXAMPLE`, or `PART_TWO_EXAMPLE` if part two has its
  own. Start it with `"\` and close the quote right after the last line, so there
  is no trailing newline.
- Use only answers the puzzle gives, never ones computed by your own solution.
- Leave the list empty (`&[]`) until the part is solved.
