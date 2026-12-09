use std::collections::HashSet;
use std::fs;
use std::io;

#[derive(Debug, Clone)]
enum Button {
    /// `[A]`: append the digit(s) A (replaces the display if it shows 0).
    Append(String),
    /// `[*A]`: multiply the display by A.
    Mul(u64),
    /// `[/A]`: divide the display by A, rounding down.
    Div(u64),
    /// `[A->B]`: replace every digit A with digit B.
    Replace(char, char),
    /// `[oct]`: show the display in octal.
    Oct,
    /// `[bksp]`: drop the rightmost digit (0 if only one digit is left).
    Bksp,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let inner = token.trim_start_matches('[').trim_end_matches(']');
            if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(a.chars().next().unwrap(), b.chars().next().unwrap())
            } else if let Some(n) = inner.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = inner.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if inner == "oct" {
                Button::Oct
            } else if inner == "bksp" {
                Button::Bksp
            } else {
                Button::Append(inner.to_string())
            }
        })
        .collect()
}

/// The display after pressing `button` while it shows `display`.
fn press(button: &Button, display: u64) -> u64 {
    match button {
        Button::Mul(m) => display * m,
        Button::Append(s) => {
            let s = format!("{}{}", display, s);
            s.parse().unwrap()
        }
        Button::Div(d) => display / d,
        Button::Replace(from, to) => {
            let s = format!("{}", display);
            s.replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap()
        }
        Button::Oct => {
            let s = format!("{:o}", display);
            s.parse().unwrap()
        }
        Button::Bksp => {
            let mut s = format!("{}", display);
            s.pop();
            s.parse().unwrap_or(0)
        }
    }
}

/// Sum of every distinct number the display can show after 0..=3 presses.
fn sum_reachable(buttons: &[Button]) -> u64 {
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    for _ in 0..3 {
        let mut next = HashSet::new();
        for &display in &frontier {
            for button in buttons {
                next.insert(press(button, display));
            }
        }
        reachable.extend(&next);
        frontier = next;
    }

    reachable.iter().sum()
}

/// Largest value the screen can show (four digits).
const MAX_DISPLAY: u64 = 9999;

/// Part 2: sum of every distinct number the display can ever show, with any
/// number of presses. A press whose result exceeds MAX_DISPLAY does nothing.
fn sum_reachable_all(buttons: &[Button]) -> u64 {
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    while !frontier.is_empty() {
        let mut next = HashSet::new();
        for &display in &frontier {
            for button in buttons {
                if let v = press(button, display)
                    && v <= MAX_DISPLAY
                    && reachable.insert(v)
                {
                    next.insert(v);
                }
            }
        }
        frontier = next;
    }

    reachable.iter().sum()
}

pub fn run() -> io::Result<()> {
    let input = fs::read_to_string("day5.txt")?;
    let buttons = parse_buttons(&input);

    println!("Part 1: {}", sum_reachable(&buttons));
    println!("Part 2: {}", sum_reachable_all(&buttons));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(sum_reachable(&buttons), 4268);
    }

    #[test]
    fn example_part2() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(sum_reachable_all(&buttons), 35332647);
    }
}
