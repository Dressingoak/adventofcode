use anyhow::{Result, bail};
use std::{collections::HashSet, env};
use utils::read_lines;

enum Instruction {
    AccEqualAccPlusX {
        x: i64,
        modifier: Option<Conditional>,
    },
    AccEqualXMinusAcc {
        x: i64,
        modifier: Option<Conditional>,
    },
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        match self {
            Self::AccEqualAccPlusX {
                modifier: Some(Conditional::IfAccLessThan { y }),
                ..
            }
            | Self::AccEqualXMinusAcc {
                modifier: Some(Conditional::IfAccLessThan { y }),
                ..
            } if &acc >= y => acc,
            Self::AccEqualAccPlusX {
                modifier: Some(Conditional::IfAccGreaterThan { y }),
                ..
            }
            | Self::AccEqualXMinusAcc {
                modifier: Some(Conditional::IfAccGreaterThan { y }),
                ..
            } if &acc <= y => acc,
            Self::AccEqualAccPlusX { x, .. } => acc + *x,
            Self::AccEqualXMinusAcc { x, .. } => *x - acc,
        }
    }

    fn invert(&self, acc: i64) -> Vec<i64> {
        match self {
            Self::AccEqualAccPlusX {
                x,
                modifier: Some(cond),
            } => {
                let c1 = Some(acc).filter(|x| !cond.evaluate(*x));
                let c2 = Some(acc - *x).filter(|x| cond.evaluate(*x));
                [c1, c2].into_iter().flat_map(|x| x).collect()
            }
            Self::AccEqualXMinusAcc {
                x,
                modifier: Some(cond),
            } => {
                let c1 = Some(acc).filter(|x| !cond.evaluate(*x));
                let c2 = Some(*x - acc).filter(|x| cond.evaluate(*x));
                [c1, c2].into_iter().flat_map(|x| x).collect()
            }
            Self::AccEqualAccPlusX { x, .. } => vec![acc - *x],
            Self::AccEqualXMinusAcc { x, .. } => vec![*x - acc],
        }
    }
}

enum Conditional {
    IfAccLessThan { y: i64 },
    IfAccGreaterThan { y: i64 },
}

impl Conditional {
    fn evaluate(&self, value: i64) -> bool {
        match self {
            Self::IfAccLessThan { y } => value < *y,
            Self::IfAccGreaterThan { y } => value > *y,
        }
    }
}

fn parse(input: &str) -> Result<Instruction> {
    let split: Vec<_> = input.split_ascii_whitespace().collect();
    let res = match split[..] {
        ["acc", "=", "acc", "+", x] => Instruction::AccEqualAccPlusX {
            x: x.parse()?,
            modifier: None,
        },
        ["acc", "=", "acc", "+", x, "if", "acc", "<", y] => Instruction::AccEqualAccPlusX {
            x: x.parse()?,
            modifier: Some(Conditional::IfAccLessThan { y: y.parse()? }),
        },
        ["acc", "=", "acc", "+", x, "if", "acc", ">", y] => Instruction::AccEqualAccPlusX {
            x: x.parse()?,
            modifier: Some(Conditional::IfAccGreaterThan { y: y.parse()? }),
        },
        ["acc", "=", x, "-", "acc"] => Instruction::AccEqualXMinusAcc {
            x: x.parse()?,
            modifier: None,
        },
        ["acc", "=", x, "-", "acc", "if", "acc", "<", y] => Instruction::AccEqualXMinusAcc {
            x: x.parse()?,
            modifier: Some(Conditional::IfAccLessThan { y: y.parse()? }),
        },
        ["acc", "=", x, "-", "acc", "if", "acc", ">", y] => Instruction::AccEqualXMinusAcc {
            x: x.parse()?,
            modifier: Some(Conditional::IfAccGreaterThan { y: y.parse()? }),
        },
        _ => bail!("Unparseable input: {input}"),
    };
    Ok(res)
}

fn recurse(instructions: &[Instruction], i: usize, value: i64) -> usize {
    if i == instructions.len() {
        1
    } else {
        let mut count = 0;
        for value in instructions[i].invert(value) {
            count += recurse(instructions, i + 1, value)
        }
        count
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut instructions = vec![];
    for line in read_lines(&filename)? {
        let line = line?;
        instructions.push(parse(&line)?);
    }
    let acc = instructions.iter().fold(2026, |acc, ins| ins.run(acc));

    println!("Dec 11, part 1: {acc}");

    instructions.reverse();
    let mut acc = HashSet::new();
    acc.insert(2026);
    println!("0/{}: {:?}", instructions.len(), acc);
    // // let acc = instructions.iter().fold(acc, |acc, ins| acc.into_iter().flat_map(|acc| ins.invert(acc)).collect());
    for i in 0..instructions.len() {
        acc = acc
            .into_iter()
            .flat_map(|acc| instructions[i].invert(acc))
            .collect();
        println!("{}/{}: {:?}", i + 1, instructions.len(), acc);
    }
    println!("Dec 11, part 2: {}", acc.len());
    let count = recurse(&instructions, 0, 2026);
    println!("Dec 11, part 2: {}", count);

    Ok(())
}
