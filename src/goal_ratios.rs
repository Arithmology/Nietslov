//! Eliminate positive auxiliaries before expanding a polynomial lift.
//! Reconstruct the directed graph of denominators, including multiplicity
//! in the objective, and certify each connected component separately.
use super::{integer, spend, Answer, Domain, Goal, Graph, Id, Identity, Node, Problem, Result, Q};
use std::collections::{BTreeMap, BTreeSet};

struct Ratio {
    weight: Q,
    neighbors: BTreeSet<usize>,
}

type System = BTreeMap<usize, Ratio>;

// The two unordered neighbors must be the next two vertices in *one*
// cyclic ordering. Once the first edge is chosen every step is forced.
fn consecutive(rows: &System, start: usize, n: usize) -> bool {
    rows[&start].neighbors.iter().any(|&first| {
        let (mut a, mut b) = (start, first);
        let mut seen = BTreeSet::new();
        for _ in 0..n {
            let pair = &rows[&a].neighbors;
            if !seen.insert(a) || !pair.contains(&b) {
                return false;
            }
            let Some(&next) = pair.iter().find(|&&j| j != b) else {
                return false;
            };
            (a, b) = (b, next);
        }
        (a, b) == (start, first)
    })
}

fn bound(rows: &System, left: &mut usize) -> Result<Option<Identity>> {
    let mut remaining: BTreeSet<_> = rows.keys().copied().collect();
    let mut shapiro = false;
    while let Some(&start) = remaining.first() {
        let d = rows[&start].neighbors.len();
        // Include the start even if no edge returns to it. Equal in-
        // and out-degrees then also rule out any edge to a previous block.
        let mut incoming = BTreeMap::from([(start, 0usize)]);
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            if !remaining.remove(&i) {
                continue;
            }
            let row = &rows[&i];
            if row.weight != rows[&start].weight || row.neighbors.len() != d {
                return Ok(None);
            }
            spend(left, d + 1)?;
            for &j in &row.neighbors {
                if !rows.contains_key(&j) {
                    return Ok(None);
                }
                *incoming.entry(j).or_default() += 1;
                stack.push(j);
            }
        }
        if incoming.values().any(|&count| count != d) {
            return Ok(None);
        }
        let n = incoming.len();
        if d == 1 {
            // The product telescopes. Apply AM-GM.
            continue;
        }
        // Cauchy reduces the claim to (sum x)^2 >= n/d sum x_i (Ax)_i.
        // The gap has zero row sums. Nonpositive off-diagonal entries
        // express it as a sum of nonnegative multiples of (x_i-x_j)^2.
        spend(left, n * n)?;
        if incoming.keys().all(|i| {
            incoming.keys().all(|j| {
                i == j
                    || n * (usize::from(rows[i].neighbors.contains(j))
                        + usize::from(rows[j].neighbors.contains(i)))
                        >= 2 * d
            })
        }) {
            continue;
        }
        // Shapiro's cyclic inequality, Ando, Theorem 1.1. Beyond these
        // parity-dependent ranges the proposed bound has counterexamples.
        if d != 2 || n < 3 || n > (if n % 2 == 0 { 12 } else { 23 }) || !consecutive(rows, start, n)
        {
            return Ok(None);
        }
        shapiro = true;
    }
    Ok(Some(Identity::RatioSum { shapiro }))
}

impl Problem {
    // A small positive system can also fit a dense lift. Eliminate its
    // auxiliaries first, while the products are still visible.
    pub(in crate::goal) fn eliminate_ratios(
        &self,
        text: &str,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        use crate::goal::input::{factored_model, Space};
        if self.task != Goal::Minimum
            || self.space.is_some()
            || self.original.is_empty()
            || 2 * self.original.len() > self.vars.len()
            || self.guards.len() < self.vars.len()
            || !self
                .target
                .as_ref()
                .is_some_and(|(_, ts, _)| ts.iter().all(|(m, _)| m.iter().sum::<usize>() <= 1))
            || !text.trim_start().starts_with("Model ")
        {
            return Ok(None);
        }
        let Ok(p) = factored_model(text.trim()) else {
            return Ok(None);
        };
        let Some(Space::Factored(g)) = &p.space else {
            return Ok(None);
        };
        g.ratios(&p, left)
    }
}

