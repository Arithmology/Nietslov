//! Bounds for the next moment on a closed interval. A squared polynomial
//! supplies the inequality. A finite self-adjoint operator witnesses
//! attainment, including measures with irrational sites.
use super::{spend, Answer, Domain, Goal, Graph, Id, Node, Problem, Result, Q};
use crate::{
    goal::{input::model::bounds::curved::positive_squares, projection::number},
    linear::{factor, project},
};
use num_traits::{One, Zero};
use std::collections::{BTreeMap, BTreeSet};

const BAD: &str = "invalid quadrature";
struct Moments {
    slots: Vec<(String, String)>,
    known: Vec<Q>,
    lo: Q,
    hi: Q,
    // Mandatory roots in the monic node polynomial.
    ends: Vec<Q>,
}

impl Graph {
    pub(in crate::goal) fn moment_candidate(&self, task: Goal) -> bool {
        matches!(task, Goal::Minimum | Goal::Maximum)
            && self.distinct.is_empty()
            && self.rows.len() >= self.domains.len() + 2
            && self
                .domains
                .iter()
                .filter(|d| **d == Domain::Nonnegative)
                .count()
                * 2
                == self.domains.len()
            && self
                .domains
                .iter()
                .all(|d| matches!(d, Domain::Real | Domain::Nonnegative))
    }

    fn weighted_power(&self, id: Id) -> Option<(usize, Option<usize>, usize)> {
        let weight = |u| {
            self.variable(u)
                .filter(|&i| self.domains[i] == Domain::Nonnegative)
        };
        if let Some(i) = weight(id) {
            return Some((i, None, 0));
        }
        let Node::Binary('*', a, b) = self.nodes[id] else {
            return None;
        };
        let (w, t) = if let Some(i) = weight(a) {
            (i, b)
        } else {
            (weight(b)?, a)
        };
        let (u, d) = match self.nodes[t] {
            Node::Power(x, k) => (x, k as usize),
            _ => (t, 1),
        };
        let x = self.variable(u)?;
        (self.domains[x] == Domain::Real).then_some((w, Some(x), d))
    }

    fn moments(&self, p: &Problem, left: &mut usize) -> Result<Option<Moments>> {
        if !self.moment_candidate(p.task) {
            return Ok(None);
        }
        let n = self.domains.len() / 2;
        let d = self.rows.len() - 2 * n;
        spend(left, self.domains.len() + self.rows.len())?;
        let mut pairs = BTreeMap::new();
        let mut sites = BTreeSet::new();
        for t in self.split(self.target, '+', left)? {
            let Some((w, Some(x), degree)) = self.weighted_power(t) else {
                return Ok(None);
            };
            if degree != d || pairs.insert(w, x).is_some() || !sites.insert(x) {
                return Ok(None);
            }
        }
        if pairs.len() != n {
            return Ok(None);
        }
        let mut known = vec![None; d];
        let mut lower = BTreeMap::new();
        let mut upper = BTreeMap::new();
        for &(a, op, b) in &self.rows {
            let (mut arg, mut rhs, reverse) = match (self.signed_literal(a), self.signed_literal(b))
            {
                (Some(q), None) => (b, q, true),
                (None, Some(q)) => (a, q, false),
                _ => return Ok(None),
            };
            if matches!(op, ">=" | "<=") {
                let Some(i) = self.variable(arg).filter(|x| sites.contains(x)) else {
                    return Ok(None);
                };
                let map = if (op == ">=") != reverse {
                    &mut lower
                } else {
                    &mut upper
                };
                if map.insert(i, rhs).is_some() {
                    return Ok(None);
                }
                continue;
            }
            if op != "=" {
                return Ok(None);
            }
            if let Node::Binary('*', u, v) = self.nodes[arg] {
                if let Some((scale, row)) = self
                    .signed_literal(u)
                    .map(|s| (s, v))
                    .or_else(|| self.signed_literal(v).map(|s| (s, u)))
                {
                    if scale.is_zero() {
                        return Ok(None);
                    }
                    rhs /= scale;
                    arg = row;
                }
            }
            let mut seen = BTreeSet::new();
            let mut degree = None;
            for t in self.split(arg, '+', left)? {
                let Some((w, x, r)) = self.weighted_power(t) else {
                    return Ok(None);
                };
                if r >= d
                    || degree.replace(r).is_some_and(|k| k != r)
                    || !seen.insert(w)
                    || !pairs.get(&w).is_some_and(|&v| x.is_none_or(|u| u == v))
                {
                    return Ok(None);
                }
            }
            if seen.len() != n || known[degree.unwrap()].replace(rhs).is_some() {
                return Ok(None);
            }
        }
        let Some(known) = known.into_iter().collect::<Option<Vec<_>>>() else {
            return Ok(None);
        };
        let common = |map: BTreeMap<usize, Q>| {
            let first = map.values().next()?;
            (map.len() == n && map.values().all(|v| v == first)).then(|| first.clone())
        };
        let (Some(lo), Some(hi)) = (common(lower), common(upper)) else {
            return Ok(None);
        };
        if !known[0].is_one() || lo >= hi {
            return Ok(None);
        }
        let mut ends = vec![];
        if (d % 2 == 0) == (p.task == Goal::Maximum) {
            ends.push(lo.clone())
        }
        if p.task == Goal::Maximum {
            ends.push(hi.clone())
        }
        if (d + ends.len()) / 2 > n {
            return Ok(None);
        }
        let slots = pairs
            .into_iter()
            .map(|(w, x)| (p.vars[x].clone(), p.vars[w].clone()))
            .collect();
        Ok(Some(Moments {
            slots,
            known,
            lo,
            hi,
            ends,
        }))
    }

