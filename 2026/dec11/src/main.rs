use anyhow::{Result, bail};
use std::env;
use utils::read_lines;

#[derive(Debug, Clone, Copy)]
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

    fn invert(&self, acc: Interval) -> Vec<Interval> {
        match *self {
            Self::AccEqualAccPlusX {
                x,
                modifier: Some(Conditional::IfAccLessThan { y }),
            } => [
                acc.plus(-x).filter(Conditional::IfAccLessThan { y }),
                acc.filter(Conditional::IfAccGreaterThan { y: y - 1 }),
            ],
            Self::AccEqualAccPlusX {
                x,
                modifier: Some(Conditional::IfAccGreaterThan { y }),
            } => [
                acc.plus(-x).filter(Conditional::IfAccGreaterThan { y }),
                acc.filter(Conditional::IfAccLessThan { y: y + 1 }),
            ],
            Self::AccEqualAccPlusX { x, modifier: None } => [Some(acc.plus(-x)), None],

            Self::AccEqualXMinusAcc {
                x,
                modifier: Some(Conditional::IfAccLessThan { y }),
            } => [
                acc.neg().plus(x).filter(Conditional::IfAccLessThan { y }),
                acc.filter(Conditional::IfAccGreaterThan { y: y - 1 }),
            ],
            Self::AccEqualXMinusAcc {
                x,
                modifier: Some(Conditional::IfAccGreaterThan { y }),
            } => [
                acc.neg()
                    .plus(x)
                    .filter(Conditional::IfAccGreaterThan { y }),
                acc.filter(Conditional::IfAccLessThan { y: y + 1 }),
            ],
            Self::AccEqualXMinusAcc { x, modifier: None } => [Some(acc.neg().plus(x)), None],
        }
        .into_iter()
        .flat_map(|x| x)
        .collect()
    }
}

#[derive(Debug, Clone, Copy)]
enum Conditional {
    IfAccLessThan { y: i64 },
    IfAccGreaterThan { y: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    start: i64,
    end: i64,
}

impl Interval {
    fn new(start: i64, end: i64) -> Self {
        Interval { start, end }
    }

    fn point(value: i64) -> Self {
        Interval {
            start: value,
            end: value + 1,
        }
    }

    fn filter(self, condition: Conditional) -> Option<Self> {
        let Interval { start, end } = self;
        match condition {
            Conditional::IfAccLessThan { y } => Interval::new(start, y.min(end)).validate(),
            Conditional::IfAccGreaterThan { y } => Interval::new(start.max(y + 1), end).validate(),
        }
    }

    fn validate(self) -> Option<Self> {
        let Interval { start, end } = self;
        if end - start > 0 { Some(self) } else { None }
    }

    fn plus(self, value: i64) -> Self {
        let Interval { start, end } = self;
        Interval::new(start + value, end + value)
    }

    fn neg(self) -> Self {
        let Interval { start, end } = self;
        Interval::new(-end + 1, -start + 1)
    }

    fn len(&self) -> usize {
        let Interval { start, end } = self;
        (end - start) as usize
    }

    fn merge(self, other: Self) -> Option<Self> {
        let (a, b) = if self <= other {
            (self, other)
        } else {
            (other, self)
        };
        if b.start <= a.end {
            Some(Interval::new(a.start, a.end.max(b.end)))
        } else {
            None
        }
    }
}

#[derive(Debug, Default, Clone)]
struct IntervalSet {
    intervals: Vec<Interval>,
}

impl IntervalSet {
    fn push(&mut self, mut interval: Interval) {
        self.intervals.retain(|cur| match cur.merge(interval) {
            Some(merged) => {
                interval = merged;
                false
            }
            None => true,
        });
        self.intervals.push(interval);
        self.intervals.sort();
    }

    fn len(&self) -> usize {
        self.intervals.len()
    }

    fn size(&self) -> usize {
        self.intervals
            .iter()
            .map(|i| i.len())
            .fold(0, |acc, cur| acc + cur)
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
    let mut acc = IntervalSet::default();
    acc.push(Interval::point(2026));
    println!("0/{}: {:?}", instructions.len(), acc.len());
    for i in 0..instructions.len() {
        let intervals: Vec<Interval> = acc
            .intervals
            .iter()
            .flat_map(|&acc| instructions[i].invert(acc))
            .collect();
        acc = IntervalSet::default();
        intervals
            .into_iter()
            .for_each(|interval| acc.push(interval));
        println!("{}/{}: {:?}", i + 1, instructions.len(), acc.len());
    }
    println!("Dec 11, part 2: {}", acc.size());

    Ok(())
}
