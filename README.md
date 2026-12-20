# Advent of Code 2026 in Rust

## Setup

1. Install [just](https://github.com/casey/just): `brew install just`
2. `cp .env.example .env` and set `session` to the `session` cookie from [adventofcode.com](https://adventofcode.com)

## Usage

```sh
just new 2      # create src/bin/02.rs and download the input
just example 2  # save the copied puzzle example to examples/02.txt
just test 2     # run the example tests
just run 2      # run on the real input, in release mode
just check      # fmt, clippy and all tests, same as CI
```

Shared helpers live in `src/lib.rs`. Inputs are not committed, as the
[AoC author asks](https://adventofcode.com/about).
