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

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut total = 0;

    for line in read_lines(&filename)? {
        total += minimal_instructions(&line?);
    }
    println!("Dec 4, part 1: {total}");
    Ok(())
}
