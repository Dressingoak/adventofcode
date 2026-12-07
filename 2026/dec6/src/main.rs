use anyhow::Result;
use std::{
    collections::{HashMap, HashSet},
    env,
};
use utils::read_lines;

fn square_root(num: usize) -> Option<usize> {
    let mut r = 1;
    while r * r < num {
        r += 1;
    }
    if r * r == num { Some(r) } else { None }
}

fn solve(connections: &mut HashMap<u32, HashSet<u32>>) -> (Vec<Vec<u32>>, u32) {
    let sides = square_root(connections.len()).expect("Expects lights to make up a square");
    let mut grid: Vec<Vec<Option<u32>>> = vec![vec![None; sides]; sides];
    for i in 0..sides {
        for j in 0..sides {
            // println!("At node: ({i}, {j})");
            let expected_neighbors = match (i, j) {
                (0, 0) => 2,
                (0, k) | (k, 0) if k == sides - 1 => 2,
                (k, l) if k == sides - 1 && k == l => 2,
                (k, _) | (_, k) if k == 0 || k == sides - 1 => 3,
                _ => 4,
            };
            let adj = match (i, j) {
                (0, 0) => vec![],
                (0, k) => vec![grid[0][k - 1].unwrap()],
                (k, 0) => vec![grid[k - 1][0].unwrap()],
                (k, l) => vec![grid[k][l - 1].unwrap(), grid[k - 1][l].unwrap()],
            };
            // println!("Adj: {adj:?}");
            let candidate = connections
                .iter()
                .filter(|(_, v)| v.len() == expected_neighbors)
                .filter_map(move |(k, v)| {
                    for k2 in &adj {
                        if !v.contains(k2) {
                            return None;
                        }
                    }
                    Some(*k)
                })
                .next();
            if let Some(candidate) = candidate {
                connections.remove(&candidate);
                grid[i][j] = Some(candidate);
            } else {
                panic!("Could not find candiate to place");
            }
        }
    }
    let grid: Vec<Vec<u32>> = grid
        .into_iter()
        .map(|v| v.into_iter().map(|x| x.unwrap()).collect())
        .collect();
    let center = grid[sides / 2][sides / 2];
    (grid, center)
}

fn find(grid: &Vec<Vec<u32>>, id: u32) -> Option<(usize, usize)> {
    let sides = grid.len();
    for i in 0..sides {
        for j in 0..sides {
            if grid[i][j] == id {
                return Some((i, j));
            }
        }
    }
    None
}

fn rotate(grid: &mut Vec<Vec<u32>>) {
    let sides = grid.len();
    let mut new_grid: Vec<Vec<Option<u32>>> = vec![vec![None; sides]; sides];
    for i in 0..sides {
        for j in 0..sides {
            new_grid[sides - j - 1][i] = Some(grid[i][j]);
        }
    }
    *grid = new_grid
        .into_iter()
        .map(|v| v.into_iter().map(|x| x.unwrap()).collect())
        .collect();
}

fn flip(grid: &mut Vec<Vec<u32>>) {
    let sides = grid.len();
    let mut new_grid: Vec<Vec<Option<u32>>> = vec![vec![None; sides]; sides];
    for i in 0..sides {
        for j in 0..sides {
            new_grid[i][sides - j - 1] = Some(grid[i][j]);
        }
    }
    *grid = new_grid
        .into_iter()
        .map(|v| v.into_iter().map(|x| x.unwrap()).collect())
        .collect();
}

fn fix(
    mut grid: &mut Vec<Vec<u32>>,
    id1: (usize, usize),
    id2: (usize, usize),
    id3: (usize, usize),
    id_seach: u32,
) -> (usize, usize) {
    let sides = grid.len();
    let mut steps = 1;
    loop {
        let id1_grid = find(&grid, 1).unwrap();
        let offset_i = id1.0.checked_sub(id1_grid.0);
        let offset_j = id1.1.checked_sub(id1_grid.1);
        if let Some(offset_i) = offset_i
            && let Some(offset_j) = offset_j
            && let Some(id2_grid_i) = id2.0.checked_sub(offset_i)
            && id2_grid_i < sides
            && let Some(id2_grid_j) = id2.1.checked_sub(offset_j)
            && id2_grid_j < sides
            && grid[id2_grid_i][id2_grid_j] == 2
            && let Some(id3_grid_i) = id3.0.checked_sub(offset_i)
            && id3_grid_i < sides
            && let Some(id3_grid_j) = id3.1.checked_sub(offset_j)
            && id3_grid_j < sides
            && grid[id3_grid_i][id3_grid_j] == 3
        {
            let (i, j) = find(grid, id_seach).unwrap();
            return (i + offset_i, j + offset_j);
        } else {
            if steps % 4 == 0 {
                flip(&mut grid);
            } else {
                rotate(&mut grid);
            }
            steps += 1;
        }
    }
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in read_lines(&filename)? {
        let line = line?;
        match line.split('-').collect::<Vec<_>>()[..] {
            [connects_from, connects_to] => {
                let id_a: u32 = connects_from.parse()?;
                for id_b in connects_to.split(',').map(|x| x.parse::<u32>()) {
                    let id_b = id_b?;
                    for (x, y) in [(id_a, id_b), (id_b, id_a)] {
                        connections
                            .entry(x)
                            .and_modify(|e| {
                                e.insert(y);
                            })
                            .or_insert({
                                let mut set = HashSet::with_capacity(4);
                                set.insert(y);
                                set
                            });
                    }
                }
            }
            _ => panic!("Unexpected input string: {line}"),
        }
    }
    let (mut grid, center) = solve(&mut connections);
    println!("Dec 6, part 1: {center}");
    // let (i, j) = fix(&mut grid, (11, 20), (10, 22), (12, 20), 7);
    let (i, j) = fix(&mut grid, (47, 30), (29, 59), (56, 35), 2026);
    println!("Dec 6, part 2: {i},{j}");
    Ok(())
}
