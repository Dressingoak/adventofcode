use anyhow::Result;
use std::env;
use utils::read_lines;

fn password_naive(seed: &str, start: usize, length: usize) -> String {
    let mut buffer = Vec::new();
    buffer.extend(seed.chars());
    let mut n = 0;
    while buffer.len() < start + length {
        for i in (n..2 * n + 1).rev() {
            buffer.push(buffer[i]);
        }
        n += 1;
    }
    let mut ret = String::with_capacity(length);
    ret.extend(buffer[start - 1..start + length - 1].iter());
    ret
}

const fn square_root_floor(num: usize) -> usize {
    let mut r = 1;
    while r * r <= num {
        r += 1;
    }
    r - 1
}

/// For s >= 1, find n such that 1+2+...+(n-1) < s <= 1+2+...+n
/// and k such that s = 1+2+...+(n-1)+1+k
const fn find_n(s: usize) -> (usize, usize) {
    let d_root = square_root_floor(1 + 8 * (s - 1));
    let n = (d_root - 1) / 2 + 1;
    (n, s - n * (n - 1) / 2 - 1)
}

const fn find(seed: &str, i: usize) -> char {
    let m = seed.len();
    if i < m {
        seed.as_bytes()[i] as char
    } else {
        let j = i - m;
        let (n, k) = find_n(j + 1);
        let l = 2 * (n - 1) - k;
        find(seed, l)
    }
}

fn password_recursive(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start + length - 1)
        .map(|i| find(seed, i))
        .collect()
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
    let password = password_naive(&seed, start, length);
    println!("Dec 8, part 1: {password}");

    let password = password_recursive(&seed, 100000000000000 + start, length);
    println!("Dec 8, part 2: {password}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        assert_eq!(password_naive("abcde", 60, 8), "dceacbed".to_string());
    }

    #[test]
    fn test_find_n() {
        assert_eq!(find_n(1), (1, 0));
        assert_eq!(find_n(2), (2, 0));
        assert_eq!(find_n(3), (2, 1));
        assert_eq!(find_n(4), (3, 0));
        assert_eq!(find_n(5), (3, 1));
        assert_eq!(find_n(6), (3, 2));
        assert_eq!(find_n(7), (4, 0));
    }

    #[test]
    fn test_p2() {
        assert_eq!(
            password_recursive("abcde", 100000000000060, 8),
            "edebcaac".to_string()
        );
    }
}
