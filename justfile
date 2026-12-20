set dotenv-load

default:
    @just --list

new day: && (fetch day)
    #!/usr/bin/env bash
    set -euo pipefail
    file="src/bin/$(printf %02d {{day}}).rs"
    if [ -e "$file" ]; then echo "$file already exists" >&2; exit 1; fi
    sed 's/DAY/{{day}}/' src/template.rs > "$file"
    mkdir -p examples
    touch "examples/$(printf %02d {{day}}).txt"
    echo "created $file"

fetch day:
    #!/usr/bin/env bash
    set -euo pipefail
    file="inputs/$(printf %02d {{day}}).txt"
    if [ -e "$file" ]; then exit 0; fi
    : "${session:?set session in .env}"
    mkdir -p inputs
    curl -fsS -A aoc-input-fetcher -H "Cookie: session=$session" -o "$file" \
        "https://adventofcode.com/2026/day/{{day}}/input"
    echo "downloaded $file"

example day:
    #!/usr/bin/env bash
    set -euo pipefail
    file="examples/$(printf %02d {{day}}).txt"
    mkdir -p examples
    pbpaste > "$file"
    echo "saved to $file:"
    cat "$file"

run day:
    cargo run --quiet --release --bin $(printf %02d {{day}})

test day:
    cargo test --quiet --bin $(printf %02d {{day}})

check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test --quiet
