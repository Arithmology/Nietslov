//! One-sided consequences of a factored model. An upper or lower bound
//! alone never supplies a witness or an exact answer.
use super::{Domain, Graph, Id, Node};
use crate::{
    goal::{input, Goal},
    Nat, Result,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const SCHEMA: &str = "nietslov/bound/v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    pub schema: String,
    pub problem: String,
    pub direction: Direction,
    pub value: String,
    pub steps: Vec<Step>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Lower,
    Upper,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "rule", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    OrderedDifferences,
    SumWindow { width: usize },
    Parity,
    NonnegativePowers,
    Border,
    Hadamard,
    MaximumFace { row: usize },
    PermutationOrbits,
}

impl Bound {
    /// Check only the specified mathematical deductions, without running the
    /// search for a good window, coordinate, or ordering.
    pub fn verify(&self, work: usize) -> Result<bool> {
        if self.schema != SCHEMA {
            return Ok(false);
        }
        let Ok(p) = input::parse(&self.problem) else {
            return Ok(false);
        };
        let Some(input::Space::Factored(g)) = p.space else {
            return Ok(false);
        };
        let mut left = work;
        Ok(g.conclusion(p.task, &self.steps, &mut left)?
            .is_some_and(|(direction, value)| {
                direction == self.direction && value.to_string() == self.value
            }))
    }
}
fn spend(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or("budget exhausted")?;
    Ok(())
}
fn triangle(k: usize) -> usize {
    k * (k + 1) / 2
}

impl Graph {
    pub(in crate::goal) fn consequence(
        &self,
        problem: &str,
        goal: Goal,
        left: &mut usize,
    ) -> Option<Bound> {
        use Step::*;
        let n = self.domains.len();
        let mut best = None;
        let mut offer = |steps: Vec<Step>| {
            let Ok(c) = self.conclusion(goal, &steps, left) else {
                return false;
            };
            if let Some((dir, value)) = c {
                if best.as_ref().is_none_or(|(_, b, _): &(_, Nat, _)| {
                    if dir == Direction::Lower {
                        value > *b
                    } else {
                        value < *b
                    }
                }) {
                    best = Some((dir, value, steps));
                }
            }
            true
        };
        match goal {
            Goal::Minimum if !self.distinct.is_empty() => {
                for width in 1..n {
                    if !offer(vec![OrderedDifferences, SumWindow { width }]) {
                        break;
                    }
                }
            }
            Goal::Minimum if self.domains.iter().all(|d| matches!(d, Domain::Finite(_))) => {
                offer(vec![Parity, NonnegativePowers]);
            }
            Goal::Maximum if matches!(self.nodes[self.target], Node::Det(_)) => {
                offer(vec![Hadamard]);
                offer(vec![Border, Hadamard]);
            }
            Goal::Count => {
                for (row, &(a, op, b)) in self.rows.iter().enumerate() {
                    if op == "="
                        && [a, b]
                            .iter()
                            .any(|&i| matches!(self.nodes[i], Node::Binary('>', _, _)))
                        && (!offer(vec![MaximumFace { row }])
                            || !offer(vec![MaximumFace { row }, PermutationOrbits]))
                    {
                        break;
                    }
                }
            }
            _ => {}
        }
        best.map(|(direction, v, steps)| Bound {
            schema: SCHEMA.into(),
            problem: problem.to_owned(),
            direction,
            value: v.to_string(),
            steps,
        })
    }

    fn conclusion(
        &self,
        goal: Goal,
        steps: &[Step],
        left: &mut usize,
    ) -> Result<Option<(Direction, Nat)>> {
        use Direction::*;
        use Step::*;
        let n = self.domains.len();
        spend(left, self.nodes.len())?;
        let result = match (goal, steps) {
            (Goal::Minimum, [OrderedDifferences, SumWindow { width }])
                if *width > 0 && *width < n =>
            {
                self.window(*width).map(|v| (Lower, Nat::from(v)))
            }
            (Goal::Minimum, [Parity, NonnegativePowers]) => self.parity().map(|v| (Lower, v)),
            (Goal::Maximum, [Hadamard] | [Border, Hadamard]) => {
                self.volume(steps.len() == 2).map(|v| (Upper, v))
            }
            (Goal::Count, [MaximumFace { row }] | [MaximumFace { row }, PermutationOrbits]) => {
                self.face(*row, steps.len() == 2, left)?.map(|v| (Upper, v))
            }
            _ => None,
        };
        Ok(result)
    }

