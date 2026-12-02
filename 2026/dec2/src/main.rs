use anyhow::Result;
use std::env;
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
        d += if step == 0 {6} else {step};
        i = j;
    }
    d
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let line = read_line(&filename)?;
    let dist = p1(&line);

    println!("Dec 2, part 1: {dist}");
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
}
