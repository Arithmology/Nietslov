//! Factor a sum of squares into a subcollection of alternating bilinear
//! actions on a common Euclidean space. Matrix slots can share coordinates.
//! The proof checks a domination, not equality of the two objectives.
use super::{integer, spend, Domain, Graph, Id, Node, Q};
use crate::{goal::rational_root, Result};
use num_traits::Zero;
use std::collections::{BTreeMap, BTreeSet};

type Form = Vec<((Id, Id), i64)>;
fn monomial(a: Id, b: Id) -> (Id, Id) {
    (a.min(b), a.max(b))
}
fn canonical(terms: BTreeMap<(Id, Id), i64>) -> Form {
    let mut f: Form = terms.into_iter().filter(|(_, c)| *c != 0).collect();
    if f.first().is_some_and(|(_, c)| *c < 0) {
        for (_, c) in &mut f {
            *c = -*c;
        }
    }
    f
}
pub(super) struct System {
    rows: Vec<(Vec<Id>, i128)>,
    squares: Vec<Form>,
}
impl Graph {
    pub(in crate::goal) fn action_candidate(&self) -> bool {
        let Node::Binary('+', _, last) = self.nodes[self.target] else {
            return false;
        };
        let Node::Power(base, 2) = self.nodes[last] else {
            return false;
        };
        matches!(self.nodes[base], Node::Binary('+' | '-', _, _))
            && !self.rows.is_empty()
            && self.domains.iter().all(|d| *d == Domain::Real)
            && (0..self.rows.len()).all(|i| self.level(i).is_some())
    }

    pub(super) fn actions(&self, left: &mut usize) -> Result<Option<System>> {
        if self.rows.is_empty() || self.domains.iter().any(|d| *d != Domain::Real) {
            return Ok(None);
        }
        let mut rows = vec![];
        for i in 0..self.rows.len() {
            let Some((id, r)) = self.level(i) else {
                return Ok(None);
            };
            let mut vars = vec![];
            for a in self.split(id, '+', left)? {
                let Node::Power(j, 2) = self.nodes[a] else {
                    return Ok(None);
                };
                let Node::Var(v) = self.nodes[j] else {
                    return Ok(None);
                };
                vars.push(v);
            }
            rows.push((vars, r));
        }
        let mut squares = vec![];
        for id in self.split(self.target, '+', left)? {
            let Node::Power(j, 2) = self.nodes[id] else {
                return Ok(None);
            };
            let mut terms = BTreeMap::new();
            let mut todo = vec![(j, 1i64)];
            while let Some((a, s)) = todo.pop() {
                spend(left, 1)?;
                match self.nodes[a] {
                    Node::Binary(op @ ('+' | '-'), x, y) => {
                        todo.extend([(x, s), (y, if op == '+' { s } else { -s })])
                    }
                    Node::Binary('*', x, y) => {
                        let (Node::Var(u), Node::Var(v)) = (&self.nodes[x], &self.nodes[y]) else {
                            return Ok(None);
                        };
                        *terms.entry(monomial(*u, *v)).or_default() += s;
                    }
                    _ => return Ok(None),
                }
            }
            let f = canonical(terms);
            if !f.is_empty() {
                squares.push(f);
            }
        }
        Ok(Some(System { rows, squares }))
    }
}

impl System {
    pub(super) fn widths(&self) -> impl Iterator<Item = usize> {
        (2..=self.rows[0].0.len().isqrt()).rev()
    }

