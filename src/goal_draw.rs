//! Count bijections preserving equal-sum blocks. A cover of the variables
//! forces the common total and induces an unordered partition of the draw.
//! A second orthogonal cover and up to two transversals constrain the
//! incidence pattern, independently of variable names and declaration order.
use super::{model, values, Answer, Goal, IndexTrial, Problem, Result, Trial, BAD, LIMIT};
#[path = "goal_draw_partitions.rs"]
mod partitions;
#[path = "goal_draw_proof.rs"]
mod proof;
pub use proof::{partition_proof, partition_proof_with_resources, PartitionProof, PartitionScope};
#[path = "goal_draw_reduction.rs"]
mod reduction;
use crate::goal::ResourceUsage;
use partitions::Catalog;
pub use reduction::{draw_reduction, DrawReduction};

const MAX_POINTS: usize = 25;
const WIDTH: usize = 5;
const EXHAUSTED: &str = "budget exhausted";

type Set = u32;
fn points(mut mask: Set) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros();
        mask &= mask - 1;
        Some(i as usize)
    })
}
fn factorial(n: usize) -> u128 {
    (1..=n as u128).product()
}

pub(in crate::goal) struct Draw {
    xs: Vec<i32>,
    blocks: Vec<Set>,
    width: usize,
    shape: Shape,
}
#[derive(Clone, Copy)]
enum Shape {
    OneCover,
    Crossed,
    Single,
    Pair(Cycles),
}

fn group(blocks: &[Set], b: Set) -> Vec<Set> {
    blocks
        .iter()
        .copied()
        .filter(|&s| s == b || s & b == 0)
        .collect()
}

// Disjoint blocks in either complete cover are a connected component
// of the disjointness graph. Every transversal meets every cover block.
fn classify(blocks: &[Set], n: usize, k: usize) -> Result<Shape> {
    let m = n / k;
    if n % k != 0 || m < 2 {
        return Err(BAD.into());
    }
    let mut covers = vec![];
    let mut extra = vec![];
    for &b in blocks {
        let group = group(blocks, b);
        if group.len() == m && group.iter().fold(0, |t, s| t | s).count_ones() as usize == n {
            if group[0] == b {
                covers.push(group)
            }
        } else {
            extra.push(b)
        }
    }
    if covers.len() == 1 && blocks.len() == m {
        return Ok(Shape::OneCover);
    }
    if m != k || covers.len() != 2 || blocks.len() != 2 * k + extra.len() || extra.len() > 2 {
        return Err(BAD.into());
    }
    let orthogonal = |a: &[Set], b: &[Set]| {
        a.iter()
            .all(|x| b.iter().all(|y| (x & y).is_power_of_two()))
    };
    if !orthogonal(&covers[0], &covers[1]) || !covers.iter().all(|a| orthogonal(a, &extra)) {
        return Err(BAD.into());
    }
    Ok(match extra.as_slice() {
        [] => Shape::Crossed,
        [_] => Shape::Single,
        [x, y] => Shape::Pair(cycles(&covers[0], &covers[1], *x, *y)),
        _ => return Err(BAD.into()),
    })
}

