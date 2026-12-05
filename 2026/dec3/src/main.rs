use anyhow::{Result, bail};
use std::{collections::HashSet, env, fmt::Display};
use utils::read_lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    i: usize,
    j: usize,
}

impl From<(usize, usize)> for Point {
    fn from((i, j): (usize, usize)) -> Self {
        Self { i, j }
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.i, self.j)
    }
}

struct PointSet {
    points: HashSet<Point>,
}

impl PointSet {
    fn new() -> Self {
        Self {
            points: HashSet::new(),
        }
    }

    fn add(&mut self, point: impl Into<Point>) {
        self.points.insert(point.into());
    }

    fn contains(&self, point: Point) -> bool {
        self.points.contains(&point)
    }

    fn count_squares(&self) -> u32 {
        let mut count = 0;
        for &Point { i: i1, j: j1 } in &self.points {
            for &Point { i: i2, j: j2 } in &self.points {
                if i1 == i2 && j2 > j1 {
                    let dist = j2 - j1;
                    if self.contains((i1 + dist, j2).into())
                        && self.contains((i1 + dist, j1).into())
                    {
                        count += 1
                    }
                }
            }
        }
        count
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut points = PointSet::new();
    for (i, line) in read_lines(&filename)?.enumerate() {
        for (j, c) in line?.chars().enumerate() {
            match c {
                '#' => points.add((i, j)),
                '.' => {}
                _ => bail!("Expected # or ., got {c}"),
            };
        }
    }
    let squares = points.count_squares();

    println!("Dec 3, part 1: {squares}");
    Ok(())
}