    pub(super) fn bound(&self, n: usize, left: &mut usize) -> Result<Option<Q>> {
        if n < 2 || n > self.rows[0].0.len().isqrt() {
            return Ok(None);
        }
        let mut blocks = vec![];
        for (row, _) in &self.rows {
            if row.len() % (n * n) != 0 {
                return Ok(None);
            }
            blocks.extend(row.chunks_exact(n * n));
        }
        if blocks.len() < 2 {
            return Ok(None);
        }
        let symmetric = blocks
            .iter()
            .all(|a| (0..n).all(|i| (0..i).all(|j| a[i * n + j] == a[j * n + i])));
        // An alternating operator has paired singular directions after
        // transposition. Restriction to one orthogonal complement removes
        // the only coefficient exceeding the total squared norm.
        let pair_bound = if self.rows.len() == 2 && blocks.len() == 2 {
            Some(integer(2) * integer(self.rows[0].1) * integer(self.rows[1].1))
        } else {
            None
        };
        // For symmetric slots the sum of positive excesses of squared
        // spectral differences above one is at most one (see docs/reference.md).
        let upper = if symmetric {
            let total: Q = self.rows.iter().map(|(_, r)| integer(*r)).sum();
            let all = &total * &total / integer(2);
            pair_bound.map_or_else(|| all.clone(), |b| b.min(all.clone()))
        } else if let Some(b) = pair_bound {
            b
        } else {
            return Ok(None);
        };
        let mut need = BTreeMap::new();
        for f in &self.squares {
            *need.entry(f.clone()).or_insert(0usize) += 1;
        }
        for (i, a) in blocks.iter().enumerate() {
            for b in &blocks[i + 1..] {
                for r in 0..n {
                    for c in 0..n {
                        spend(left, 2 * n)?;
                        let mut terms = BTreeMap::new();
                        for k in 0..n {
                            *terms
                                .entry(monomial(a[r * n + k], b[k * n + c]))
                                .or_default() += 1;
                            *terms
                                .entry(monomial(b[r * n + k], a[k * n + c]))
                                .or_default() -= 1;
                        }
                        let key = canonical(terms);
                        if let Some(m) = need.get_mut(&key) {
                            *m -= 1;
                            if *m == 0 {
                                need.remove(&key);
                            }
                        }
                    }
                }
            }
        }
        Ok(need.is_empty().then_some(upper))
    }

    // Try supports suggested by a single term and by constructive interference
    // of two terms. No matrix coordinates or known optimizers are supplied.
    pub(super) fn witness(
        &self,
        g: &Graph,
        value: &Q,
        width: usize,
        left: &mut usize,
    ) -> Result<Option<Vec<Q>>> {
        // A rotation of the two traceless symmetric directions has
        // eight equal-magnitude entries. Its scale can be rational even
        // when the sparse pair's scale is irrational. Check the original
        // slots because the bound may dominate a proper subcollection.
        if let [(ids, r)] = self.rows.as_slice() {
            if let Some(scale) = rational_root(&(integer(*r) / integer(8))) {
                let blocks = ids.chunks_exact(width * width);
                let neg = -&scale;
                for (i, a) in blocks.clone().enumerate() {
                    for b in blocks.clone().skip(i + 1) {
                        spend(left, g.domains.len())?;
                        let mut x = vec![Q::zero(); g.domains.len()];
                        for (block, off) in [(a, &scale), (b, &neg)] {
                            x[block[0]] = scale.clone();
                            x[block[1]] = off.clone();
                            x[block[width]] = off.clone();
                            x[block[width + 1]] = neg.clone();
                        }
                        if g.attained(&x, value, left)? {
                            return Ok(Some(x));
                        }
                    }
                }
            }
        }
        let mut tried = BTreeSet::new();
        for f in &self.squares {
            for (i, &((a, b), c)) in f.iter().enumerate() {
                for &((u, v), d) in &f[i..] {
                    spend(left, 1)?;
                    let support = BTreeSet::from([a, b, u, v]);
                    let minus = if c.signum() != d.signum() {
                        [u, v].into_iter().find(|&j| j != a && j != b)
                    } else {
                        None
                    };
                    if !tried.insert((support.clone(), minus)) {
                        continue;
                    }
                    let mut x = vec![Q::zero(); g.domains.len()];
                    let mut possible = true;
                    for (ids, r) in &self.rows {
                        let m = ids.iter().filter(|j| support.contains(j)).count();
                        if m == 0 {
                            possible = false;
                            break;
                        }
                        let Some(scale) = rational_root(&(integer(*r) / integer(m))) else {
                            possible = false;
                            break;
                        };
                        for &j in ids {
                            if support.contains(&j) {
                                x[j] = if Some(j) == minus {
                                    -scale.clone()
                                } else {
                                    scale.clone()
                                };
                            }
                        }
                    }
                    if possible && g.attained(&x, value, left)? {
                        return Ok(Some(x));
                    }
                }
            }
        }
        Ok(None)
    }
}