pub(super) fn read(body: &str) -> Result<Problem> {
    let mut clauses = body.split(';').map(str::trim);
    let (ids, domain) = clauses
        .next()
        .and_then(|s| s.strip_prefix("draw "))
        .and_then(|s| s.split_once(" from "))
        .ok_or(BAD)?;
    let xs = values(domain.trim())?;
    if xs.len() > MAX_POINTS {
        return Err(LIMIT.into());
    }
    let mut names = vec![];
    for raw in ids.split(',') {
        let id = model::name(raw)?;
        if names.contains(&id) {
            return Err(BAD.into());
        }
        names.push(id);
    }
    if names.len() != xs.len() {
        return Err(BAD.into());
    }
    if clauses.next_back() != Some("count") {
        return Err(BAD.into());
    }
    let sum = |s: &str| -> Result<Set> {
        let mut mask = 0;
        for term in s.split('+') {
            let i = names.iter().position(|v| *v == term.trim()).ok_or(BAD)?;
            if mask & (1 << i) != 0 {
                return Err(BAD.into());
            }
            mask |= 1 << i;
        }
        Ok(mask)
    };
    let mut clauses = clauses.peekable();
    let binding = if let Some(def) = clauses.peek().and_then(|s| s.strip_prefix("let ")) {
        let (key, first) = def.split_once('=').ok_or(BAD)?;
        let key = model::name(key)?;
        if names.contains(&key) {
            return Err(BAD.into());
        }
        clauses.next();
        Some((key, sum(first)?))
    } else {
        None
    };
    // Equalities form an undirected graph on sums. A single common
    // total is equivalent to the supplied equations only if connected.
    let mut blocks = binding.map(|(_, set)| set).into_iter().collect::<Vec<_>>();
    let mut component = vec![0; blocks.len()];
    let mut width = blocks.first().map_or(0, |set| set.count_ones() as usize);
    for filter in clauses {
        for atom in filter.strip_prefix("where ").ok_or(BAD)?.split('&') {
            let (a, b) = atom.split_once('=').ok_or(BAD)?;
            let mut ids = [0; 2];
            for (id, text) in ids.iter_mut().zip([a.trim(), b.trim()]) {
                let set = match binding {
                    Some((key, value)) if text == key => value,
                    _ => sum(text)?,
                };
                if blocks.is_empty() {
                    width = set.count_ones() as usize;
                }
                if !(2..=WIDTH).contains(&width) || set.count_ones() as usize != width {
                    return Err(BAD.into());
                }
                *id = blocks.iter().position(|&s| s == set).unwrap_or_else(|| {
                    let i = blocks.len();
                    blocks.push(set);
                    component.push(i);
                    i
                });
            }
            let [x, y] = ids.map(|i| component[i]);
            if x != y {
                for c in &mut component {
                    if *c == y {
                        *c = x;
                    }
                }
            }
        }
    }
    if blocks.is_empty() || component.iter().any(|&v| v != component[0]) {
        return Err(BAD.into());
    }
    let shape = classify(&blocks, names.len(), width)?;
    let mut p = Problem::observation(
        Goal::Measure,
        names.into_iter().map(str::to_string).collect(),
    );
    p.space = Some(super::Plan::Draw(Draw {
        xs,
        blocks,
        width,
        shape,
    }));
    Ok(p)
}

// Each transversal is a bijection from the first cover to the second.
// Their relative permutation is determined up to conjugacy by its cycles.
type Cycles = [u8; WIDTH];
fn cycles(rows: &[Set], cols: &[Set], x: Set, y: Set) -> Cycles {
    let mut row = [0u8; MAX_POINTS];
    for (i, &r) in rows.iter().enumerate() {
        for v in points(r) {
            row[v] = i as u8;
        }
    }
    relative(&row, cols, x, y)
}
#[inline]
fn relative(row: &[u8; MAX_POINTS], cols: &[Set], x: Set, y: Set) -> Cycles {
    let mut perm = [0; WIDTH];
    for &c in cols {
        perm[row[(c & x).trailing_zeros() as usize] as usize] =
            row[(c & y).trailing_zeros() as usize];
    }
    let mut result = [0; WIDTH];
    for i in 0..cols.len() {
        let mut j = i;
        let mut len = 0;
        while perm[j] != u8::MAX {
            let next = std::mem::replace(&mut perm[j], u8::MAX);
            len += 1;
            j = next as usize;
        }
        if len > 0 {
            result[len - 1] += 1;
        }
    }
    result
}
impl Shape {
    // With no transversals the two covers can be labeled independently.
    // The first fixes one labeling. A second leaves the centralizer of
    // the relative permutation (cycle rotations and equal-length swaps).
    fn labels(self, m: usize, k: usize) -> u128 {
        match self {
            Self::OneCover => factorial(m) * factorial(k).pow(m as u32),
            Self::Crossed => factorial(k).pow(2),
            Self::Single => factorial(k),
            Self::Pair(c) => c
                .iter()
                .enumerate()
                .map(|(i, &t)| factorial(t as usize) * (i as u128 + 1).pow(t.into()))
                .product(),
        }
    }
}

