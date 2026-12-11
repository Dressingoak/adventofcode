use anyhow::{Result, bail};
use std::{env, fmt::Display};
use utils::read_lines;

enum PipeTraversal {
    Next { i: usize, j: usize, dir: usize },
    Loop { length: usize },
}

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

    fn find_next_empty(&self, start: Option<((usize, usize), usize)>) -> PipeTraversal {
        let ((mut i, mut j), mut dir) = if let Some(s) = start {
            s
        } else {
            let rows = self.grid.len();
            let cols = self.grid[0].len();
            let mut start = None;
            for k in 0..(rows * cols) {
                let (i, j) = (k / cols, k % cols);
                let init = self.get(i, j).expect("Out of bounds");
                if init == '#' {
                    continue;
                }
                let dir = connections(init)
                    .iter()
                    .enumerate()
                    .find_map(|(dir, &connects)| if connects { Some(dir) } else { None })
                    .unwrap();
                start = Some(((i, j), dir));
                break;
            }
            match start {
                Some(s) => s,
                None => panic!(),
            }
        };
        let init = (i, j);
        let mut length = 0;
        loop {
            (i, j) = match dir {
                0 if i > 0 => (i - 1, j),
                1 => (i, j + 1),
                2 => (i + 1, j),
                3 if j > 0 => (i, j - 1),
                _ => panic!(),
            };
            let nxt = self.get(i, j).expect("Out of bounds");
            if nxt == '.' {
                return PipeTraversal::Next { i, j, dir };
            }
            length += 1;
            if (i, j) == init {
                break;
            }
            dir = connections(nxt)
                .iter()
                .enumerate()
                .find_map(|(d, &connects)| {
                    if (d + 2) % 4 != dir && connects {
                        Some(d)
                    } else {
                        None
                    }
                })
                .unwrap();
        }
        PipeTraversal::Loop { length }
    }

    fn neighbours_ok(&self, i: usize, j: usize) -> bool {
        // wrapping_sub gives usize::MAX at the edge, which get() treats as out of bounds -> placeable() is None
        [(i.wrapping_sub(1), j), (i, j + 1), (i + 1, j), (i, j.wrapping_sub(1))]
        .into_iter()
        .all(|(a, b)| self.placeable(a, b).is_none_or(|c| !c.is_empty()))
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

    fn expected_pipe_length(&self) -> usize {
        let rows = self.grid.len();
        let cols = self.grid[0].len();
        let size = rows * cols;
        let obstructions: usize = self
            .grid
            .iter()
            .map(|row| row.iter().filter(|&&c| c == '#').count())
            .sum();
        size - obstructions
    }

    fn fix_traces_backtracking(&mut self) {
        let mut stack: Vec<(((usize, usize), usize), Vec<char>)> = Vec::new();
        let expected_pipe_length = self.expected_pipe_length();
        let mut counter = 0;
        loop {
            if counter % 1_000_000 == 0 {
                println!("{}", stack.len());
            }
            
            let dead = stack
            .last()
            .is_some_and(|&(((i, j), _), _)| !self.neighbours_ok(i, j));

            let current_candidates = if dead {
                None // falls through to the Backtrack branch
            } else {
                let res = if let Some(&(((i, j), dir), _)) = stack.last() {
                    let x = self.get(i, j).expect("Out of bounds");
                    let dir = connections(x)
                        .iter()
                        .enumerate()
                        .find_map(|(d, &connects)| {
                            if (d + 2) % 4 != dir && connects {
                                Some(d)
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    self.find_next_empty(Some(((i, j), dir)))
                } else {
                    self.find_next_empty(None)
                };
                match res {
                    PipeTraversal::Next { i, j, dir } => {
                        Some((((i, j), dir), self.placeable(i, j).unwrap()))
                    }
                    PipeTraversal::Loop { length } if length < expected_pipe_length => None,
                    PipeTraversal::Loop { length } if length == expected_pipe_length => {
                        // Finished
                        break;
                    }
                    _ => panic!(),
                }
            };
            if let Some((((i, j), dir), mut candidates)) = current_candidates
                && let Some(placement) = candidates.pop()
            {
                // Pick next
                self.grid[i][j] = placement;
                stack.push((((i, j), dir), candidates));
            } else {
                // Backtrack
                loop {
                    let (((i, j), dir), mut candidates) =
                        stack.pop().expect("Stack exhausted, no solution found");
                    if let Some(placement) = candidates.pop() {
                        self.grid[i][j] = placement;
                        stack.push((((i, j), dir), candidates));
                        break;
                    } else {
                        self.grid[i][j] = '.';
                    }
                }
            }
            counter += 1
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

    mainboard.fix_traces_backtracking();
    // println!("{mainboard}");
    let time = mainboard.calculate_time();
    println!("Dec 9, part 2: {time}");

    Ok(())
}
