use anyhow::Result;
use std::env;
use utils::read_lines;

fn password(seed: &str, start: usize, length: usize) -> String {
    let mut buffer = Vec::new();
    buffer.extend(seed.chars());
    let mut n = 0;
    while buffer.len() < start + length {
        for i in (n..2*n+1).rev() {
            buffer.push(buffer[i]);
        }
        n += 1;
    }
    let mut ret = String::with_capacity(length);
    ret.extend(buffer[start-1..start+length-1].iter());
    ret
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut lines_iter = read_lines(&filename)?;
    let seed: String;
    if let Some(Ok(line)) = lines_iter.next() {
        seed = line
            .split_ascii_whitespace()
            .skip(1)
            .next()
            .unwrap()
            .to_string();
    } else {
        panic!()
    }
    let start: usize;
    if let Some(Ok(line)) = lines_iter.next() {
        start = line
            .split_ascii_whitespace()
            .skip(2)
            .next()
            .unwrap()
            .parse()?;
    } else {
        panic!()
    }
    let length: usize;
    if let Some(Ok(line)) = lines_iter.next() {
        length = line
            .split_ascii_whitespace()
            .skip(2)
            .next()
            .unwrap()
            .parse()?;
    } else {
        panic!()
    }
    let password = password(&seed, start, length);
    println!("Dec 8, part 1: {password}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password() {
        assert_eq!(password("abcde", 60, 8), "dceacbed".to_string());
    }
}