fn charge(left: &mut usize, n: usize) -> Result<()> {
    if *left < n {
        *left = 0;
        return Err(EXHAUSTED.into());
    }
    *left -= n;
    Ok(())
}
impl Draw {
    fn target(&self) -> Option<i64> {
        let m = (self.xs.len() / self.width) as i64;
        let total = self.xs.iter().map(|&x| i64::from(x)).sum::<i64>();
        (total % m == 0).then_some(total / m)
    }
    fn groups(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Vec<Set>> {
        let n = self.xs.len();
        charge(left, 1)?;
        let Some(target) = self.target() else {
            return Ok(vec![]);
        };
        let mut masks = Vec::new();
        // Advance through fixed-cardinality subsets in increasing mask order.
        let mut s: Set = (1 << self.width) - 1;
        while s < 1 << n {
            charge(left, 1)?;
            if points(s).map(|p| i64::from(self.xs[p])).sum::<i64>() == target {
                usage.table((masks.len() + 1) * size_of::<Set>())?;
                masks.push(s);
            }
            let low = s & s.wrapping_neg();
            let next = s + low;
            s = next | (((s ^ next) >> 2) / low);
        }
        Ok(masks)
    }
    pub(super) fn solve(
        &self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let n = self.xs.len();
        let m = n / self.width;
        let start = *left;
        // A draw of equal values has n! distinct orderings of positions.
        // Every intermediate count is bounded by 25!, which fits in u128.
        let (parameters, count) = if self.xs.iter().all(|v| *v == self.xs[0]) {
            charge(left, 1)?;
            (None, factorial(n))
        } else {
            let sets = self.groups(left, usage)?;
            let ways = if sets.is_empty() {
                0
            } else {
                Catalog::new(self, &sets, left, usage)?.count(left, usage)?
            };
            (Some(sets.len()), ways * self.shape.labels(m, self.width))
        };
        let count = count.to_string();
        trace.push(Trial {
            depth: 0,
            equations: self.blocks.len() - 1,
            coordinates: n,
            parameters,
            index: Some(IndexTrial {
                bounds: vec![n as u32 - 1; n],
                states: start - *left,
                count: Some(count.clone()),
            }),
        });
        Ok(Answer::Count { count })
    }
    pub(in crate::goal) fn check_export(&self) -> Result<()> {
        if self.xs.len() > 9 {
            return Err("Lean draw limit".into());
        }
        Ok(())
    }

    // Direct positional enumeration, without using the partition index,
    // a symmetry multiplier or any native subtotal. The disjoint cover
    // implies that each block sum times the number of blocks is the total.
    pub(super) fn proof(&self, a: &Answer) -> Result<String> {
        let Answer::Count { count } = a else {
            return Err(BAD.into());
        };
        let n = self.xs.len();
        self.check_export()?;
        let mut source = crate::goal::projection::HEADER.to_string();
        let total = self
            .xs
            .iter()
            .map(|x| format!("({x}:Int)"))
            .collect::<Vec<_>>()
            .join(" + ");
        source += &format!("def total : Int := {total}\n");
        let live = |d: usize| {
            let below: Set = (1u32 << d) - 1;
            self.blocks
                .iter()
                .filter(|&&b| b & !below != 0)
                .fold(0, |t, &b| t | b)
                & below
        };
        for d in (0..n).rev() {
            let params = points(live(d))
                .map(|i| format!(" (v{i} : Int)"))
                .collect::<String>();
            let args = points(live(d + 1))
                .map(|i| format!(" v{i}"))
                .collect::<String>();
            let mut next = if d + 1 == n {
                "1".into()
            } else {
                format!("ways{} rest{args}", d + 1)
            };
            for &b in &self.blocks {
                if b.ilog2() as usize == d {
                    let sum = points(b)
                        .map(|i| format!("v{i}"))
                        .collect::<Vec<_>>()
                        .join(" + ");
                    next = format!(
                        "(if ({sum}) * {} = total then {next} else 0)",
                        n / self.width
                    );
                }
            }
            let rest = if d + 1 == n { "_rest" } else { "rest" };
            let terms = self
                .xs
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let bit = 1 << i;
                    format!("(if used / {bit} % 2 = 0 then branch ({x}) (used + {bit}) else 0)")
                })
                .collect::<Vec<_>>()
                .join(" +\n    ");
            source += &format!(
                "def ways{d} (used : Nat){params} : Nat :=\n  let branch := fun (v{d}:Int) ({rest}:Nat) => {next}\n  {terms}\n"
            );
        }
        source += &format!(
            "theorem certified : ways0 0 = {count} := by decide +kernel\n#print axioms certified\n"
        );
        Ok(source)
    }
}