impl Graph {
    fn scaled_factors(&self, id: Id, left: &mut usize) -> Result<Option<(i128, Vec<Id>)>> {
        let mut scale = 1i128;
        let mut factors = vec![];
        for j in self.split(id, '*', left)? {
            if let Node::Num(n) = self.nodes[j] {
                let Some(product) = scale.checked_mul(n) else {
                    return Ok(None);
                };
                scale = product;
            } else {
                factors.push(j);
            }
        }
        Ok(Some((scale, factors)))
    }

    pub(super) fn ratios(&self, p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
        if p.task != Goal::Minimum
            || self.rows.is_empty()
            || self.rows.len() * 2 > self.domains.len()
            || !self.domains.iter().all(|d| *d == Domain::Positive)
            || !self.distinct.is_empty()
        {
            return Ok(None);
        }
        let mut coefficients = BTreeMap::<usize, Q>::new();
        let mut value = integer(0);
        for term in self.split(self.target, '+', left)? {
            let Some((c, factors)) = self.scaled_factors(term, left)? else {
                return Ok(None);
            };
            match factors.as_slice() {
                [] => value += integer(c),
                &[id] if c > 0 => {
                    let Node::Var(t) = self.nodes[id] else {
                        return Ok(None);
                    };
                    *coefficients.entry(t).or_default() += integer(c);
                }
                _ => return Ok(None),
            }
        }
        if coefficients.len() != self.rows.len() {
            return Ok(None);
        }
        let mut x = vec![integer(1); self.domains.len()];
        let mut rows = System::new();
        let mut used = BTreeSet::new();
        for &(l, op, r) in &self.rows {
            let (Some((a, u)), Some((b, v))) =
                (self.scaled_factors(l, left)?, self.scaled_factors(r, left)?)
            else {
                return Ok(None);
            };
            if op != "=" || a <= 0 || b <= 0 {
                return Ok(None);
            }
            let (scale, numerator, product) = match (u.as_slice(), v.as_slice()) {
                (&[i], &[j, k]) => (integer(a) / integer(b), i, [j, k]),
                (&[j, k], &[i]) => (integer(b) / integer(a), i, [j, k]),
                _ => return Ok(None),
            };
            let Node::Var(i) = self.nodes[numerator] else {
                return Ok(None);
            };
            if coefficients.contains_key(&i) || rows.contains_key(&i) {
                return Ok(None);
            }
            let [mut t, mut den] = product;
            let auxiliary =
                |id: Id| matches!(self.nodes[id],Node::Var(j) if coefficients.contains_key(&j));
            if auxiliary(den) {
                std::mem::swap(&mut t, &mut den)
            }
            let Node::Var(j) = self.nodes[t] else {
                return Ok(None);
            };
            let Some(c) = coefficients.get(&j) else {
                return Ok(None);
            };
            if !used.insert(j) {
                return Ok(None);
            }
            let mut neighbors = BTreeSet::new();
            for id in self.split(den, '+', left)? {
                let Node::Var(k) = self.nodes[id] else {
                    return Ok(None);
                };
                if !neighbors.insert(k) {
                    return Ok(None);
                }
            }
            x[j] = scale / integer(neighbors.len());
            let weight = c * &x[j];
            value += &weight;
            rows.insert(i, Ratio { weight, neighbors });
        }
        let Some(id) = bound(&rows, left)? else {
            return Ok(None);
        };
        if !self.attained(&x, &value, left)? {
            return Ok(None);
        }
        Ok(Some(Self::answer(p, id, value, x)))
    }
}
