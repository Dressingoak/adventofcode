use anyhow::{Result, bail};
use std::{collections::HashMap, env, num::ParseIntError};
use utils::read_lines;

#[derive(Debug, Clone)]
enum Instruction {
    Position(i32, i32),
    Offset(String, i32, i32),
    Halfway(String, String),
}

impl Instruction {
    fn parse(s: &str) -> Result<(String, Self)> {
        match s.split_ascii_whitespace().collect::<Vec<_>>()[..] {
            [loc, "is", "at", coords] => {
                let res = coords
                    .split(',')
                    .map(|x| x.parse::<i32>())
                    .collect::<Result<Vec<_>, ParseIntError>>()?;
                if res.len() == 2 {
                    Ok((loc.to_string(), Instruction::Position(res[0], res[1])))
                } else {
                    bail!("Expected a coordinate of two values when parsing '{s}', got '{coords}'")
                }
            }
            [loc_a, "is", coords, "from", loc_b] => {
                let res = coords
                    .split(',')
                    .map(|x| x.parse::<i32>())
                    .collect::<Result<Vec<_>, ParseIntError>>()?;
                if res.len() == 2 {
                    Ok((
                        loc_a.to_string(),
                        Instruction::Offset(loc_b.to_string(), res[0], res[1]),
                    ))
                } else {
                    bail!("Expected a coordinate of two values when parsing '{s}', got '{coords}'")
                }
            }
            [loc_a, "is", "between", loc_b, "and", loc_c] => Ok((
                loc_a.to_string(),
                Instruction::Halfway(loc_b.to_string(), loc_c.to_string()),
            )),
            _ => bail!("Unexpected input: {s}"),
        }
    }
}

fn resolve(locations: &mut HashMap<String, Instruction>, location: &str) -> (i32, i32) {
    let (i, j) = match locations.get(location).cloned() {
        Some(Instruction::Position(i, j)) => (i, j),
        Some(Instruction::Offset(loc, i, j)) => {
            let (k, l) = if let Some(Instruction::Position(k, l)) = locations.get(&loc).cloned() {
                (k, l)
            } else {
                resolve(locations, &loc.to_string())
            };
            (k + i, l + j)
        }
        Some(Instruction::Halfway(a, b)) => {
            let (a_i, a_j) = if let Some(Instruction::Position(k, l)) = locations.get(&a).cloned() {
                (k, l)
            } else {
                resolve(locations, &a)
            };
            let (b_i, b_j) = if let Some(Instruction::Position(k, l)) = locations.get(&b).cloned() {
                (k, l)
            } else {
                resolve(locations, &b)
            };
            ((a_i + b_i) / 2, (a_j + b_j) / 2)
        }
        None => panic!("Cannot lookup non-existing key '{location}'"),
    };
    locations.insert(location.to_string(), Instruction::Position(i, j));
    (i, j)
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut locations: HashMap<String, Instruction> = HashMap::new();
    for line in read_lines(&filename)? {
        let line = line?;
        let (loc, ins) = Instruction::parse(&line)?;
        locations.insert(loc, ins);
    }
    let (i, j) = resolve(&mut locations, "SHOVEL");
    println!("Dec 7, part 1: {i},{j}");
    Ok(())
}
