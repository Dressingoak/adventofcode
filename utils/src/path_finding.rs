use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

pub trait Navigate<N> {
    fn neighbors(&self, position: &N) -> impl Iterator<Item = (N, u64)>;
}

pub trait NavigateMut<N> {
    fn neighbors_mut(&mut self, position: &N) -> impl Iterator<Item = (N, u64)>;
}

impl<N, M: Navigate<N>> NavigateMut<N> for &M {
    fn neighbors_mut(&mut self, position: &N) -> impl Iterator<Item = (N, u64)> {
        self.neighbors(position)
    }
}

impl<N, M: NavigateMut<N>> NavigateMut<N> for &mut M {
    fn neighbors_mut(&mut self, position: &N) -> impl Iterator<Item = (N, u64)> {
        (**self).neighbors_mut(position)
    }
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

pub fn dijkstra<M, N>(data: &M, start: N) -> HashMap<N, u64>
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

pub fn dijkstra_mut<M, N>(data: &mut M, start: N) -> HashMap<N, u64>
where
    N: Clone + Ord + Eq + Hash,
    M: NavigateMut<N>,
{
    let mut queue = BinaryHeap::new();
    let mut dist = HashMap::new();
    dist.insert(start.clone(), 0);
    queue.push(ReverselyOrderedNode {
        cost: 0,
        node: start,
    });
    while let Some(ReverselyOrderedNode { node: u, .. }) = queue.pop() {
        for (v, c) in data.neighbors_mut(&u) {
            let alt = dist.get(&u).unwrap() + c;
            if dist.get(&v).is_none_or(|&v_c| alt < v_c) {
                dist.insert(v.clone(), alt);
                queue.push(ReverselyOrderedNode { cost: alt, node: v });
            }
        }
    }
    dist
}

pub fn a_star<M, N, E, H>(data: &M, start: N, end_eval: E, heuristic: H) -> HashMap<N, u64>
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

pub fn a_star_mut<M, N, E, H>(data: &mut M, start: N, end_eval: E, heuristic: H) -> HashMap<N, u64>
where
    N: Clone + Ord + Eq + Hash,
    M: NavigateMut<N>,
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
    let mut neighbors = Vec::new();
    while let Some(ReverselyOrderedNode { node: u, .. }) = queue.pop() {
        if end_eval(data, &u) {
            break;
        }
        neighbors.extend(data.neighbors_mut(&u));
        for (v, c) in neighbors.drain(..) {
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
