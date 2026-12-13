use anyhow::Result;
use std::{
    collections::{BinaryHeap, HashMap},
    env,
    fmt::Display,
    hash::Hash,
    mem::swap,
};
use utils::read_lines;

trait Navigate<N> {
    fn neighbors(&self, position: &N) -> impl Iterator<Item = (N, u64)>;
}

fn dijkstra<M, N>(data: &M, start: N) -> HashMap<N, u64>
where
    N: Clone + Ord + Eq + Hash,
    M: Navigate<N>,
{
    let mut queue = BinaryHeap::new();
    let mut dist = HashMap::new();
    dist.insert(start.clone(), 0);
    queue.push((0, start));
    while let Some((_, u)) = queue.pop() {
        for (v, c) in data.neighbors(&u) {
            let alt = dist.get(&u).unwrap() + c;
            if dist.get(&v).is_none_or(|&v_c| alt < v_c) {
                dist.insert(v.clone(), alt);
                queue.push((alt, v));
            }
        }
    }
    dist
}

#[derive(Debug, Default)]
struct Region {
    map: Vec<Vec<bool>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, row) in self.map.iter().enumerate() {
            for (j, &is_path) in row.iter().enumerate() {
                match (
                    self.robots.iter().find(|&&p| p == (i, j)).is_some(),
                    self.shelters.iter().find(|&&p| p == (i, j)).is_some(),
                    is_path,
                ) {
                    (true, _, _) => write!(f, "@")?,
                    (_, true, _) => write!(f, "S")?,
                    (_, _, true) => write!(f, ".")?,
                    (_, _, false) => write!(f, "#")?,
                }
            }
            writeln!(f)?
        }
        Ok(())
    }
}

impl Navigate<(usize, usize)> for Region {
    fn neighbors(&self, position: &(usize, usize)) -> impl Iterator<Item = ((usize, usize), u64)> {
        let &(i, j) = position;
        [(i - 1, j), (i, j + 1), (i + 1, j), (i, j - 1)]
            .into_iter()
            .filter_map(|(k, l)| {
                if self.map[k][l] {
                    Some(((k, l), 1))
                } else {
                    None
                }
            })
    }
}

fn parse<'a, I>(lines: I) -> Vec<Region>
where
    I: Iterator<Item = &'a str>,
{
    let mut regions = vec![];
    let mut current_region = Region::default();
    let mut i = 0;
    for l in lines {
        if l == "" {
            let mut new_region = Region::default();
            swap(&mut current_region, &mut new_region);
            regions.push(new_region);
            i = 0;
            continue;
        }
        let mut row = vec![];
        for (j, c) in l.chars().enumerate() {
            match c {
                '.' => row.push(true),
                '#' => row.push(false),
                '@' => {
                    row.push(true);
                    current_region.robots.push((i, j));
                }
                'S' => {
                    row.push(true);
                    current_region.shelters.push((i, j));
                }
                _ => panic!(),
            }
        }
        current_region.map.push(row);
        i += 1;
    }
    regions.push(current_region);
    regions
}

fn navigate(region: &Region) -> u64 {
    let mut all_instructions = 0;
    for &start in &region.robots {
        let costs = dijkstra(region, start);
        let instructions: Vec<_> = region
            .shelters
            .iter()
            .filter_map(|&shelter| costs.get(&shelter).cloned())
            .collect();
        if instructions.len() == 1 {
            all_instructions += instructions[0]
        } else {
            panic!()
        }
    }
    all_instructions
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut lines = vec![];
    for line in read_lines(&filename)? {
        let line = line?;
        lines.push(line);
    }
    let regions = parse(lines.iter().map(|l| l.as_str()));
    let product = regions
        .iter()
        .map(|region| navigate(region))
        .fold(1, |acc, cost| acc * cost);
    println!("Dec 10, part 1: {product}");

    Ok(())
}
