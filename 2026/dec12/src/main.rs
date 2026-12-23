use anyhow::{Result, anyhow, bail};
use std::{collections::HashMap, env};
use utils::{
    path_finding::{Navigate, NavigateMut, a_star_mut, dijkstra},
    read_lines,
};

#[derive(Debug, Clone)]
struct Grid<T> {
    data: Vec<T>,
    cols: usize,
}

impl<T> Default for Grid<T> {
    fn default() -> Self {
        Self {
            data: Default::default(),
            cols: 0,
        }
    }
}

impl<T> Grid<T> {
    fn add_row<I>(&mut self, items: I) -> Result<()>
    where
        I: IntoIterator<Item = T>,
    {
        if self.cols == 0 {
            self.data.extend(items);
            self.cols = self.data.len();
            Ok(())
        } else {
            let expected_items = self.data.len() + self.cols;
            self.data.extend(items);
            if self.data.len() == expected_items {
                Ok(())
            } else {
                self.data.truncate(expected_items - self.cols);
                bail!(
                    "Cannot insert a row with unexpected size (expects {} elements)",
                    self.cols
                )
            }
        }
    }

    fn add_row_if_all_ok<I, E>(&mut self, items: I) -> Result<()>
    where
        I: IntoIterator<Item = Result<T, E>>,
        E: Into<anyhow::Error>,
    {
        let v = items
            .into_iter()
            .collect::<std::result::Result<Vec<T>, E>>()
            .map_err(Into::into)?;
        self.add_row(v)
    }

    fn rows(&self) -> usize {
        if self.cols == 0 {
            0
        } else {
            self.data.len() / self.cols
        }
    }

    fn cols(&self) -> usize {
        self.cols
    }

    fn get(&self, i: usize, j: usize) -> Option<&T> {
        match (i, j) {
            (i, j) if j < self.cols() && i < self.rows() => self.data.get(i * self.cols + j),
            _ => None,
        }
    }

    fn get_relative(
        &self,
        i: usize,
        j: usize,
        i_offset: isize,
        j_offset: isize,
    ) -> Option<((usize, usize), &T)> {
        let k = i.checked_add_signed(i_offset)?;
        let l = j.checked_add_signed(j_offset)?;
        self.get(k, l).map(|v| ((k, l), v))
    }
}

#[derive(Debug, Clone, Default)]
struct ParsedRoom {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<bool>,
}

impl ParsedRoom {
    fn new(name: char) -> Self {
        Self {
            name,
            ..Default::default()
        }
    }
}

// struct Room {
//     recursive: RecursiveRoom,
//     mundane: MundaneRoom,
// }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Top => Direction::Bottom,
            Direction::Right => Direction::Left,
            Direction::Bottom => Direction::Top,
            Direction::Left => Direction::Right,
        }
    }

    // fn as_offset(&self) -> (isize, isize) {
    //     match self {
    //         Direction::Top => (-1, 0),
    //         Direction::Right => (0, 1),
    //         Direction::Bottom => (1, 0),
    //         Direction::Left => (0, -1),
    //     }
    // }

    fn from_offset(offset: (isize, isize)) -> Self {
        match offset {
            (-1, 0) => Direction::Top,
            (0, 1) => Direction::Right,
            (1, 0) => Direction::Bottom,
            (0, -1) => Direction::Left,
            _ => panic!(),
        }
    }
}

// struct MundaneRoom {
//     distances: HashMap<Direction, HashMap<Direction, u64>>,
// }

// impl From<&Grid<bool>> for MundaneRoom {
//     fn from(grid: &Grid<bool>) -> Self {
//         let mundane_grid = MundaneRoomGrid { grid };
//         let rows = grid.rows();
//         assert_eq!(grid.rows(), grid.cols());
//         assert_eq!(grid.rows() % 2, 1);
//         let mid = grid.rows() / 2;
//         [Direction::Top, Direction::Right, Direction::Bottom, Direction::Left].into_iter().map(|d|  {
//             let (di, dj) = d.as_offset();
//             (d, (mid.strict_add_signed(mid as isize * di - (if di > 0 {1} else {0})), mid.strict_add_signed(mid as isize * dj - (if dj > 0 {1} else {0})) ))
//         }).map(|(d, start) | {
//             let res = dijkstra(&mundane_grid, start).retain(|&(i, j),_| {
//                 let coord = (i as isize - mid as isize) / (mid as isize)
//             });
//         })

