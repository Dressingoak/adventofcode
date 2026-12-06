use anyhow::{Result, anyhow};
use std::{collections::HashSet, env};
use utils::read_line;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    BackSpace,
}

impl Button {
    fn apply(&self, value: u32) -> u32 {
        match *self {
            Self::Append(a) => {
                if value == 0 {
                    a
                } else {
                    value * 10 + a
                }
            }
            Self::Multiply(a) => value * a,
            Self::Divide(a) => value / a,
            Self::Replace(a, b) => {
                if value == 0 && a == 0 {
                    return b;
                }
                let mut new = value;
                let mut old = value;
                let mut digits = 0;
                while old != 0 {
                    let v = old % 10;
                    if v == a {
                        new += b * 10u32.pow(digits);
                        new -= a * 10u32.pow(digits);
                    }
                    old /= 10;
                    digits += 1;
                }
                new
            }
            Self::Octal => {
                let mut old = value;
                let mut new = 0;
                let mut digits = 0;
                while old != 0 {
                    new += (old % 8) * 10u32.pow(digits);
                    old /= 8;
                    digits += 1;
                }
                new
            }
            Self::BackSpace => value / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        let stripped = value
            .strip_prefix("[")
            .and_then(|v| v.strip_suffix("]"))
            .ok_or(anyhow!("Missing brackets on input: {value}"))?;
        if let Ok(v) = stripped.parse::<u32>() {
            Ok(Self::Append(v))
        } else if stripped.starts_with('*')
            && let Ok(v) = stripped[1..].parse::<u32>()
        {
            Ok(Self::Multiply(v))
        } else if stripped.starts_with('/')
            && let Ok(v) = stripped[1..].parse::<u32>()
        {
            Ok(Self::Divide(v))
        } else {
            match stripped.split("->").collect::<Vec<_>>()[..] {
                [a, b] => {
                    if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                        Ok(Self::Replace(a, b))
                    } else {
                        Err(anyhow!("Could not parse '->'-split pattern: {value}"))
                    }
                }
                ["oct"] => Ok(Self::Octal),
                ["bksp"] => Ok(Self::BackSpace),
                _ => Err(anyhow!("Could not parse: {value}")),
            }
        }
    }
}

fn explore(known: &mut HashSet<u32>, buttons: &[Button], value: u32, left: u32) {
    if left == 0 {
        known.insert(value);
        return;
    }
    for button in buttons {
        let new = button.apply(value);
        explore(known, buttons, new, left - 1);
    }
}

fn explore_all(known: &mut HashSet<u32>, buttons: &[Button], value: u32) {
    known.insert(value);
    for button in buttons {
        let new = button.apply(value);
        if new > 9999 || known.contains(&new) {
            continue;
        }
        explore_all(known, buttons, new);
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let buttons = read_line(&filename)?
        .split_ascii_whitespace()
        .map(|input| input.try_into())
        .collect::<Result<Vec<Button>>>()?;

    let mut known = HashSet::new();
    explore(&mut known, &buttons, 0, 3);
    let sum: u32 = known.into_iter().sum();
    println!("Dec 5, part 1: {sum}");

    let mut known = HashSet::new();
    explore_all(&mut known, &buttons, 0);
    let sum: u32 = known.into_iter().sum();
    println!("Dec 5, part 2: {sum}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buttons() {
        // Append
        assert_eq!(3, Button::Append(3).apply(0));
        assert_eq!(33, Button::Append(3).apply(3));

        // Multiply
        assert_eq!(1353, Button::Multiply(11).apply(123));
        assert_eq!(0, Button::Multiply(11).apply(0));

        // Divide
        assert_eq!(16, Button::Divide(7).apply(118));
        assert_eq!(2, Button::Divide(7).apply(16));

        // Replace
        assert_eq!(1254567, Button::Replace(3, 5).apply(1234567));
        assert_eq!(5, Button::Replace(0, 5).apply(0));
        assert_eq!(234567, Button::Replace(1, 0).apply(1234567));
        assert_eq!(1234560, Button::Replace(7, 0).apply(1234567));

        // Octal
        assert_eq!(173, Button::Octal.apply(123));
        assert_eq!(255, Button::Octal.apply(173));

        // BackSpace
        assert_eq!(2, Button::BackSpace.apply(26));
        assert_eq!(0, Button::BackSpace.apply(2));
    }
}
