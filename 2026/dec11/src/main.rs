use anyhow::{Result, bail};
use std::env;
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
}

enum Conditional {
    IfAccLessThan { y: i64 },
    IfAccGreaterThan { y: i64 },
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

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut acc = 2026;
    for line in read_lines(&filename)? {
        let line = line?;
        acc = parse(&line)?.run(acc);
    }
    println!("Dec 11, part 1: {acc}");

    Ok(())
}