//     }
// }

// struct MundaneRoomGrid<'a> {
//     grid: &'a Grid<bool>,
// }

// impl<'a> Navigate<(usize, usize)> for MundaneRoomGrid<'a> {
//     fn neighbors(&self, position: &(usize, usize)) -> impl Iterator<Item = ((usize, usize), u64)> {
//         [(-1, 0), (0, 1), (1, 0), (0, -1)]
//             .into_iter()
//             .map(|(di, dj)| {
//                 (
//                     *position,
//                     self.grid.get_relative(position.0, position.1, di, dj),
//                 )
//             })
//             .flat_map(|(p, x)| match x {
//                 Some(&x) if x => Some((p, 1)),
//                 _ => None,
//             })
//     }
// }

// struct RecursiveRoom {
//     grid: Grid<char>,
// }

// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// struct Position {
//     i: usize,
//     j: usize,
// }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Position {
    Recursive {
        i: usize,
        j: usize,
        direction: Direction,
    },
    Mundane {
        i: usize,
        j: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct RecursivePosition {
    room: char,
    level: u32,
    position: Position,
}

// impl<const N: usize> Navigate<RoomPosition<N>> for MundaneRoom {
//     fn neighbors(&self, position: &RoomPosition<N>) -> impl Iterator<Item = (RoomPosition<N>, u64)> {
//         match position {
//             RoomPosition::Start => todo!(),
//             RoomPosition::Interior { level, i, j } => todo!(),
//             RoomPosition::End => todo!(),
//         }
//     }
// }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RoomCostCacheKey {
    room: char,
    level: u32,
    from: Position,
    to: Position,
}

#[derive(Debug, Clone)]
struct RecurviceRooms {
    rooms: HashMap<char, ParsedRoom>,
    cache: HashMap<RoomCostCacheKey, u64>,
}

impl NavigateMut<RecursivePosition> for RecurviceRooms {
    fn neighbors_mut(
        &mut self,
        &RecursivePosition {
            room,
            level,
            position,
        }: &RecursivePosition,
    ) -> impl Iterator<Item = (RecursivePosition, u64)> {
        let mut costs = Vec::new();
        match position {
            Position::Mundane { i, j } => {
                let grid = &self.rooms.get(&room).unwrap().mundane;
                costs.extend(
                    [(-1, 0), (0, 1), (1, 0), (0, -1)]
                        .into_iter()
                        .filter_map(|(di, dj)| grid.get_relative(i, j, di, dj))
                        .filter_map(|((i, j), &x)| {
                            if x {
                                Some((
                                    RecursivePosition {
                                        room,
                                        level,
                                        position: Position::Mundane { i, j },
                                    },
                                    1,
                                ))
                            } else {
                                None
                            }
                        }),
                );
            }
            Position::Recursive { i, j, direction } => {
                let grid = &self.rooms.get(&room).unwrap().recursive;
                let paths: Vec<_> = [(-1, 0), (0, 1), (1, 0), (0, -1)]
                    .into_iter()
                    .filter_map(|(di, dj)| {
                        let ((i, j), &adj) = grid.get_relative(i, j, di, dj)?;
                        let dir = Direction::from_offset((di, dj));
                        if dir != direction.opposite() {
                            Some(((i, j), dir, adj))
                        } else {
                            None
                        }
                    })
                    .collect();

                let size = grid.cols();
                let mid = size / 2;
                let inner_room = *grid.get(i, j).unwrap();
                let start = match level {
                    0 => RecursivePosition {
                        room: inner_room,
                        level: 0,
                        position: Position::Mundane { i, j },
                    },
                    1 => RecursivePosition {
                        room: inner_room,
                        level: 0,
                        position: match direction {
                            Direction::Top => Position::Mundane { i: 0, j: mid },
                            Direction::Right => Position::Mundane {
                                i: mid,
                                j: size - 1,
                            },
                            Direction::Bottom => Position::Mundane {
                                i: size - 1,
                                j: mid,
                            },
                            Direction::Left => Position::Mundane { i: mid, j: 0 },
                        },
                    },
                    l => RecursivePosition {
                        room: inner_room,
                        level: l - 1,
                        position: match direction {
                            Direction::Top => Position::Recursive {
                                i: 0,
                                j: mid,
                                direction,
                            },
                            Direction::Right => Position::Recursive {
                                i: mid,
                                j: size - 1,
                                direction,
                            },
                            Direction::Bottom => Position::Recursive {
                                i: size - 1,
                                j: mid,
                                direction,
                            },
                            Direction::Left => Position::Recursive {
                                i: mid,
                                j: 0,
                                direction,
                            },
                        },
                    },
                };

                for ((i, j), dir, c) in paths {
                    let end = RecursivePosition {
                        room: start.room,
                        level: start.level,
                        position: match start.level {
                            0 => match dir {
                                Direction::Top => Position::Mundane { i: 0, j: mid },
                                Direction::Right => Position::Mundane {
                                    i: mid,
                                    j: size - 1,
                                },
                                Direction::Bottom => Position::Mundane {
                                    i: size - 1,
                                    j: mid,
                                },
                                Direction::Left => Position::Mundane { i: mid, j: 0 },
                            },
                            _ => match dir {
                                Direction::Top => Position::Recursive {
                                    i: 0,
                                    j: mid,
                                    direction: dir.opposite(),
                                },
                                Direction::Right => Position::Recursive {
                                    i: mid,
                                    j: size - 1,
                                    direction: dir.opposite(),
                                },
                                Direction::Bottom => Position::Recursive {
                                    i: size - 1,
                                    j: mid,
                                    direction: dir.opposite(),
                                },
                                Direction::Left => Position::Recursive {
                                    i: mid,
                                    j: 0,
                                    direction: dir.opposite(),
                                },
                            },
                        },
                    };

                    let cost = a_star_mut(
                        &mut *self,
                        start,
                        |_, &x| x == end,
                        |_, x| {
                            let d1 = match (x.position, end.position) {
                                (
                                    Position::Recursive { i, j, direction: _ },
                                    Position::Recursive {
                                        i: k,
                                        j: l,
                                        direction: _,
                                    },
                                )
                                | (Position::Mundane { i, j }, Position::Mundane { i: k, j: l }) => {
                                    i.abs_diff(k) + j.abs_diff(l)
                                }
                                _ => panic!(),
                            };
                            (d1 * size.pow(start.level)) as u64
                        },
                    ).get(&end).cloned();
                    if let Some(cost) = cost {
                        costs.push((
                            RecursivePosition {
                                room: c,
                                level,
                                position: Position::Recursive { i, j, direction: dir }
                            },
                            cost + 1
                        ));
                    }
                }
            }
        }
        costs.into_iter()
    }
}