    pub(in crate::goal) fn quadrature(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        let Some(m) = self.moments(p, left)? else {
            return Ok(None);
        };
        let Some(nodes) = m.discover(left)? else {
            return Ok(None);
        };
        m.certify(nodes, left)
    }

    pub(in crate::goal) fn check_quadrature(
        &self,
        p: &Problem,
        a: &Answer,
        left: &mut usize,
    ) -> Result<()> {
        let Answer::Quadrature { nodes, .. } = a else {
            return Err(BAD.into());
        };
        let m = self.moments(p, left)?.ok_or(BAD)?;
        if nodes.len() != m.size() + 1 {
            return Err(BAD.into());
        }
        let f = nodes
            .iter()
            .map(|s| number(s))
            .collect::<Result<Vec<_>>>()?;
        if m.certify(f, left)?.as_ref() != Some(a) {
            return Err(BAD.into());
        }
        Ok(())
    }
}

fn append_root(mut p: Vec<Q>, x: &Q) -> Vec<Q> {
    p.push(Q::zero());
    for i in (0..p.len()).rev() {
        p[i] = if i == 0 { Q::zero() } else { p[i - 1].clone() } - &p[i] * x;
    }
    p
}

impl Moments {
    fn size(&self) -> usize {
        (self.known.len() + self.ends.len()) / 2
    }
    fn discover(&self, left: &mut usize) -> Result<Option<Vec<Q>>> {
        let r = self.size() - self.ends.len();
        spend(left, 2 * r * r * r + self.size() * self.size())?;
        let mut g = if r == 0 {
            vec![]
        } else {
            // Orthogonality to each lower power fixes the unknown
            // coefficients of the monic interior factor.
            let endpoints = self.ends.iter().fold(vec![Q::one()], append_root);
            let u = self
                .known
                .windows(endpoints.len())
                .map(|x| project(x, &endpoints))
                .collect::<Vec<_>>();
            let rows = (0..r).map(|i| u[i..i + r].to_vec()).collect::<Vec<_>>();
            let rhs = u[r..].iter().map(|x| -x).collect();
            let mut f = factor(&rows, &[rhs])?;
            if f.ports.len() != r {
                return Ok(None);
            }
            let Some(q) = f.queries.pop().flatten() else {
                return Ok(None);
            };
            q
        };
        g.push(Q::one());
        Ok(Some(self.ends.iter().fold(g, append_root)))
    }

    // Replay needs only the supplied monic polynomial. If F=h g
    // with prescribed endpoint factors h, then Fg has constant sign
    // on the interval. Its leading term is the requested moment.
    fn certify(&self, f: Vec<Q>, left: &mut usize) -> Result<Option<Answer>> {
        let n = self.size();
        let d = self.known.len();
        spend(left, 3 * n * n * n + 4 * n * d)?;
        if f.len() != n + 1
            || !f[n].is_one()
            || f.iter()
                .any(|q| q.numer().bits() > 1024 || q.denom().bits() > 1024)
            || self
                .ends
                .iter()
                .any(|x| !f.iter().rev().fold(Q::zero(), |a, b| a * x + b).is_zero())
        {
            return Ok(None);
        }
        let mut mu = self.known.clone();
        let next = |i: usize, ms: &[Q]| -project(&f[..n], &ms[i - n..i]);
        // Multiplication by F annihilates every polynomial on the support.
        if (n..d).any(|i| next(i, &mu) != mu[i]) {
            return Ok(None);
        }
        for i in d..=d.max(2 * n - 1) {
            mu.push(next(i, &mu))
        }
        let matrix = |a: Q, b: Q| {
            (0..n)
                .map(|i| {
                    (0..n)
                        .map(|j| &a * &mu[i + j] + &b * &mu[i + j + 1])
                        .collect()
                })
                .collect()
        };
        // In the quotient by F, multiplication by x is self-adjoint
        // for H and lies between the two endpoints. The constant
        // vector is cyclic, so there are exactly n distinct real roots.
        if !positive_squares(matrix(Q::one(), Q::zero()), n).is_some_and(|s| s.len() == n)
            || positive_squares(matrix(-&self.lo, Q::one()), n).is_none()
            || positive_squares(matrix(self.hi.clone(), -Q::one()), n).is_none()
        {
            return Ok(None);
        }
        // Lagrange interpolation gives mass N(t)/F'(t) at root t.
        let numerator = (0..n)
            .map(|j| project(&f[j + 1..], &mu[..n - j]).to_string())
            .collect();
        Ok(Some(Answer::Quadrature {
            value: mu[d].to_string(),
            nodes: f.iter().map(ToString::to_string).collect(),
            numerator,
            slots: self.slots.clone(),
        }))
    }
}
