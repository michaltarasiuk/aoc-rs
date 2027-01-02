# Advent of Code in Rust

## Setup

1. Install [just](https://github.com/casey/just): `brew install just`
2. `cp .env.example .env` and set `session` to the `session` cookie from [adventofcode.com](https://adventofcode.com)
3. `git config core.hooksPath .githooks` to run `just check` before each commit

## Usage

```sh
just new 2      # create src/bin/2026-02.rs and download the input
just run 2      # run on the real input, in release mode
just check      # fmt and clippy
```

The year defaults to `default_year` in the `justfile`. Add another year after the
day: `just new 2 2025`, `just run 2 2025`.

Shared helpers live in `src/lib.rs`. Inputs are not committed, as the
[AoC author asks](https://adventofcode.com/about).

Number types: `u64` for puzzle values and answers, `usize` for indexes and
lengths, and `i64` only when a value can be negative. When a std API returns
another type (like `leading_zeros` returning `u32`), keep that type instead of
converting.

Parsing: assume the input is valid. Parsers return the value directly and panic
with `expect` or `panic!` instead of returning `Option` or `Result`.
