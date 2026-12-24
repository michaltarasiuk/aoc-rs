# Advent of Code in Rust

## Setup

1. Install [just](https://github.com/casey/just): `brew install just`
2. `cp .env.example .env` and set `session` to the `session` cookie from [adventofcode.com](https://adventofcode.com)

## Usage

```sh
just new 2      # create src/bin/2026-02.rs and download the input
just example 2  # save the copied puzzle example to examples/2026-02.txt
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

- `example_part_one` / `example_part_two`: one assert on `examples/YYYY-NN.txt`,
  `None` until the part is solved.
- `part_one_cases` / `part_two_cases`: optional, for short inline inputs. A table
  of `(input, expected)` checked in a loop, with the input in the assert message.

If the puzzle gives no answer for the example file, keep only the `_cases` test.
