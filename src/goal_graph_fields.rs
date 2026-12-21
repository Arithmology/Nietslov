//! Compile finite graphs to vertex orders. Every edge is processed once.
//! Nets on the cut record connectivity, color equalities or pairs of
//! open ends. No choice in the completed interior is inspected again.
use super::{Answer, Base, Domain, Int, Measure, Meter, Predicate, Result, INVALID};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[path = "goal_cut.rs"]
mod cut;
#[path = "goal_matchings.rs"]
mod matchings;
#[path = "goal_seam.rs"]
mod seam;

pub(super) const EVENT: &str = "Event mass ";
const WIDTH: &str = "unsupported graph width";
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields, untagged)]
pub enum Graph {
    Rect {
        grid: [u16; 2],
        #[serde(default, skip_serializing_if = "Option::is_none")]
        absolute_steps: Option<Vec<[u16; 2]>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boundary: Option<Boundary>,
    },
    Simplex {
        compositions: Compositions,
        adjacency: Adjacency,
    },
    Pairs {
        vertices: u16,
        edges: Vec<[u16; 2]>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Compositions {
    pub parts: u8,
    pub total: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Adjacency {
    pub l1: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    pub clockwise_from: ([u16; 2], Side),
    pub repeat: Vec<u8>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    North,
    East,
    South,
    West,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub connected_sides: [Side; 2],
}

#[derive(Clone, Copy)]
enum Task {
    Forest,
    Proper(i64),
    Chains { span: bool, cycle: bool },
    Crossing,
    Matching([usize; 2]),
}
pub(super) struct Plan {
    edges: Vec<Vec<usize>>,
    legs: Vec<u8>,
    task: Task,
    width: usize,
    count: usize,
}

impl Plan {
    pub(super) fn probability(&self) -> bool {
        matches!(self.task, Task::Crossing)
    }
    pub(super) fn new(m: &Measure) -> Result<Option<Self>> {
        use Predicate::*;
        let c = m.constraints.iter().copied().collect::<BTreeSet<_>>();
        let is = |want: &[Predicate]| c.len() == want.len() && want.iter().all(|p| c.contains(p));
        if m.probability.is_some() && !matches!(m.domain, Domain::VertexSets(_)) {
            return Err(INVALID.into());
        }
        let mut transpose = false;
        let mut ends = None;
        let (graph, task) = match &m.domain {
            Domain::EdgeSets(g) if is(&[Acyclic]) => (g, Task::Forest),
            Domain::EdgeSets(g) if is(&[Acyclic, Degree(2)]) => (
                g,
                Task::Chains {
                    span: true,
                    cycle: false,
                },
            ),
            Domain::EdgeSets(g) if is(&[Connected, Degree(2)]) => (
                g,
                Task::Chains {
                    span: true,
                    cycle: true,
                },
            ),
            Domain::Paths(g) if c.len() == 2 && c.contains(&Simple) => {
                ends = Some(
                    c.iter()
                        .find_map(|p| if let Endpoints(e) = p { Some(*e) } else { None })
                        .ok_or(INVALID)?,
                );
                (
                    g,
                    Task::Chains {
                        span: false,
                        cycle: false,
                    },
                )
            }
            Domain::VertexSets(
                g @ Graph::Rect {
                    absolute_steps: None,
                    ..
                },
            ) if c.is_empty() => {
                use Side::*;
                transpose = match m.probability.as_ref().ok_or(INVALID)?.connected_sides {
                    [North, South] | [South, North] => false,
                    [East, West] | [West, East] => true,
                    _ => return Err(INVALID.into()),
                };
                (g, Task::Crossing)
            }
            Domain::Orientations(Base::Graph(g)) if is(&[Acyclic]) => (g, Task::Proper(-1)),
            Domain::Colorings { graph, colors } if is(&[Proper]) => {
                (graph, Task::Proper((*colors).into()))
            }
            Domain::Tilings {
                r#box: [a, b],
                tiles,
                permutations: true,
            } if c.is_empty() && m.quotient.is_empty() && *a > 0 && *b > 0 => {
                let mut types = BTreeSet::new();
                for tile in tiles {
                    let mut t = *tile;
                    t.sort();
                    types.insert(t);
                }
                if types != BTreeSet::from([[1, 1], [1, 2]]) {
                    return Err(INVALID.into());
                }
                let shape = [(*a.min(b)).into(), (*a.max(b)).into()];
                return Ok(Some(Self {
                    edges: vec![],
                    legs: vec![],
                    task: Task::Matching(shape),
                    width: shape[0],
                    count: 0,
                }));
            }
            Domain::Families(_)
            | Domain::Functions { .. }
            | Domain::Orientations(Base::Subsets { .. }) => return Ok(None),
            _ => return Err(INVALID.into()),
        };
        if !m.quotient.is_empty() {
            return Err(INVALID.into());
        }
        let (rows, cols, boundary) = match graph {
            Graph::Rect {
                grid: [a, b],
                boundary,
                ..
            } => {
                if boundary.is_some()
                    && !matches!(
                        task,
                        Task::Chains {
                            span: true,
                            cycle: false
                        }
                    )
                {
                    return Err(INVALID.into());
                }
                if transpose {
                    (*b as usize, *a as usize, boundary.as_ref())
                } else {
                    (*a as usize, *b as usize, boundary.as_ref())
                }
            }
            Graph::Pairs { vertices, .. } => (1, *vertices as usize, None),
            Graph::Simplex {
                compositions: Compositions { parts: 3, total },
                adjacency: Adjacency { l1: 2 },
            } => {
                let n = *total as usize + 1;
                (1, n * (n + 1) / 2, None)
            }
            _ => return Err(INVALID.into()),
        };
        let n = rows * cols;
        if n == 0 || n > u16::MAX as usize {
            return Err("graph order out of range".into());
        }
        let mut plan = Self {
            edges: vec![vec![]; n],
            legs: vec![0; n],
            task,
            width: 0,
            count: 0,
        };
        // Index the short dimension first. Boundary data and endpoints
        // stay in the declared coordinate system. Site crossing already
        // fixed its scan direction by the two requested sides.
        let flip =
            matches!(graph, Graph::Rect { .. }) && !matches!(task, Task::Crossing) && cols > rows;
        let order = |i: usize| if flip { i % cols * rows + i / cols } else { i };
        let mut edge = |i: usize, j: usize| -> Result<()> {
            if i >= n || j >= n || i == j {
                return Err("invalid edge".into());
            }
            let (i, j) = (order(i), order(j));
            let (u, v) = (i.min(j), i.max(j));
            if v - u >= cut::SLOTS {
                return Err(WIDTH.into());
            }
            if !plan.edges[u].contains(&v) {
                plan.edges[u].push(v);
                plan.edges[v].push(u);
                plan.width = plan.width.max(v - u);
                plan.count += 1;
            }
            Ok(())
        };
        match graph {
            Graph::Pairs { edges, .. } => {
                for &[u, v] in edges {
                    if u == 0 || v == 0 {
                        return Err("expected one-based vertex".into());
                    }
                    edge((u - 1).into(), (v - 1).into())?;
                }
            }
            Graph::Simplex { compositions, .. } => {
                // Consecutive rows partition triples by the first coordinate.
                let mut base = 0;
                for len in 1..=usize::from(compositions.total) + 1 {
                    for col in 0..len {
                        if col > 0 {
                            edge(base + col, base + col - 1)?;
                        }
                        if base + len < n {
                            edge(base + col, base + col + len)?;
                            edge(base + col, base + col + len + 1)?;
                        }
                    }
                    base += len;
                }
            }
            Graph::Rect { absolute_steps, .. } => {
                let steps = absolute_steps.as_deref().unwrap_or(&[[1, 0], [0, 1]]);
                for [r, c] in steps.iter().copied().collect::<BTreeSet<_>>() {
                    let (r, c) = (r as usize, c as usize);
                    if r + c == 0 {
                        return Err(INVALID.into());
                    }
                    if r >= rows || c >= cols {
                        continue;
                    }
                    for i in 0..rows - r {
                        for j in 0..cols - c {
                            let u = i * cols + j;
                            edge(u, u + r * cols + c)?;
                            if r * c != 0 {
                                edge(u + c, u + r * cols)?;
                            }
                        }
                    }
                }
            }
        }
        for adj in &mut plan.edges {
            adj.sort_unstable();
        }
        if matches!(task, Task::Crossing) {
            plan.width = cols;
            if cols >= cut::SLOTS {
                return Err(WIDTH.into());
            }
        }
        let id = |[i, j]: [u16; 2]| {
            let (i, j) = (i as usize, j as usize);
            if i == 0 || j == 0 || i > rows || j > cols {
                Err("point outside grid")
            } else {
                Ok((i - 1) * cols + j - 1)
            }
        };
        if let Some([a, b]) = ends {
            if a == b || matches!(graph, Graph::Simplex { .. }) {
                return Err(INVALID.into());
            }
            plan.legs[order(id(a)?)] = 1;
            plan.legs[order(id(b)?)] = 1;
        }
        if let Some(b) = boundary {
            use Side::*;
            let cycle = (0..cols)
                .map(|j| (j, North))
                .chain((0..rows).map(|i| (i * cols + cols - 1, East)))
                .chain((0..cols).rev().map(|j| ((rows - 1) * cols + j, South)))
                .chain((0..rows).rev().map(|i| (i * cols, West)))
                .collect::<Vec<_>>();
            let first = (id(b.clockwise_from.0)?, b.clockwise_from.1);
            let start = cycle
                .iter()
                .position(|&x| x == first)
                .ok_or("not a boundary half-edge")?;
            if b.repeat.is_empty() || b.repeat.iter().any(|&v| v > 1) {
                return Err(INVALID.into());
            }
            for j in 0..cycle.len() {
                plan.legs[order(cycle[(start + j) % cycle.len()].0)] +=
                    b.repeat[j % b.repeat.len()];
            }
        }
        Ok(Some(plan))
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Answer> {
        m.spend(1)?;
        if let Task::Matching(shape) = self.task {
            let value = matchings::total(shape, m)?;
            return Ok(Answer::Count {
                count: value.to_string(),
            });
        }
        let n = self.edges.len();
        if matches!(self.task, Task::Chains { cycle: true, .. }) {
            if let Some(split) = seam::Split::find(self) {
                return Ok(Answer::Count {
                    count: split.count(m)?.to_string(),
                });
            }
        }
        let bits = match self.task {
            Task::Crossing => n,
            Task::Proper(q) if q >= 0 => n * (64 - (q.max(1) - 1).leading_zeros() as usize),
            _ => self.count,
        };
        let count = cut::total(self, bits, m)?;
        if self.probability() {
            Ok(Answer::Value {
                value: crate::Rational::new(count, Int::from(1) << n).to_string(),
            })
        } else {
            Ok(Answer::Count {
                count: count.to_string(),
            })
        }
    }
}
