use anyhow::Result;
use std::{collections::HashMap, env};
use utils::read_lines;

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut ids = HashMap::new();

    for line in read_lines(&filename)? {
        let line = line?;
        let id = line.parse::<u32>()?;
        ids.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut ids: Vec<_> = ids.into_iter().collect::<Vec<_>>();
    ids.sort_by(|&a, &b| a.1.cmp(&b.1));
    let mut greatest = 1;
    let mut least = 1;
    ids.iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .for_each(|id| greatest *= id);
    println!("Dec 1, part 1: {greatest}");
    ids.into_iter()
        .take(3)
        .map(|(id, _)| id)
        .for_each(|id| least *= id);
    println!("Dec 1, part 2: {least}");
    Ok(())
}
