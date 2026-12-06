use anyhow::Result;
use std::env;
use utils::read_lines;

#[derive(Debug)]
struct Combinations {
    items: usize,
    current: Vec<usize>,
    finished: bool,
}

impl Combinations {
    fn new(items: usize, size: usize) -> Self {
        Self {
            items,
            current: vec![0; size],
            finished: false,
        }
    }
}

impl Iterator for Combinations {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            None
        } else {
            let ret = self.current.clone();
            for i in 0..self.current.len() {
                if self.current[i] == self.items - 1 {
                    self.current[i] = 0;
                    if i == self.current.len() - 1 {
                        self.finished = true;
                    }
                } else {
                    self.current[i] += 1;
                    break;
                }
            }
            if self.current.is_empty() {
                self.finished = true;
            }
            Some(ret)
        }
    }
}

#[derive(Debug)]
struct Barcodes {
    pattern: String,
    combinations: Combinations,
}

impl Barcodes {
    fn new(pattern: &str) -> Self {
        let missing = pattern.chars().filter(|&c| c == '?').count();
        Self {
            pattern: pattern.to_string(),
            combinations: Combinations::new(6, missing),
        }
    }
}

impl Iterator for Barcodes {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
        self.combinations.next().map(|indices| {
            self.pattern
                .chars()
                .scan(indices, |indices, c| {
                    let c = match c {
                        '?' => COLORS[indices.pop().unwrap()],
                        c => c,
                    };
                    Some(c)
                })
                .collect()
        })
    }
}

fn compare(pattern: &str, candidate: &str) -> bool {
    let mut candidate_iter = candidate.chars().cycle();
    for a in pattern.chars() {
        let b = candidate_iter.next().unwrap();
        if a != '?' && a != b {
            return false;
        }
    }
    true
}

fn minimal_instructions(input: &str) -> u32 {
    for i in 1..input.len() + 1 {
        let substring = &input[..i];
        for candidate in Barcodes::new(substring) {
            if compare(input, &candidate) {
                return i as u32;
            }
        }
    }
    input.len() as u32
}

fn char_windows(src: &str, size: usize, stride: usize) -> impl Iterator<Item = &str> {
    let idx: Vec<usize> = src.char_indices().map(|(i, _)| i).chain([src.len()]).collect();
    let chars = idx.len() - 1;
    (0..chars).step_by(stride).map(move |k| &src[idx[k]..idx[(k + size).min(chars)]])
}

fn compare_and_merge(current: &str, test: &str) -> Option<String> {
    // print!("{current} | {test} -> ");
    let mut ret = String::with_capacity(current.len());
    for (a, b) in current.chars().zip(test.chars()) {
        let c = match (a, b) {
            ('?', x) => x,
            (x, '?') => x,
            (x, y) if x == y => x,
            _ => {
                // println!("❌");
                return None;
            }
        };
        ret.push(c);
    }
    // println!("✅");
    Some(ret)
}

fn minimal_instructions_v2(input: &str) -> u32 {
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
        total += minimal_instructions_v2(&line);
        combined.push_str(&line);
    }
    println!("Dec 4, part 1: {total}");
    let combined_instructions = minimal_instructions_v2(&combined);
    println!("Dec 4, part 2: {combined_instructions}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minimal_instructions() {
        assert_eq!(minimal_instructions_v2("rgbrgbrgbr"), 3);
        assert_eq!(minimal_instructions_v2("?rv"), 2);
        assert_eq!(minimal_instructions_v2("o??v???y"), 5);
        assert_eq!(minimal_instructions_v2("??bg?v??"), 4);
        assert_eq!(minimal_instructions_v2("??b?????"), 1);
        assert_eq!(minimal_instructions_v2("???"), 1);
    }
}