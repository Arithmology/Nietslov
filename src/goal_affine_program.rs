//! Two-phase simplex over the rationals. A dictionary row is
//! basic = last entry − dot(coefficients, nonbasic). Only the nonbasic
//! columns are stored, including those of artificial variables after pivots.
use super::{integer, spend, Answer, Domain, Goal, Graph, Identity, Node, Problem, Result, Q};
use crate::goal::{projection::number, ResourceUsage};
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;
const INVALID: &str = "invalid affine certificate";
struct Dictionary {
    rows: Vec<Vec<Q>>,
    basic: Vec<usize>,
    free: Vec<usize>,
}
impl Dictionary {
    fn new(mut rows: Vec<Vec<Q>>, cost: Vec<Q>) -> Self {
        let (m, n) = (rows.len(), cost.len() - 1);
        let mut phase = vec![Q::zero(); n + 1];
        for r in &rows {
            for (v, a) in phase.iter_mut().zip(r) {
                *v -= a;
            }
        }
        rows.push(phase);
        rows.push(cost);
        Dictionary {
            rows,
            basic: (n..n + m).collect(),
            free: (0..n).collect(),
        }
    }
    fn point(&self) -> Vec<Q> {
        let n = self.free.len();
        let mut point = vec![Q::zero(); n];
        for (i, &id) in self.basic.iter().enumerate() {
            if id < n {
                point[id] = self.rows[i][n].clone();
            }
        }

        point
    }
    fn multipliers(&self) -> Vec<(usize, String)> {
        let n = self.free.len();
        let cost = self.rows.last().unwrap();
        // Each artificial started as an identity column. Its reduced cost
        // is the multiplier of the corresponding normalized source row.
        let mut weights = self
            .free
            .iter()
            .enumerate()
            .filter(|(j, id)| **id >= n && !cost[*j].is_zero())
            .map(|(j, id)| (id - n, cost[j].to_string()))
            .collect::<Vec<_>>();
        weights.sort_unstable_by_key(|p| p.0);
        weights
    }

    fn pivot(&mut self, i: usize, j: usize, left: &mut usize) -> Result<()> {
        let n = self.free.len();
        spend(left, n + 1 + self.rows.len())?;
        let (before, tail) = self.rows.split_at_mut(i);
        let (pivot, after) = tail.split_first_mut().unwrap();
        let p = std::mem::replace(&mut pivot[j], Q::one());
        let mut active = vec![];
        for (k, v) in pivot.iter_mut().enumerate() {
            if !v.is_zero() {
                *v /= &p;
                active.push(k);
            }
        }
        for r in before.iter_mut().chain(after) {
            if r[j].is_zero() {
                continue;
            }
            spend(left, active.len())?;
            let a = std::mem::take(&mut r[j]);
            for &k in &active {
                r[k] -= &a * &pivot[k];
            }
        }
        std::mem::swap(&mut self.basic[i], &mut self.free[j]);
        Ok(())
    }
    // Bland's order breaks ties even on degenerate faces. Artificial
    // variables that have left the basis stay at zero.
    fn improve(&mut self, objective: usize, left: &mut usize) -> Result<bool> {
        let n = self.free.len();
        loop {
            spend(left, n)?;
            let Some(j) = (0..n)
                .filter(|&j| self.free[j] < n && self.rows[objective][j].is_negative())
                .min_by_key(|&j| self.free[j])
            else {
                return Ok(true);
            };
            spend(left, self.basic.len())?;
            let Some((_, _, i)) = self
                .basic
                .iter()
                .enumerate()
                .filter(|(i, _)| self.rows[*i][j].is_positive())
                .map(|(i, &id)| (&self.rows[i][n] / &self.rows[i][j], id, i))
                .min()
            else {
                return Ok(false);
            };
            self.pivot(i, j, left)?;
        }
    }
    fn optimize(&mut self, left: &mut usize) -> Result<bool> {
        let (m, n) = (self.basic.len(), self.free.len());
        // Maximize minus the sum of the initial artificial coordinates.
        if !self.improve(m, left)? || !self.rows[m][n].is_zero() {
            return Ok(false);
        }
        // A zero basic artificial must leave before optimizing the true cost.
        // If no original column remains in its row, that equation is redundant.
        for i in 0..m {
            if self.basic[i] >= n {
                spend(left, n)?;
                if let Some(j) = (0..n).find(|&j| self.free[j] < n && !self.rows[i][j].is_zero()) {
                    self.pivot(i, j, left)?;
                }
            }
        }
        self.improve(m + 1, left)
    }
}

