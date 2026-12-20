//! Extremal determinants on a sphere. Recover the point partition and
//! the shared coordinate axes from the actual determinant entries.
use super::{integer, spend, Answer, Domain, Graph, Int, Node, Result};
use std::collections::BTreeSet;

impl Graph {
    pub(super) fn variable(&self, id: usize) -> Option<usize> {
        if let Node::Var(v) = self.nodes[id] {
            Some(v)
        } else {
            None
        }
    }

    pub(super) fn gram_volume(&self, left: &mut usize) -> Result<Option<Answer>> {
        let (target, divisor) = match self.nodes[self.target] {
            Node::Binary('/', a, b) => {
                let Node::Num(s) = self.nodes[b] else {
                    return Ok(None);
                };
                if s <= 0 {
                    return Ok(None);
                }
                (a, s)
            }
            _ => (self.target, 1),
        };
        let (det, edges) = match self.nodes[target] {
            Node::Power(a, 2) => (a, true),
            _ => (target, false),
        };
        let Node::Det(entries) = &self.nodes[det] else {
            return Ok(None);
        };
        if !self.distinct.is_empty() || self.domains.iter().any(|d| *d != Domain::Real) {
            return Ok(None);
        }
        let k = entries.len().isqrt();
        if k == 0 || k * k != entries.len() {
            return Ok(None);
        }
        let n = k + usize::from(edges);
        let d = self.domains.len() / n;
        if n < 2 || n * d != self.domains.len() || if edges { d != k } else { d < n } {
            return Ok(None);
        }
        spend(left, entries.len() + self.rows.len() + self.domains.len())?;
        let mut owner = vec![None; n * d];
        let mut points = vec![];
        let mut radius_squared = None;
        let mut mass = None;
        for i in 0..self.rows.len() {
            let Some((id, r)) = self.nonnegative_level(i) else {
                return Ok(None);
            };
            let squares = self.split(id, '+', left)?;
            if squares.len() != d {
                return Ok(None);
            }
            let Some(bases) = squares
                .iter()
                .map(|&id| match self.nodes[id] {
                    Node::Power(x, 2) => Some(x),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
            else {
                return Ok(None);
            };
            let Some(vars) = bases
                .iter()
                .map(|&j| self.variable(j))
                .collect::<Option<Vec<_>>>()
            else {
                if edges || mass.replace((bases, r)).is_some() {
                    return Ok(None);
                }
                continue;
            };
            if r == 0
                || radius_squared.replace(r).is_some_and(|s| s != r)
                || vars
                    .iter()
                    .any(|&v| owner[v].replace(points.len()).is_some())
            {
                return Ok(None);
            }
            points.push(vars);
        }
        if points.len() != n {
            return Ok(None);
        }
        let r = integer(radius_squared.unwrap());
        let count = integer(n);
        let trace = &count * &r;
        // Every coordinate must occur exactly once in a point and
        // belong to the same axis everywhere that point is referenced.
        let mut axis = vec![None; n * d];
        let (sum, value) = if edges {
            if self.edge_axes(entries, &owner, &mut axis, d).is_none() {
                return Ok(None);
            }
            // Squared edge determinant = n times the determinant of
            // the Gram compression to the subspace orthogonal to ones.
            let value = &count * (&trace / Int::from(d)).pow(d as i32);
            (integer(0), value)
        } else {
            if !self.gram_axes(entries, &owner, &mut axis, n, d, left)? {
                return Ok(None);
            }
            let sum = if let Some((bases, h)) = mass {
                let mut seen = BTreeSet::new();
                for col in bases {
                    let terms = self.split(col, '+', left)?;
                    if terms.len() != n {
                        return Ok(None);
                    }
                    let mut a = None;
                    for x in terms {
                        let Some(v) = self.variable(x) else {
                            return Ok(None);
                        };
                        if !seen.insert(v) || a.replace(axis[v]).is_some_and(|b| b != axis[v]) {
                            return Ok(None);
                        }
                    }
                }
                integer(h)
            } else {
                trace.clone()
            };
            // In the direction of ones the Rayleigh quotient is sum/n.
            // Hadamard and AM-GM bound the remaining n−1 directions.
            let q = &sum / &count;
            if q > trace {
                return Ok(None);
            }
            let value = &q * ((&trace - &q) / Int::from(n - 1)).pow((n - 1) as i32);
            (sum, value)
        };
        if points
            .iter()
            .any(|p| p.iter().map(|&v| axis[v]).collect::<BTreeSet<_>>().len() != d)
            || axis.iter().any(Option::is_none)
        {
            return Ok(None);
        }
        spend(left, n * n)?;
        // Constant off-diagonal entries attain the bound. For edges
        // their Gram matrix has rank n−1, otherwise n axes are available.
        let off = ((sum / &trace - integer(1)) / Int::from(n - 1)).to_string();
        let mut gram = vec![vec![off; n]; n];
        for (i, row) in gram.iter_mut().enumerate() {
            row[i] = "1".into();
        }
        Ok(Some(Answer::GramExtremum {
            value: (value / Int::from(divisor)).to_string(),
            gram,
        }))
    }

    fn edge_axes(
        &self,
        entries: &[usize],
        owner: &[Option<usize>],
        axis: &mut [Option<usize>],
        d: usize,
    ) -> Option<()> {
        let mut origin = None;
        let mut rows = BTreeSet::new();
        for row in entries.chunks(d) {
            let mut end = None;
            for (j, &id) in row.iter().enumerate() {
                let Node::Binary('-', a, b) = self.nodes[id] else {
                    return None;
                };
                let (x, y) = (self.variable(a)?, self.variable(b)?);
                let (p, q) = (owner[x]?, owner[y]?);
                if origin.replace(q).is_some_and(|g| g != q)
                    || end.replace(p).is_some_and(|g| g != p)
                    || p == q
                    || axis[x].replace(j).is_some()
                    || axis[y].replace(j).is_some_and(|k| k != j)
                {
                    return None;
                }
            }
            if !rows.insert(end?) {
                return None;
            }
        }
        Some(())
    }

    fn gram_axes(
        &self,
        entries: &[usize],
        owner: &[Option<usize>],
        axis: &mut [Option<usize>],
        n: usize,
        d: usize,
        left: &mut usize,
    ) -> Result<bool> {
        let mut permutation = vec![];
        for i in 0..n {
            let parts = self.split(entries[n * i + i], '+', left)?;
            let Some(&first) = parts.first() else {
                return Ok(false);
            };
            let Some((x, _)) = self.product_axes(first) else {
                return Ok(false);
            };
            let Some(p) = owner[x] else { return Ok(false) };
            if permutation.contains(&p) {
                return Ok(false);
            }
            permutation.push(p);
        }
        for (index, &id) in entries.iter().enumerate() {
            let (i, j) = (index / n, index % n);
            let terms = self.split(id, '+', left)?;
            if terms.len() != d {
                return Ok(false);
            }
            let mut seen = BTreeSet::new();
            for (k, t) in terms.into_iter().enumerate() {
                let Some((mut x, mut y)) = self.product_axes(t) else {
                    return Ok(false);
                };
                if owner[x] != Some(permutation[i]) {
                    std::mem::swap(&mut x, &mut y)
                }
                if owner[x] != Some(permutation[i])
                    || owner[y] != Some(permutation[j])
                    || !seen.insert(x)
                    || (i == j && x != y)
                {
                    return Ok(false);
                }
                if i == 0 && j == 0 {
                    axis[x] = Some(k)
                }
                if i == 0 && j != 0 {
                    if axis[y].is_some() {
                        return Ok(false);
                    }
                    axis[y] = axis[x]
                }
                if axis[x] != axis[y] {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    pub(super) fn product_axes(&self, id: usize) -> Option<(usize, usize)> {
        match self.nodes[id] {
            Node::Binary('*', a, b) => Some((self.variable(a)?, self.variable(b)?)),
            Node::Power(x, 2) => Some((self.variable(x)?, self.variable(x)?)),
            _ => None,
        }
    }
}
