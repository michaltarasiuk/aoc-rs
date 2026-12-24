set dotenv-load

default_year := "2026"

default:
    @just --list

new day year=default_year: (fetch day year)
    #!/usr/bin/env bash
    set -euo pipefail
    file="src/bin/{{year}}-$(printf %02d {{trim_start_match(day, "0")}}).rs"
    if [ -e "$file" ]; then echo "$file already exists" >&2; exit 1; fi
    sed 's/YEAR/{{year}}/; s/DAY/{{trim_start_match(day, "0")}}/' src/template.rs > "$file"
    touch "examples/{{year}}-$(printf %02d {{trim_start_match(day, "0")}}).txt"
    echo "created $file"

fetch day year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail
    file="inputs/{{year}}-$(printf %02d {{trim_start_match(day, "0")}}).txt"
    if [ -e "$file" ]; then exit 0; fi
    : "${session:?set session in .env}"
    curl -fsS -A aoc-input-fetcher -H "Cookie: session=$session" -o "$file" \
        "https://adventofcode.com/{{year}}/day/{{trim_start_match(day, "0")}}/input"
    echo "downloaded $file"

example day year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail
    file="examples/{{year}}-$(printf %02d {{trim_start_match(day, "0")}}).txt"
    pbpaste > "$file"
    echo "saved to $file:"
    cat "$file"

run day year=default_year:
    cargo run --quiet --release --bin {{year}}-$(printf %02d {{trim_start_match(day, "0")}})

test day year=default_year:
    cargo test --quiet --bin {{year}}-$(printf %02d {{trim_start_match(day, "0")}})

check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test --quiet
