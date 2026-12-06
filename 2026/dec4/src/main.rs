use anyhow::Result;
use std::env;
use utils::read_lines;

fn char_windows(src: &str, size: usize, stride: usize) -> impl Iterator<Item = &str> {
    let idx: Vec<usize> = src
        .char_indices()
        .map(|(i, _)| i)
        .chain([src.len()])
        .collect();
    let chars = idx.len() - 1;
    (0..chars)
        .step_by(stride)
        .map(move |k| &src[idx[k]..idx[(k + size).min(chars)]])
}

fn compare_and_merge(current: &str, test: &str) -> Option<String> {
    let mut ret = String::with_capacity(current.len());
    for (a, b) in current.chars().zip(test.chars()) {
        let c = match (a, b) {
            ('?', x) => x,
            (x, '?') => x,
            (x, y) if x == y => x,
            _ => {
                return None;
            }
        };
        ret.push(c);
    }
    Some(ret)
}

fn minimal_instructions(input: &str) -> u32 {
    for i in 1..input.len() + 1 {
        let mut substring = input[..i].to_string();
        let mut fits = true;
        // println!("-----------------");
        for slice in char_windows(input, i, i).skip(1) {
            if let Some(x) = compare_and_merge(&substring, slice) {
                substring = x;
            } else {
                fits = false;
                break;
            }
        }
        if fits {
            return i as u32;
        }
    }
    0
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut total = 0;
    let mut combined = String::new();

    for line in read_lines(&filename)? {
        let line = line?;
        total += minimal_instructions(&line);
        combined.push_str(&line);
    }
    println!("Dec 4, part 1: {total}");
    let combined_instructions = minimal_instructions(&combined);
    println!("Dec 4, part 2: {combined_instructions}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minimal_instructions() {
        assert_eq!(minimal_instructions("rgbrgbrgbr"), 3);
        assert_eq!(minimal_instructions("?rv"), 2);
        assert_eq!(minimal_instructions("o??v???y"), 5);
        assert_eq!(minimal_instructions("??bg?v??"), 4);
        assert_eq!(minimal_instructions("??b?????"), 1);
        assert_eq!(minimal_instructions("???"), 1);
    }
}