impl RecurviceRooms {
    fn new<I>(rooms: I) -> Self
    where
        I: IntoIterator<Item = ParsedRoom>,
    {
        Self {
            rooms: rooms.into_iter().map(|r| (r.name, r)).collect(),
            cache: HashMap::new(),
        }
    }

    fn cost(
        &mut self,
        RoomCostCacheKey {
            room,
            level,
            from,
            to,
        }: RoomCostCacheKey,
    ) -> u64 {
        todo!()
    }
}

fn parse(input: &str, rooms: &mut Vec<ParsedRoom>, parsing_recursive: &mut bool) -> Result<()> {
    let split: Vec<_> = input.split_ascii_whitespace().collect();
    match split[..] {
        ["Room", room] => {
            let name = room.chars().nth(1).ok_or(anyhow!("Expected room name"))?;
            let room = ParsedRoom::new(name);
            rooms.push(room);
        }
        [] => {
            if rooms.last().unwrap().recursive.rows() == 0 {
                *parsing_recursive = true;
            } else {
                *parsing_recursive = false;
            }
        }
        _ => {
            if *parsing_recursive {
                rooms.last_mut().unwrap().recursive.add_row(input.chars())?;
            } else {
                rooms
                    .last_mut()
                    .unwrap()
                    .mundane
                    .add_row_if_all_ok(input.chars().map(|c| match c {
                        '#' => Ok(false),
                        '.' => Ok(true),
                        _ => bail!(""),
                    }))?;
            }
        }
    };
    Ok(())
}

fn main() -> Result<()> {
    let filename = env::args().nth(1).expect("Filename should be set");
    let mut rooms = vec![];
    {
        let mut parsing_recursive = false;
        for line in read_lines(&filename)? {
            let line = line?;
            parse(&line, &mut rooms, &mut parsing_recursive)?;
        }
    }
    for r in &rooms {
        println!("{r:?}");
    }

    println!("Dec 12, part 1: ");

    Ok(())
}
