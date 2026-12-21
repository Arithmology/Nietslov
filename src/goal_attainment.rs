//! Search for a proof of a global inequality on a larger domain. Then
//! substitute the proposed equality point into the unmodified expression DAG.
use super::{Domain, Graph, Id, Node, EXHAUSTED};
use crate::{
    goal::{Answer, BoundIdentity as Identity, Goal, Problem},
    Int, Nat, Rational as Q, Result,
};
use num_traits::Zero;
#[path = "goal_actions.rs"]
mod actions;
#[path = "goal_affine_program.rs"]
mod affine_program;
pub(in crate::goal) use affine_program::cone;
#[path = "goal_cubic.rs"]
mod cubic;
#[path = "goal_hankel.rs"]
mod hankel;
#[path = "goal_packing.rs"]
mod packing;
#[path = "goal_quadrature.rs"]
mod quadrature;
#[path = "goal_rank.rs"]
mod rank;
#[path = "goal_ratios.rs"]
mod ratios;
use std::collections::{BTreeMap, BTreeSet};

fn spend(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    Ok(())
}
fn integer(n: impl Into<Int>) -> Q {
    Q::from_integer(n.into())
}

impl Graph {
    fn variable(&self, id: usize) -> Option<usize> {
        if let Node::Var(v) = self.nodes[id] {
            Some(v)
        } else {
            None
        }
    }

    fn signed_literal(&self, u: Id) -> Option<Q> {
        match self.nodes[u] {
            Node::Num(q) => Some(integer(q)),
            Node::Binary('-', a, b) if matches!(self.nodes[a], Node::Num(0)) => match self.nodes[b]
            {
                Node::Num(q) => Some(-integer(q)),
                _ => None,
            },
            _ => None,
        }
    }

    fn product_axes(&self, id: usize) -> Option<(usize, usize)> {
        match self.nodes[id] {
            Node::Binary('*', a, b) => Some((self.variable(a)?, self.variable(b)?)),
            Node::Power(x, 2) => Some((self.variable(x)?, self.variable(x)?)),
            _ => None,
        }
    }