    // For every lag j <= w, summing x[i+j]-x[i] cancels the middle.
    // The omitted distances to the two endpoints are themselves distinct.
    fn window(&self, w: usize) -> Option<usize> {
        let n = self.domains.len();
        if self.domains.iter().any(|d| *d != Domain::Natural)
            || self.distinct.len() != triangle(n - 1)
        {
            return None;
        }
        let mut edges = BTreeSet::new();
        for &(i, op, j) in &self.rows {
            if op == "<" {
                edges.insert((i, j));
            }
            if op == ">" {
                edges.insert((j, i));
            }
        }
        if !(1..n).all(|j| edges.contains(&(j - 1, j)))
            || self.target != n - 1
            || !(0..n).all(|i| self.nodes[i] == Node::Var(i))
        {
            return None;
        }
        for &id in &self.distinct {
            if !matches!(self.nodes[id],Node::Binary('-',a,b) if a<n && b<a) {
                return None;
            }
        }
        // Every possible pair occurs exactly once by interning and cardinality.
        let terms = w * n - triangle(w);
        let missing: usize = (1..=w).map(|j| triangle(2 * (j - 1))).sum();
        Some((triangle(terms) + missing).div_ceil(triangle(w)))
    }

    // A residue fixes the smallest possible even power. Independent
    // lower bounds compose through sums, even when variables are shared.
    fn parity(&self) -> Option<Nat> {
        let mut residues: Vec<Option<u8>> = vec![];
        let mut floors: Vec<Option<Nat>> = vec![];
        for node in &self.nodes {
            let (r, f) = match *node {
                Node::Var(i) => {
                    let Domain::Finite(d) = &self.domains[i] else {
                        return None;
                    };
                    let b = (d[0] & 1) as u8;
                    (d.iter().all(|x| (x & 1) as u8 == b).then_some(b), None)
                }
                Node::Num(a) => (Some((a & 1) as u8), u128::try_from(a).ok().map(Nat::from)),
                Node::Binary(op @ ('+' | '-' | '*'), a, b) => {
                    let r = residues[a]
                        .zip(residues[b])
                        .map(|(x, y)| if op == '*' { x * y } else { x ^ y });
                    let f = if op == '+' {
                        floors[a]
                            .as_ref()
                            .zip(floors[b].as_ref())
                            .map(|(x, y)| x + y)
                    } else {
                        None
                    };
                    (r, f)
                }
                Node::Power(_, 0) => (Some(1), Some(Nat::from(1u8))),
                Node::Power(a, k) => (
                    residues[a],
                    (k % 2 == 0).then(|| Nat::from(residues[a].unwrap_or(0))),
                ),
                _ => (None, None),
            };
            residues.push(r);
            floors.push(f);
        }
        floors.swap_remove(self.target)
    }

    fn volume(&self, border: bool) -> Option<Nat> {
        let Node::Det(ids) = &self.nodes[self.target] else {
            return None;
        };
        let n = ids.len().isqrt();
        if n == 0 || n * n != ids.len() {
            return None;
        }
        let mut product = Nat::from(1u8);
        for row in ids.chunks(n) {
            let mut norm = Nat::from(u8::from(border));
            for &id in row {
                let Node::Var(i) = self.nodes[id] else {
                    return None;
                };
                let Domain::Finite(d) = &self.domains[i] else {
                    return None;
                };
                let max = d
                    .iter()
                    .map(|&x| if border { 2 * x as i64 - 1 } else { x as i64 })
                    .map(i64::unsigned_abs)
                    .max()?;
                norm += Nat::from(max).pow(2);
            }
            product *= norm;
        }
        // Border 2A-1 by a row and column of -1 with corner -1.
        // Subtracting the first row leaves a 2A block.
        if border {
            product *= n + 1;
        }
        Some(product.sqrt() >> if border { n } else { 0 })
    }