struct Program {
    rows: Vec<Vec<Q>>,
    target: Vec<Q>,
    negative: Vec<usize>,
}
struct Bound {
    value: Q,
    point: Vec<Q>,
    weights: Vec<(usize, String)>,
}
impl Program {
    fn optimize(&self, goal: Goal, left: &mut usize) -> Result<Option<Bound>> {
        let maximum = goal != Goal::Minimum;
        let (m, n) = (self.rows.len(), self.target.len() - 1);
        spend(left, (m + 2) * (n + 1))?;
        let mut cost = self.target.clone();
        if maximum {
            for x in &mut cost[..n] {
                *x = -std::mem::take(x);
            }
        }
        cost[n] = Q::zero();
        let mut d = Dictionary::new(self.rows.clone(), cost);
        if !d.optimize(left)? {
            return Ok(None);
        }
        let mut point = d.point();
        for &idx in self.negative.iter().rev() {
            let v = point.pop().unwrap();
            point[idx] -= v;
        }
        let cost = &d.rows[m + 1];
        let value = if maximum {
            &self.target[n] + &cost[n]
        } else {
            &self.target[n] - &cost[n]
        };
        let weights = d.multipliers();
        self.check(maximum, &value, &weights, left)?;
        if goal == Goal::Determine {
            // The first optimum is feasible for the opposite sense. Reuse
            // its basis, reverse the cost and require a matching dual.
            spend(left, n + 1)?;
            for v in &mut d.rows[m + 1] {
                *v = -std::mem::take(v);
            }
            if !d.improve(m + 1, left)? || &self.target[n] - &d.rows[m + 1][n] != value {
                return Ok(None);
            }
            self.check(false, &value, &d.multipliers(), left)?;
        }
        Ok(Some(Bound {
            value,
            point,
            weights,
        }))
    }
    fn check(
        &self,
        maximum: bool,
        value: &Q,
        weights: &[(usize, String)],
        left: &mut usize,
    ) -> Result<()> {
        let n = self.target.len() - 1;
        if weights.len() > self.rows.len() || weights.windows(2).any(|p| p[0].0 >= p[1].0) {
            return Err(INVALID.into());
        }
        spend(left, (weights.len() + 1) * (n + 1))?;
        let mut sum = vec![Q::zero(); n + 1];
        for (i, w) in weights {
            let lambda = number(w)?;
            if lambda.is_zero() {
                return Err(INVALID.into());
            }
            for (s, a) in sum.iter_mut().zip(self.rows.get(*i).ok_or(INVALID)?) {
                *s += &lambda * a;
            }
        }
        // Every coordinate, including a slack or a split negative part, is
        // nonnegative. Dominating its signed cost gives a global bound.
        let sign = integer(if maximum { 1 } else { -1 });
        if sum[n] != &sign * (value - &self.target[n])
            || (0..n).any(|j| sum[j] < &sign * &self.target[j])
        {
            return Err(INVALID.into());
        }
        Ok(())
    }
}
impl Graph {
    fn scalar(&self, i: usize) -> Option<crate::Int> {
        match self.nodes[i] {
            Node::Num(n) => Some(n.into()),
            Node::Binary('-', a, b) => match (&self.nodes[a], &self.nodes[b]) {
                (Node::Num(l), Node::Num(r)) => Some(crate::Int::from(*l) - *r),
                _ => None,
            },
            _ => None,
        }
    }
    pub(in crate::goal::input::factored) fn linear_candidate(&self) -> bool {
        self.distinct.is_empty()
            && self
                .domains
                .iter()
                .all(|d| matches!(d, Domain::Nonnegative | Domain::Positive | Domain::Real))
            && self.rows.iter().all(|r| r.1 != "!=")
            && self.nodes.iter().all(|node| match *node {
                Node::Var(_) | Node::Num(_) | Node::Binary('+' | '-', _, _) => true,
                Node::Binary('*', a, b) => self.scalar(a).is_some() || self.scalar(b).is_some(),
                _ => false,
            })
    }
    // Accumulate incoming weights before visiting each shared node. Parents
    // have greater indices than children, including references through let.
    pub(in crate::goal::input::factored) fn form(
        &self,
        roots: &[(usize, i32)],
        width: usize,
        left: &mut usize,
    ) -> Result<Vec<crate::Int>> {
        let mut row = vec![crate::Int::default(); width + 1];
        let mut pending = BTreeMap::<usize, crate::Int>::new();
        for &(i, w) in roots {
            *pending.entry(i).or_default() += w;
        }
        while let Some((i, w)) = pending.pop_last() {
            spend(left, 1)?;
            match self.nodes[i] {
                Node::Var(j) => row[j] += w,
                Node::Num(v) => row[width] += w * v,
                Node::Binary(op @ ('+' | '-'), a, b) => {
                    *pending.entry(a).or_default() += &w;
                    *pending.entry(b).or_default() += if op == '+' { w } else { -w };
                }
                Node::Binary('*', a, b) => {
                    let (v, k) = if let Some(v) = self.scalar(a) {
                        (v, b)
                    } else {
                        (self.scalar(b).ok_or(INVALID)?, a)
                    };
                    *pending.entry(k).or_default() += w * v;
                }
                _ => return Err(INVALID.into()),
            }
        }
        Ok(row)
    }
    fn program(
        &self,
        left: &mut usize,
        usage: &mut ResourceUsage,
        search: bool,
    ) -> Result<Program> {
        let mut slack = self.domains.len();
        let split = slack + self.rows.iter().filter(|r| r.1 != "=").count();
        let negative = (0..slack)
            .filter(|&j| self.domains[j] == Domain::Real)
            .collect::<Vec<_>>();
        let n = split + negative.len();
        // Replay only retains the source rows and target. Discovery also
        // keeps a dictionary containing two objective rows.
        let m = self.rows.len();
        let stored = m + 1 + if search { m + 2 } else { 0 };
        let cells = stored.saturating_mul(n + 1);
        usage.table(cells.saturating_mul(std::mem::size_of::<Q>()))?;
        spend(left, (self.rows.len() + 1) * (n + 1))?;
        let linear = |roots: &[(usize, i32)], left: &mut usize| -> Result<Vec<Q>> {
            let mut r: Vec<_> = self
                .form(roots, n, left)?
                .into_iter()
                .map(Q::from_integer)
                .collect();
            for (j, &i) in negative.iter().enumerate() {
                r[split + j] = -&r[i];
            }
            Ok(r)
        };
        let mut rows = vec![];
        for &(a, op, b) in &self.rows {
            let mut r = linear(&[(a, 1), (b, -1)], left)?;
            if op != "=" {
                r[slack] = match op {
                    "<" | "<=" => Q::one(),
                    ">" | ">=" => -Q::one(),
                    _ => return Err(INVALID.into()),
                };
                slack += 1;
            }
            r[n] = -std::mem::take(&mut r[n]);
            if r[n].is_negative() {
                for x in &mut r {
                    *x = -std::mem::take(x);
                }
            }
            rows.push(r);
        }
        let target = linear(&[(self.target, 1)], left)?;
        Ok(Program {
            rows,
            target,
            negative,
        })
    }
    pub(in crate::goal::input::factored) fn linear_answer(
        &self,
        p: &Problem,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Option<Answer>> {
        if !self.linear_candidate() {
            return Ok(None);
        }
        let program = self.program(left, usage, true)?;
        let Some(mut bound) = program.optimize(p.task, left)? else {
            return Ok(None);
        };
        bound.point.truncate(self.domains.len());
        if !self.attained(&bound.point, &bound.value, left)? {
            return Ok(None);
        }
        let value = bound.value.to_string();
        let example = p
            .vars
            .iter()
            .cloned()
            .zip(bound.point.iter().map(ToString::to_string))
            .collect();
        if p.task == Goal::Determine {
            return Ok(Some(Answer::Determined { value, example }));
        }
        Ok(Some(Answer::Extremum {
            value,
            example,
            weights: bound.weights,
            identity: Some(Identity::Linear),
        }))
    }
    pub(in crate::goal) fn check_linear(
        &self,
        p: &Problem,
        a: &Answer,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<()> {
        let Answer::Extremum {
            value,
            example,
            weights,
            ..
        } = a
        else {
            return Err(INVALID.into());
        };
        if !matches!(p.task, Goal::Minimum | Goal::Maximum)
            || !self.linear_candidate()
            || example.len() != p.vars.len()
        {
            return Err(INVALID.into());
        }
        let value = number(value)?;
        let point = p
            .vars
            .iter()
            .map(|name| number(example.get(name).ok_or(INVALID)?))
            .collect::<Result<Vec<_>>>()?;
        if !self.attained(&point, &value, left)? {
            return Err(INVALID.into());
        }
        self.program(left, usage, false)?
            .check(p.task == Goal::Maximum, &value, weights, left)
    }
}

// Phase one for an exact system Ax=b, x>=0. Every output is checked
// in the original rows before use by the calling bound.
pub(in crate::goal) fn cone(rows: &[Vec<Q>], left: &mut usize) -> Result<Option<Vec<Q>>> {
    let n = rows
        .first()
        .and_then(|row| row.len().checked_sub(1))
        .ok_or(INVALID)?;
    if rows.iter().any(|a| a.len() != n + 1 || a[n].is_negative()) {
        return Err(INVALID.into());
    }
    spend(left, (rows.len() + 2) * (n + 1))?;
    let mut d = Dictionary::new(rows.to_vec(), vec![Q::zero(); n + 1]);
    if !d.improve(rows.len(), left)? || !d.rows[rows.len()][n].is_zero() {
        return Ok(None);
    }
    let point = d.point();
    spend(left, rows.len() * (n + 1))?;
    if point.iter().any(Signed::is_negative)
        || rows
            .iter()
            .any(|r| r.iter().zip(&point).map(|(x, y)| x * y).sum::<Q>() != r[n])
    {
        return Err(INVALID.into());
    }
    Ok(Some(point))
}