    // Split only associative operations. Count repeated references with
    // multiplicity and charge them before expanding shared subexpressions.
    pub(super) fn split(&self, root: Id, op: char, left: &mut usize) -> Result<Vec<Id>> {
        let mut todo = vec![root];
        let mut parts = vec![];
        while let Some(i) = todo.pop() {
            spend(left, 1)?;
            match self.nodes[i] {
                Node::Binary(a, j, k) if a == op => todo.extend([k, j]),
                _ => parts.push(i),
            }
        }
        Ok(parts)
    }
    fn attained(&self, x: &[Q], value: &Q, left: &mut usize) -> Result<bool> {
        spend(left, self.nodes.len())?;
        if !self.distinct.is_empty()
            || x.len() != self.domains.len()
            || !self.domains.iter().zip(x).all(|(d, a)| match d {
                Domain::Real => true,
                Domain::Nonnegative => a >= &Q::zero(),
                Domain::Positive => a > &Q::zero(),
                _ => false,
            })
        {
            return Ok(false);
        }
        let mut v: Vec<Q> = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let z = match *node {
                Node::Var(i) => x[i].clone(),
                Node::Num(n) => integer(n),
                Node::Binary('+', a, b) => &v[a] + &v[b],
                Node::Binary('-', a, b) => &v[a] - &v[b],
                Node::Binary('*', a, b) => &v[a] * &v[b],
                Node::Power(a, k) => v[a].pow(k as i32),
                _ => return Ok(false),
            };
            if z.numer().bits() > 1024 || z.denom().bits() > 1024 {
                return Ok(false);
            }
            v.push(z);
        }
        Ok(v[self.target] == *value
            && self.rows.iter().all(|&(i, op, j)| match op {
                "=" => v[i] == v[j],
                "<" => v[i] < v[j],
                "<=" => v[i] <= v[j],
                ">" => v[i] > v[j],
                ">=" => v[i] >= v[j],
                "!=" => v[i] != v[j],
                _ => false,
            }))
    }

    fn level(&self, i: usize) -> Option<(Id, i128)> {
        self.nonnegative_level(i).filter(|&(_, r)| r > 0)
    }

    fn nonnegative_level(&self, i: usize) -> Option<(Id, i128)> {
        let &(a, "=", b) = self.rows.get(i)? else {
            return None;
        };
        match (&self.nodes[a], &self.nodes[b]) {
            (Node::Num(t), _) if *t >= 0 => Some((b, *t)),
            (_, Node::Num(t)) if *t >= 0 => Some((a, *t)),
            _ => None,
        }
    }

    // Recover two crossing partitions from the equality supports. The
    // orientation chooses the linear factors versus the coefficient axes.
    fn coefficient(&self, first: usize, left: &mut usize) -> Result<Option<(Q, Vec<Q>)>> {
        let n = self.domains.len();
        if first >= self.rows.len()
            || !self
                .domains
                .iter()
                .all(|d| matches!(d, Domain::Nonnegative | Domain::Positive))
        {
            return Ok(None);
        }
        let mut groups = vec![];
        for i in 0..self.rows.len() {
            let Some((id, r)) = self.level(i) else {
                return Ok(None);
            };
            let mut vars = BTreeSet::new();
            for a in self.split(id, '+', left)? {
                let Node::Var(j) = self.nodes[a] else {
                    return Ok(None);
                };
                if !vars.insert(j) {
                    return Ok(None);
                }
            }
            groups.push((vars, r));
        }
        let (source, scale) = &groups[first];
        let mut row = vec![None; n];
        let mut col = vec![None; n];
        let mut degree = vec![];
        let mut factors = 0;
        for (i, (support, r)) in groups.iter().enumerate() {
            let (axis, index) = if i == first || support.is_disjoint(source) {
                if r != scale {
                    return Ok(None);
                }
                factors += 1;
                (&mut row, factors - 1)
            } else {
                if r % scale != 0 || r / scale > n as i128 {
                    return Ok(None);
                }
                degree.push((r / scale) as usize);
                (&mut col, degree.len() - 1)
            };
            for &j in support {
                if axis[j].replace(index).is_some() {
                    return Ok(None);
                }
            }
        }
        if degree.iter().sum::<usize>() != factors || factors * degree.len() != n {
            return Ok(None);
        }
        let Some(cells) = row
            .into_iter()
            .zip(col)
            .map(|(r, c)| r.zip(c))
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        if cells.iter().collect::<BTreeSet<_>>().len() != n {
            return Ok(None);
        }

        // All monomials must be present exactly once. Checking the support
        // and the multinomial cardinality avoids generating permutations.
        let mut monomials = BTreeSet::new();
        for term in self.split(self.target, '+', left)? {
            let mut word = vec![None; factors];
            let mut powers = vec![0; degree.len()];
            for id in self.split(term, '*', left)? {
                let Node::Var(i) = self.nodes[id] else {
                    return Ok(None);
                };
                let (r, c) = cells[i];
                if word[r].replace(c).is_some() {
                    return Ok(None);
                }
                powers[c] += 1;
            }
            if powers != degree || !monomials.insert(word) {
                return Ok(None);
            }
        }
        let factorial = |n: usize| (1..=n).map(Nat::from).product::<Nat>();
        let cardinality = degree
            .iter()
            .fold(factorial(factors), |a, &d| a / factorial(d));
        if cardinality != Nat::from(monomials.len()) {
            return Ok(None);
        }

        // Polarize each column of multiplicity d into d identical columns.
        // Weighted AM-GM gives capacity one after normalization. For a stable
        // product, each derivative at zero loses at most ((k-1)/k)^(k-1).
        let mut bound = integer(*scale).pow(factors as i32);
        for k in (2..=factors).rev() {
            bound *= (integer(k - 1) / integer(k)).pow((k - 1) as i32);
        }
        for &d in &degree {
            bound *= integer(d).pow(d as i32) / integer(factorial(d));
        }
        let x = cells
            .iter()
            .map(|&(_, c)| integer(*scale) * integer(degree[c]) / integer(factors))
            .collect();
        Ok(Some((bound, x)))
    }

    fn sharp(&self, p: &Problem, id: Identity, left: &mut usize) -> Result<Option<Answer>> {
        let proof = match (p.task, id) {
            (Goal::Minimum, Identity::Capacity { first }) => self.coefficient(first, left)?,
            _ => None,
        };
        let Some((value, x)) = proof else {
            return Ok(None);
        };
        if !self.attained(&x, &value, left)? {
            return Ok(None);
        }
        Ok(Some(Self::answer(p, id, value, x)))
    }

    fn answer(p: &Problem, id: Identity, value: Q, x: Vec<Q>) -> Answer {
        Answer::Extremum {
            value: value.to_string(),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(x.iter().map(ToString::to_string))
                .collect::<BTreeMap<_, _>>(),
            weights: vec![],
            identity: Some(id),
        }
    }
    pub(in crate::goal) fn search_sharp(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if p.task == Goal::Minimum
            && self
                .domains
                .iter()
                .all(|d| matches!(d, Domain::Nonnegative | Domain::Positive))
        {
            if let Some(answer) = self.ratios(p, left)? {
                return Ok(Some(answer));
            }
            // In a rectangular system every axis occurs in one group of each orientation.
            for first in 0..self.rows.len() {
                if let Some(a) = self.sharp(p, Identity::Capacity { first }, left)? {
                    return Ok(Some(a));
                }
            }
        }
        if p.task == Goal::Minimum {
            if let Some(a) = self.energy(left)? {
                return Ok(Some(a));
            }
        }
        if p.task == Goal::Maximum {
            if let Some(a) = self.active_sphere(p, left)? {
                return Ok(Some(a));
            }
            if let Some(a) = self.packing(left, None)? {
                return Ok(Some(a));
            }
            if let Some(system) = self.actions(left)? {
                for width in system.widths() {
                    if let Some(value) = system.bound(width, left)? {
                        if let Some(x) = system.witness(self, &value, width, left)? {
                            return Ok(Some(Self::answer(
                                p,
                                Identity::Spectral { width },
                                value,
                                x,
                            )));
                        }
                    }
                }
            }
        }
        Ok(None)
    }
    pub(in crate::goal) fn check_sharp(
        &self,
        p: &Problem,
        a: &Answer,
        id: Identity,
        left: &mut usize,
    ) -> Result<()> {
        if matches!(
            id,
            Identity::SphericalSelection | Identity::KissingBound { .. }
        ) {
            if self.active_sphere(p, left)?.as_ref() != Some(a) {
                return Err("invalid spherical selection".into());
            }
            return Ok(());
        }
        if id == Identity::CubicSupport {
            if self.cubic_support(p, left)?.as_ref() != Some(a) {
                return Err("invalid support bound".into());
            }
            return Ok(());
        }
        if id == Identity::CenteredTrace {
            if self.centered_trace(p, left)?.as_ref() != Some(a) {
                return Err("invalid centered trace".into());
            }
            return Ok(());
        }
        if let Identity::RankFit { transpose } = id {
            return self.check_fit(p, a, transpose, left);
        }
        if id == Identity::Hankel {
            return self.check_coefficient(p, a, left);
        }
        if matches!(id, Identity::RatioSum { .. }) {
            if self.ratios(p, left)?.as_ref() != Some(a) {
                return Err("invalid ratio bound".into());
            }
            return Ok(());
        }
        if let (Goal::Maximum, Identity::Spectral { width }, Answer::Extremum { example, .. }) =
            (p.task, id, a)
        {
            let bad = "invalid spectral proof";
            let system = self.actions(left)?.ok_or(bad)?;
            let bound = system.bound(width, left)?.ok_or(bad)?;
            let x = p
                .vars
                .iter()
                .map(|name| crate::goal::projection::number(example.get(name).ok_or(bad)?))
                .collect::<Result<Vec<_>>>()?;
            if !self.attained(&x, &bound, left)? || &Self::answer(p, id, bound, x) != a {
                return Err(bad.into());
            }
            return Ok(());
        }
        if self.sharp(p, id, left)?.as_ref() != Some(a) {
            return Err("invalid sharp bound".into());
        }
        Ok(())
    }
}
