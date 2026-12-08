use anyhow::{Result, bail};
use nalgebra::{DMatrix, DVector};
use std::{collections::HashMap, env, num::ParseIntError};
use utils::read_lines;

#[derive(Debug, Clone)]
enum Instruction {
    Position(i32, i32),
    Offset(String, i32, i32),
    Halfway(String, String),
}

impl Instruction {
    fn parse(s: &str) -> Result<(String, Self)> {
        match s.split_ascii_whitespace().collect::<Vec<_>>()[..] {
            [loc, "is", "at", coords] => {
                let res = coords
                    .split(',')
                    .map(|x| x.parse::<i32>())
                    .collect::<Result<Vec<_>, ParseIntError>>()?;
                if res.len() == 2 {
                    Ok((loc.to_string(), Instruction::Position(res[0], res[1])))
                } else {
                    bail!("Expected a coordinate of two values when parsing '{s}', got '{coords}'")
                }
            }
            [loc_a, "is", coords, "from", loc_b] => {
                let res = coords
                    .split(',')
                    .map(|x| x.parse::<i32>())
                    .collect::<Result<Vec<_>, ParseIntError>>()?;
                if res.len() == 2 {
                    Ok((
                        loc_a.to_string(),
                        Instruction::Offset(loc_b.to_string(), res[0], res[1]),
                    ))
                } else {
                    bail!("Expected a coordinate of two values when parsing '{s}', got '{coords}'")
                }
            }
            [loc_a, "is", "between", loc_b, "and", loc_c] => Ok((
                loc_a.to_string(),
                Instruction::Halfway(loc_b.to_string(), loc_c.to_string()),
            )),
            _ => bail!("Unexpected input: {s}"),
        }
    }
}

#[derive(Debug, Default)]
struct LinearSystem {
    variables: Vec<String>,
    equations: Vec<Vec<(i32, usize)>>,
    b: Vec<i32>,
}

impl LinearSystem {
    fn add(&mut self, lhs: &[(i32, String)], rhs: i32) {
        let mut equation = Vec::with_capacity(lhs.len());
        for (c, x) in lhs {
            let i = if let Some(i) = self
                .variables
                .iter()
                .enumerate()
                .find_map(|(i, y)| if x == y { Some(i) } else { None })
            {
                i
            } else {
                self.variables.push(x.to_string());
                self.variables.len() - 1
            };
            equation.push((*c, i));
        }
        self.equations.push(equation);
        self.b.push(rhs);
    }

    fn to_linear_system(&self) -> (DMatrix<i32>, DVector<i32>) {
        let mut mat = DMatrix::zeros(self.equations.len(), self.variables.len());
        for (i, equation) in self.equations.iter().enumerate() {
            for &(c, j) in equation {
                mat[(i, j)] = c;
            }
        }
        let b = DVector::from_iterator(self.b.len(), self.b.iter().cloned());
        (mat, b)
    }

    fn solve(&self) -> HashMap<String, f64> {
        let (mat, b) = self.to_linear_system();
        let decomp = mat.cast::<f64>().svd(true, true);
        let x = decomp.solve(&b.cast(), 1e-16).unwrap();
        let mut result = HashMap::with_capacity(x.len());
        for (v, x) in self.variables.iter().zip(x.iter()) {
            result.insert(v.to_string(), *x);
        }
        result
    }
}

fn resolve(locations: &mut HashMap<String, Instruction>, location: &str) -> (i32, i32) {
    let (i, j) = match locations.get(location).cloned() {
        Some(Instruction::Position(i, j)) => (i, j),
        Some(Instruction::Offset(loc, i, j)) => {
            let (k, l) = resolve(locations, &loc);
            (k + i, l + j)
        }
        Some(Instruction::Halfway(a, b)) => {
            let (a_i, a_j) = resolve(locations, &a);
            let (b_i, b_j) = resolve(locations, &b);
            ((a_i + b_i) / 2, (a_j + b_j) / 2)
        }
        None => panic!("Cannot lookup non-existing key '{location}'"),
    };
    locations.insert(location.to_string(), Instruction::Position(i, j));
    (i, j)
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut locations = HashMap::new();
    let mut system = LinearSystem::default();
    for line in read_lines(&filename)? {
        let line = line?;
        let (loc, ins) = Instruction::parse(&line)?;
        let equations = match &ins {
            Instruction::Position(i, j) => [
                (vec![(1, format!("{loc}_i"))], *i),
                (vec![(1, format!("{loc}_j"))], *j),
            ],
            Instruction::Offset(a, i, j) => [
                (vec![(1, format!("{loc}_i")), (-1, format!("{a}_i"))], *i),
                (vec![(1, format!("{loc}_j")), (-1, format!("{a}_j"))], *j),
            ],
            Instruction::Halfway(a, b) => [
                (
                    vec![
                        (2, format!("{loc}_i")),
                        (-1, format!("{a}_i")),
                        (-1, format!("{b}_i")),
                    ],
                    0,
                ),
                (
                    vec![
                        (2, format!("{loc}_j")),
                        (-1, format!("{a}_j")),
                        (-1, format!("{b}_j")),
                    ],
                    0,
                ),
            ],
        };
        for (lhs, rhs) in equations {
            system.add(&lhs, rhs);
        }
        locations.insert(loc, ins);
    }
    let (i, j) = resolve(&mut locations, "SHOVEL");
    println!("Dec 7, part 1: {i},{j}");

    let result = system.solve();
    let x_i = result.get("X_i").unwrap().clone().round() as i32;
    let x_j = result.get("X_j").unwrap().clone().round() as i32;
    println!("Dec 7, part 2: {x_i},{x_j}");
    Ok(())
}
