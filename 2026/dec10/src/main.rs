use anyhow::Result;
use std::{
    cmp::Ordering,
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

#[derive(Debug, PartialEq, Eq)]
struct ReverselyOrderedNode<N: Ord> {
    cost: u64,
    node: N,
}

impl<N: Ord> Ord for ReverselyOrderedNode<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl<N: Ord> PartialOrd for ReverselyOrderedNode<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn dijkstra<M, N>(data: &M, start: N) -> HashMap<N, u64>
where
    N: Clone + Ord + Eq + Hash,
    M: Navigate<N>,
{
    let mut queue = BinaryHeap::new();
    let mut dist = HashMap::new();
    dist.insert(start.clone(), 0);
    queue.push(ReverselyOrderedNode {
        cost: 0,
        node: start,
    });
    while let Some(ReverselyOrderedNode { node: u, .. }) = queue.pop() {
        for (v, c) in data.neighbors(&u) {
            let alt = dist.get(&u).unwrap() + c;
            if dist.get(&v).is_none_or(|&v_c| alt < v_c) {
                dist.insert(v.clone(), alt);
                queue.push(ReverselyOrderedNode { cost: alt, node: v });
            }
        }
    }
    dist
}

fn a_star<M, N, E, H>(data: &M, start: N, end_eval: E, heuristic: H) -> HashMap<N, u64>
where
    N: Clone + Ord + Eq + Hash,
    M: Navigate<N>,
    E: Fn(&M, &N) -> bool,
    H: Fn(&M, &N) -> u64,
{
    let mut queue = BinaryHeap::new();
    let mut dist = HashMap::new();
    dist.insert(start.clone(), 0);
    queue.push(ReverselyOrderedNode {
        cost: 0,
        node: start,
    });
    while let Some(ReverselyOrderedNode { node: u, .. }) = queue.pop() {
        if end_eval(data, &u) {
            break;
        }
        for (v, c) in data.neighbors(&u) {
            let alt = dist.get(&u).unwrap() + c;
            if dist.get(&v).is_none_or(|&v_c| alt < v_c) {
                dist.insert(v.clone(), alt);
                queue.push(ReverselyOrderedNode {
                    cost: alt + heuristic(data, &v),
                    node: v,
                });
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

#[derive(Debug, Default)]
struct RegionBroadcastMode(Region);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct MultiPosition(Vec<(usize, usize)>);

impl Navigate<MultiPosition> for RegionBroadcastMode {
    fn neighbors(&self, position: &MultiPosition) -> impl Iterator<Item = (MultiPosition, u64)> {
        [(-1, 0), (0, 1), (1, 0), (0, -1)]
            .into_iter()
            .map(|(di, dj)| {
                (
                    MultiPosition(
                        position
                            .0
                            .iter()
                            .cloned()
                            .map(|(i, j)| {
                                let k = (i as i32 + di) as usize;
                                let l = (j as i32 + dj) as usize;
                                if self.0.map[k][l] { (k, l) } else { (i, j) }
                            })
                            .collect(),
                    ),
                    1,
                )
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
        if l.is_empty() {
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

fn end_eval(region: &RegionBroadcastMode, position: &MultiPosition) -> bool {
    position
        .0
        .iter()
        .zip(region.0.shelters.iter())
        .all(|(&p, &s)| p == s)
}

fn heuristic(region: &RegionBroadcastMode, position: &MultiPosition) -> u64 {
    let diffs: Vec<_> = position
        .0
        .iter()
        .zip(region.0.shelters.iter())
        .map(|(&p, &s)| (p.0.abs_diff(s.0), p.1.abs_diff(s.1)))
        .collect();
    let di = diffs.iter().map(|&(di, _)| di).max().unwrap() as u64;
    let dj = diffs.iter().map(|&(_, dj)| dj).max().unwrap() as u64;
    di + dj
}

fn navigate_broadcast_mode(region: &RegionBroadcastMode) -> u64 {
    let start = MultiPosition(region.0.robots.clone());
    let costs = a_star(region, start, end_eval, heuristic);
    costs[&MultiPosition(region.0.shelters.clone())]
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut lines = vec![];
    for line in read_lines(&filename)? {
        let line = line?;
        lines.push(line);
    }
    let regions = parse(lines.iter().map(|l| l.as_str()));
    let product = regions.iter().map(navigate).product::<u64>();
    println!("Dec 10, part 1: {product}");

    let regions_broadcast_mode: Vec<_> = regions.into_iter().map(RegionBroadcastMode).collect();
    let product = regions_broadcast_mode
        .iter()
        .map(navigate_broadcast_mode)
        .product::<u64>();
    println!("Dec 10, part 2: {product}");

    Ok(())
}
