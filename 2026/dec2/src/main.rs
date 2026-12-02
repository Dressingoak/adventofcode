use anyhow::Result;
use std::{collections::HashMap, env};
use utils::read_line;

fn p1(input: &str) -> u32 {
    let mut d = 0;
    let mut i = 0;
    for c in input.chars() {
        let j = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unexpected color in input: '{c}'"),
        };
        let step = (6 + j - i) % 6;
        d += if step == 0 { 6 } else { step };
        i = j;
    }
    d
}

fn p2(input: &str) -> u32 {
    let mut map = HashMap::new();
    for c in input.chars() {
        map.entry(c).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut str = String::new();
    let mut c = 'r';
    for _ in 0..map.remove(&c).unwrap() {
        str.push(c);
    }
    while !map.is_empty() {
        let i = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unexpected color in input: '{c}'"),
        };
        for j in (0..6).map(|k| (5 + i - k) % 6) {
            let cc = match j {
                0 => 'r',
                1 => 'o',
                2 => 'y',
                3 => 'g',
                4 => 'b',
                5 => 'v',
                _ => unreachable!(),
            };
            if let Some(times) = map.remove(&cc) {
                for _ in 0..times {
                    str.push(cc);
                }
                c = cc;
                break;
            }
        }
    }

    // println!("{input} -> {str}");
    p1(&str)
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let line = read_line(&filename)?;
    let dist = p1(&line);

    println!("Dec 2, part 1: {dist}");

    let optimal = p2(&line);

    println!("Dec 2, part 2: {optimal}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }

    #[test]
    fn test_p2() {
        assert_eq!(p2("rybryb"), 32);
        assert_eq!(p2("vrvbvg"), 33);
        assert_eq!(p2("groovyyoyo"), 55);
        assert_eq!(p2("roygbvroygbvroygbv"), 103);
    }
}
