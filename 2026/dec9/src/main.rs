use anyhow::{Result, bail};
use std::{collections::HashMap, env, fmt::Display};
use utils::read_lines;

const fn connections(x: char) -> [bool; 4] {
    match x {
        '#' => [false; 4],
        '|' => [true, false, true, false],
        '-' => [false, true, false, true],
        'F' => [false, true, true, false],
        '7' => [false, false, true, true],
        'L' => [true, true, false, false],
        'J' => [true, false, false, true],
        _ => panic!(),
    }
}

const fn alignable(x: char, other: char, dir: usize) -> bool {
    if other == '.' {
        return true;
    }
    let x_out = connections(x)[dir];
    let other_in = connections(other)[(dir + 2) % 4];
    !(x_out ^ other_in)
}

#[derive(Debug, Default)]
struct Mainboard {
    grid: Vec<Vec<char>>,
}

impl Mainboard {
    fn add_row(&mut self, input: &str) -> Result<()> {
        if self.grid.last().is_some_and(|row| row.len() != input.len()) {
            bail!(
                "Cannot add a row of size {} since other rows are of a different size",
                input.len()
            )
        }
        let mut row = Vec::with_capacity(input.len());
        for x in input.chars() {
            match x {
                '#' | '.' | '|' | '-' | 'F' | '7' | 'L' | 'J' => row.push(x),
                _ => bail!("Unexpected character '{x}'"),
            }
        }

        self.grid.push(row);
        Ok(())
    }

    fn get(&self, i: usize, j: usize) -> Option<char> {
        if i >= self.grid.len() || j >= self.grid[0].len() {
            None
        } else {
            Some(self.grid[i][j])
        }
    }

    fn placeable(&self, i: usize, j: usize) -> Option<Vec<char>> {
        if self.get(i, j) != Some('.') {
            return None;
        }
        let adj: Vec<_> = (0..4)
            .map(|dir| {
                let other = match dir {
                    0 if i > 0 => self.get(i - 1, j),
                    1 => self.get(i, j + 1),
                    2 => self.get(i + 1, j),
                    3 if j > 0 => self.get(i, j - 1),
                    _ => None,
                }
                .unwrap_or('#');
                (dir, other)
            })
            .collect();
        let mut candidates = vec![];
        for x in ['|', '-', 'F', '7', 'L', 'J'] {
            if adj.iter().all(|&(dir, other)| alignable(x, other, dir)) {
                candidates.push(x);
            }
        }
        Some(candidates)
    }

    fn fix_traces(&mut self) {
        let mut current = 0;
        loop {
            for i in 0..self.grid.len() {
                for j in 0..self.grid[0].len() {
                    match self.placeable(i, j) {
                        None => continue,
                        Some(v) => {
                            if v.len() == 1 {
                                self.grid[i][j] = v[0];
                                current += 1;
                            }
                        }
                    }
                }
            }
            if current == 0 {
                break;
            }
            current = 0;
        }
    }

    fn calculate_time(&self) -> u64 {
        let mut total = 0;
        for i in 0..self.grid.len() {
            for j in 0..self.grid[i].len() {
                let position_factor = (1 + i + j * 1000) as u64;
                let cost = self
                    .get(i, j)
                    .and_then(|x| match x {
                        '|' => Some(2),
                        '-' => Some(3),
                        'F' => Some(5),
                        '7' => Some(7),
                        'L' => Some(11),
                        'J' => Some(13),
                        _ => None,
                    })
                    .unwrap_or(0);
                total += position_factor * cost
            }
        }
        total
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            for c in row {
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut mainboard = Mainboard::default();
    for line in read_lines(&filename)? {
        let line = line?;
        mainboard.add_row(&line)?;
    }
    // println!("{mainboard}");
    mainboard.fix_traces();
    // println!("{mainboard}");
    let time = mainboard.calculate_time();
    println!("Dec 9, part 1: {time}");

    Ok(())
}
