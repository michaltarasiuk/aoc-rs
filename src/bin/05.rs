use std::collections::{HashSet, VecDeque};

const MAX_DIGITS: usize = 4;

enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

fn main() {
    aoc::run(5, part_one, part_two);
}

fn part_one(input: &str) -> Option<u64> {
    let mut seen = HashSet::new();
    let buttons = parse_buttons(input);
    for a in &buttons {
        let first = press(0, a);
        seen.insert(first);
        for b in &buttons {
            let second = press(first, b);
            seen.insert(second);
            for c in &buttons {
                let third = press(second, c);
                seen.insert(third);
            }
        }
    }
    Some(seen.iter().sum())
}

fn part_two(input: &str) -> Option<u64> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([0]);
    let buttons = parse_buttons(input);
    while let Some(display) = queue.pop_front() {
        for button in &buttons {
            let next = press(display, button);
            if next.to_string().len() > MAX_DIGITS || seen.contains(&next) {
                continue;
            }
            seen.insert(next);
            queue.push_back(next);
        }
    }
    Some(seen.iter().sum())
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn parse_button(token: &str) -> Button {
    let label = token
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .expect("button should be in brackets");

    if label.parse::<u64>().is_ok() {
        Button::Append(label.to_string())
    } else if let Some(factor) = label.strip_prefix('*') {
        Button::Multiply(factor.parse().expect("factor should be a number"))
    } else if let Some(divisor) = label.strip_prefix('/') {
        Button::Divide(divisor.parse().expect("divisor should be a number"))
    } else if let Some((from, to)) = label.split_once("->") {
        Button::Replace {
            from: from.to_string(),
            to: to.to_string(),
        }
    } else if label == "oct" {
        Button::Octal
    } else if label == "bksp" {
        Button::Backspace
    } else {
        panic!("unknown button: {token}")
    }
}

fn press(display: u64, button: &Button) -> u64 {
    match button {
        Button::Append(a) => format!("{display}{a}")
            .parse()
            .expect("display should be a number"),
        Button::Multiply(a) => display * a,
        Button::Divide(a) => display / a,
        Button::Replace { from, to } => display
            .to_string()
            .replace(from, to)
            .parse()
            .expect("display should be a number"),
        Button::Octal => format!("{display:o}")
            .parse()
            .expect("display should be a number"),
        Button::Backspace => display / 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(&aoc::example(5)), Some(4268));
    }

    #[test]
    fn part_one_cases() {
        let cases = [("[bksp]", 0), ("[3]", 3 + 33 + 333)];
        for (input, expected) in cases {
            assert_eq!(part_one(input), Some(expected), "input:\n{input}");
        }
    }

    #[test]
    fn press_cases() {
        let cases = [
            (0, "[3]", 3),
            (3, "[3]", 33),
            (123, "[*11]", 1353),
            (118, "[/7]", 16),
            (101, "[1->8]", 808),
            (0, "[0->8]", 8),
            (123, "[oct]", 173),
            (26, "[bksp]", 2),
            (2, "[bksp]", 0),
        ];
        for (display, button, expected) in cases {
            assert_eq!(
                press(display, &parse_button(button)),
                expected,
                "{display} {button}"
            );
        }
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(&aoc::example(5)), Some(35_332_647));
    }

    #[test]
    fn part_two_cases() {
        let cases = [("[bksp]", 0), ("[3]", 3 + 33 + 333 + 3333)];
        for (input, expected) in cases {
            assert_eq!(part_two(input), Some(expected), "input:\n{input}");
        }
    }
}
