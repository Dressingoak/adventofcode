use anyhow::{Result, bail};
use std::{collections::HashSet, env, fmt::Display};
use utils::read_lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    fn reverse(&self) -> Direction {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }
}

fn connections(x: char) -> HashSet<Direction> {
    let v = match x {
        '#' => vec![],
        '|' => vec![Direction::Top, Direction::Bottom], 
        '-' => vec![Direction::Left, Direction::Right], 
        'F' => vec![Direction::Right, Direction::Bottom], 
        '7' => vec![Direction::Left, Direction::Bottom], 
        'L' => vec![Direction::Right, Direction::Top],
        'J' => vec![Direction::Left, Direction::Top],
        _ => panic!(),
    };
    v.into_iter().collect()
}

fn base_print_times(x: char) -> Option<u64> {
    match x {
        '|' => Some(2),
        '-' => Some(3),
        'F' => Some(5),
        '7' => Some(7),
        'L' => Some(11),
        'J' => Some(13),
        _ => None,
    }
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

    fn placeable(&self, i: usize, j: usize) -> Option<char> {
        if self.get(i, j) != Some('.') {
            return None;
        }
        let mut candidates = vec![];
        for x in ['|', '-', 'F', '7', 'L', 'J'] {
            let conn = connections(x);
            let mut all = true;
            for dir in [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left] {
                let adj = match dir {
                    Direction::Top if i > 0 => self.get(i-1, j),
                    Direction::Right => self.get(i, j+1),
                    Direction::Bottom => self.get(i+1, j),
                    Direction::Left if j > 0 => self.get(i, j-1),
                    _ => None,
                }.unwrap_or('#');
                if adj == '.' {
                    continue;
                }
                let adj_conn: HashSet<_> = connections(adj).into_iter().map(|d| d.reverse()).collect();
                if !((adj_conn.contains(&dir) && conn.contains(&dir)) || (!adj_conn.contains(&dir) && !conn.contains(&dir))) {
                    all = false;
                    break;
                }
            }
            if all {
                candidates.push(x);
            }
        }
        if candidates.len() == 1 {
            Some(candidates[0])
        } else {
            None
        }
    }

    fn fix_traces(&mut self) {
        let mut current = 0;
        loop {
            for i in 0..self.grid.len() {
                for j in 0..self.grid[0].len() {
                    if let Some(x) = self.placeable(i, j) {
                        self.grid[i][j] = x;
                        current += 1;
                    }
                }
            }
            println!("Current: {current}");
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
                    .and_then(|x| base_print_times(x))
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