    pub(super) fn maximum(&self, row: usize) -> Option<(&[i32], i128)> {
        let Some(&(a, "=", b)) = self.rows.get(row) else {
            return None;
        };
        let (root, bound) = match (&self.nodes[a], &self.nodes[b]) {
            (Node::Num(t), _) => (b, *t),
            (_, Node::Num(t)) => (a, *t),
            _ => return None,
        };
        let n = self.domains.len();
        let Domain::Finite(d) = &self.domains[0] else {
            return None;
        };
        if !self.domains.iter().all(|v| v == &self.domains[0]) {
            return None;
        }
        let mut todo = vec![root];
        let mut seen = BTreeSet::new();
        let mut axes = BTreeSet::new();
        while let Some(i) = todo.pop() {
            if !seen.insert(i) {
                continue;
            }
            match self.nodes[i] {
                Node::Binary('>', a, b) => todo.extend([a, b]),
                Node::Var(j) => {
                    axes.insert(j);
                }
                _ => return None,
            }
        }
        if axes.len() != n {
            return None;
        }
        Some((d, bound))
    }

    fn face(&self, row: usize, orbits: bool, left: &mut usize) -> Result<Option<Nat>> {
        let Some((d, bound)) = self.maximum(row) else {
            return Ok(None);
        };
        let n = self.domains.len();
        let hi = Nat::from(d.iter().filter(|&&x| x as i128 <= bound).count());
        let lo = Nat::from(d.iter().filter(|&&x| (x as i128) < bound).count());
        let fixed = |cycles: usize| hi.pow(cycles as u32) - lo.pow(cycles as u32);
        if !orbits {
            return Ok(Some(fixed(n)));
        }
        // Repeated axis values are distinct choices. A numeric comparison
        // does not pick one representative among equal-valued positions.
        if d.iter().collect::<BTreeSet<_>>().len() != d.len() {
            return Ok(None);
        }
        let radix = *d.iter().max().unwrap() as i128 - *d.iter().min().unwrap() as i128 + 1;
        let mut group = BTreeSet::from([(0..n).collect::<Vec<_>>()]);
        let mut source = None;
        for &(i, op, j) in &self.rows {
            if op != "<=" {
                continue;
            }
            spend(left, n)?;
            let (Some(a), Some(b)) = (self.digits(i, radix), self.digits(j, radix)) else {
                continue;
            };
            if source.get_or_insert(i) != &i {
                continue;
            }
            let mut p = vec![0; n];
            for (x, y) in a.into_iter().zip(b) {
                p[x] = y;
            }
            group.insert(p);
        }
        if group.len() == 1 {
            return Ok(None);
        }
        // If the supplied comparisons include a whole group, at most
        // one element survives per orbit of the maximum face.
        let mut sum = Nat::from(0u8);
        for p in &group {
            for q in &group {
                spend(left, n)?;
                if !group.contains(&q.iter().map(|&i| p[i]).collect::<Vec<_>>()) {
                    return Ok(None);
                }
            }
            let mut seen = vec![false; n];
            let mut cycles = 0;
            for mut i in 0..n {
                if seen[i] {
                    continue;
                }
                cycles += 1;
                while !seen[i] {
                    seen[i] = true;
                    i = p[i];
                }
            }
            sum += fixed(cycles);
        }
        Ok(Some(sum / group.len()))
    }

    pub(super) fn digits(&self, mut id: Id, radix: i128) -> Option<Vec<usize>> {
        let mut ids = vec![];
        for _ in 0..self.domains.len() {
            let Node::Binary('+', a, b) = self.nodes[id] else {
                return None;
            };
            let Node::Binary('*', prev, r) = self.nodes[a] else {
                return None;
            };
            let Node::Var(i) = self.nodes[b] else {
                return None;
            };
            if self.nodes[r] != Node::Num(radix) {
                return None;
            }
            ids.push(i);
            id = prev;
        }
        (self.nodes[id] == Node::Num(0) && ids.iter().collect::<BTreeSet<_>>().len() == ids.len())
            .then_some(ids)
    }
}
