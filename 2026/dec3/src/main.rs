use anyhow::{Result, bail};
use std::env;
use utils::read_lines;

struct SquareCornersIter {
    height: usize,
    width: usize,
    i: usize,
    j: usize,
    dist: usize,
}

impl SquareCornersIter {
    fn from_rect(width: usize, height: usize) -> Self {
        assert!(width >= 2 && height >= 2);
        Self {
            height,
            width,
            i: 0,
            j: 0,
            dist: 0,
        }
    }
}

impl Iterator for SquareCornersIter {
    type Item = [(usize, usize); 4];

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            height,
            width,
            i,
            j,
            dist,
        } = *self;
        self.dist += 1;
        if (i + dist + 1 < height) && (j + dist + 1 < width) {
        } else {
            if j < width - 2 {
                self.j += 1;
                self.dist = 1;
            } else {
                if i < height - 2 {
                    self.i += 1;
                    self.j = 0;
                    self.dist = 1;
                } else {
                    return None;
                }
            }
        }
        let Self { i, j, dist, .. } = *self;
        let k = i + dist;
        let l = j + dist;
        Some([(i, j), (i, l), (k, j), (k, l)])
    }
}

struct Trees {
    postions: Vec<Vec<bool>>,
}

impl Trees {
    fn get(&self, i: usize, j: usize) -> bool {
        let row = self.postions.get(i).expect("Out of bounds");
        *row.get(j).expect("Out of bounds")
    }

    fn count_squares(&self) -> u32 {
        let rows = self.postions.len();
        let cols = self
            .postions
            .get(0)
            .expect("Expected at least one row")
            .len();
        SquareCornersIter::from_rect(cols, rows)
            .map(|square| {
                if square.iter().all(|&(i, j)| self.get(i, j)) {
                    1
                } else {
                    0
                }
            })
            .sum()
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut rows = Vec::new();
    for line in read_lines(&filename)? {
        let mut cols = Vec::new();
        for c in line?.chars() {
            let is_tree = match c {
                '#' => true,
                '.' => false,
                _ => bail!("Expected # or ., got {c}"),
            };
            cols.push(is_tree);
        }
        rows.push(cols);
    }
    let trees = Trees { postions: rows };
    let squares = trees.count_squares();

    println!("Dec 3, part 1: {squares}");
    Ok(())
}
