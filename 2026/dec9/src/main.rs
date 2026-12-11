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

    fn pipe_len_from(&self, start: (usize, usize)) -> usize {
        let (mut i, mut j) = start;
        let mut length = 0;
        let init = self.get(i, j).expect("Out of bounds");
        if init == '#' {
            return 0;
        }
        let init_dir = connections(init).iter().enumerate().find_map(|(dir, &connects)| if connects {Some(dir)} else {None}).unwrap();
        let mut current_dir = init_dir;
        loop {
            (i, j) = match current_dir {
                    0 if i > 0 => (i - 1, j),
                    1 => (i, j + 1),
                    2 => (i + 1, j),
                    3 if j > 0 =>(i, j - 1),
                    _ => panic!(),
                };
            let nxt = self.get(i, j).unwrap();
            length += 1;
            if (i, j) == start {
                break;
            }
            current_dir = connections(nxt).iter().enumerate().find_map(|(dir, &connects)| if (dir + 2) % 4 != current_dir && connects {Some(dir)} else {None}).unwrap();
        };
        length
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

    fn non_obstructions(&self) -> usize {
        let rows = self.grid.len();
        let cols = self.grid[0].len();
        let size = rows * cols;
        let obstructions: usize = self.grid.iter().map(|row| row.iter().filter(|&&c| c == '#').count()).sum();
        size - obstructions
    }

    fn fix_traces_backtracking(&mut self) {
        let mut stack = Vec::new();
        loop {
            let mut current_candidates: Option<((usize, usize), Vec<char>)> = None;
            let mut free = 0;
            let mut break_rows = false;
            for i in 0..self.grid.len() {
                if break_rows {
                    break;
                }
                for j in 0..self.grid[0].len() {
                    if self.grid[i][j] == '.' {
                        if let Some(candidates) = self.placeable(i, j) {
                            free += 1;
                            if candidates.is_empty() {
                                break_rows = true;
                                current_candidates = None;
                                break;
                            }
                            match current_candidates {
                                Some(ref cur) if candidates.len() >= cur.1.len() => {}
                                _ => current_candidates = Some(((i, j), candidates)),
                            }
                        }
                    }
                }
            }
            let fully_connected = if free == 0 {
                let non_obstructions = self.non_obstructions();
                let run = self.pipe_len_from((0, 0));
                if run == non_obstructions {
                    true
                } else {
                    false
                }
            } else {
                false
            };
            
            if let Some(((i, j), mut candidates)) = current_candidates {
                // Pick next
                let placement = candidates.pop().expect(
                    "Expected newly found candidates to always have atleast a single option",
                );
                self.grid[i][j] = placement;
                stack.push(((i, j), candidates));
            } else if (current_candidates.is_none() && free > 0) || (free == 0 && !fully_connected) {
                // Backtrack
                loop {
                    let ((i, j), mut candidates) =
                        stack.pop().expect("Stack exhausted, no solution found");
                    if let Some(placement) = candidates.pop() {
                        self.grid[i][j] = placement;
                        stack.push(((i, j), candidates));
                        break;
                    } else {
                        self.grid[i][j] = '.';
                    }
                }
            } else {
                // Finished
                break;
            }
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
