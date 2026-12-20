//! Recover a rectangular product from squared residuals. Rational
//! pivoting proposes factors. A trace inequality certifies them.
use super::{integer, spend, Answer, Domain, Goal, Graph, Identity, Node, Problem, Result, Q};
use crate::{
    goal::{input::model::bounds::curved::positive_squares, projection::number},
    linear::project,
};
use num_traits::{Signed, Zero};
use std::collections::BTreeMap;

const INVALID: &str = "invalid rank bound";
type Matrix = Vec<Vec<Q>>;

struct Fit {
    rows: Vec<Vec<usize>>,
    cols: Vec<Vec<usize>>,
    target: Matrix,
}

impl Graph {
    pub(in crate::goal) fn fit_candidate(&self, task: Goal) -> bool {
        task == Goal::Minimum
            && self.rows.is_empty()
            && self.distinct.is_empty()
            && matches!(self.nodes[self.target],Node::Binary('+',_,b) if matches!(self.nodes[b],Node::Power(_,2)))
            && self.domains.iter().all(|d| *d == Domain::Real)
    }

    fn fit(&self, task: Goal, left: &mut usize) -> Result<Option<Fit>> {
        if !self.fit_candidate(task) {
            return Ok(None);
        }
        let num = |u: usize| match self.nodes[u] {
            Node::Num(q) => Some(integer(q)),
            Node::Binary('-', a, b) if matches!(self.nodes[a], Node::Num(0)) => match self.nodes[b]
            {
                Node::Num(q) => Some(-integer(q)),
                _ => None,
            },
            _ => None,
        };
        let mut cells = vec![];
        let mut inc = vec![vec![]; self.domains.len()];
        let mut labels = BTreeMap::new();
        for t in self.split(self.target, '+', left)? {
            let Node::Power(z, 2) = self.nodes[t] else {
                return Ok(None);
            };
            let (dot, value) = match self.nodes[z] {
                Node::Binary('-', a, b) => match (num(a), num(b)) {
                    (Some(q), None) => (b, q),
                    (None, Some(q)) => (a, q),
                    _ => return Ok(None),
                },
                Node::Binary('+', a, b) => match (num(a), num(b)) {
                    (Some(q), None) => (b, -q),
                    (None, Some(q)) => (a, -q),
                    _ => (z, Q::zero()),
                },
                _ => (z, Q::zero()),
            };
            let mut mate = BTreeMap::new();
            for u in self.split(dot, '+', left)? {
                let Some((x, y)) = self.product_axes(u) else {
                    return Ok(None);
                };
                if x == y
                    || mate.insert(x, y).is_some()
                    || mate.insert(y, x).is_some()
                    || labels.insert((x.min(y), x.max(y)), cells.len()).is_some()
                {
                    return Ok(None);
                }
                inc[x].push(cells.len());
                inc[y].push(cells.len());
            }
            cells.push((mate, value));
        }
        spend(left, labels.len() + self.domains.len())?;
        Ok(Fit::recover(cells, inc, labels))
    }

    pub(in crate::goal::input::factored) fn rank_fit(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        let Some(mut f) = self.fit(p.task, left)? else {
            return Ok(None);
        };
        for transpose in [false, true] {
            if transpose {
                f.turn()
            }
            let x = f.propose(left)?;
            if let Some(value) = f.bound(&x, left)? {
                if self.attained(&x, &value, left)? {
                    return Ok(Some(Self::answer(
                        p,
                        Identity::RankFit { transpose },
                        value,
                        x,
                    )));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn check_fit(
        &self,
        p: &Problem,
        a: &Answer,
        transpose: bool,
        left: &mut usize,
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
        if !weights.is_empty() || example.len() != p.vars.len() {
            return Err(INVALID.into());
        }
        let mut f = self.fit(p.task, left)?.ok_or(INVALID)?;
        if transpose {
            f.turn()
        }
        let value = number(value)?;
        let x = p
            .vars
            .iter()
            .map(|s| number(example.get(s).ok_or(INVALID)?))
            .collect::<Result<Vec<_>>>()?;
        if !self.attained(&x, &value, left)? || f.bound(&x, left)?.as_ref() != Some(&value) {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

fn transpose(x: &[Vec<Q>]) -> Matrix {
    (0..x[0].len())
        .map(|i| x.iter().map(|r| r[i].clone()).collect())
        .collect()
}

impl Fit {
    // At a corner, all variables on the same side have identical
    // incidence lists. Transport their order across the first row and
    // column. Every remaining cell must respect exactly that pairing.
    fn recover(
        cells: Vec<(BTreeMap<usize, usize>, Q)>,
        inc: Vec<Vec<usize>>,
        labels: BTreeMap<(usize, usize), usize>,
    ) -> Option<Self> {
        let corner = &cells.first()?.0;
        let (&a, &b) = corner.first_key_value()?;
        let (m, n, k) = (inc[b].len(), inc[a].len(), corner.len() / 2);
        if m < 2
            || n < 2
            || m * n != cells.len()
            || k * (m + n) != inc.len()
            || labels.len() != cells.len() * k
        {
            return None;
        }
        let start = corner
            .keys()
            .copied()
            .filter(|&v| inc[v] == inc[a])
            .collect::<Vec<_>>();
        if start.len() != k {
            return None;
        }
        let cross = |list: &[usize], vars: &[usize]| {
            list.iter()
                .map(|&s| {
                    vars.iter()
                        .map(|x| cells[s].0.get(x).copied())
                        .collect::<Option<Vec<_>>>()
                })
                .collect::<Option<Vec<_>>>()
        };
        let cols = cross(&inc[a], &start)?;
        let rows = cross(&inc[b], &cols[0])?;
        let mut used = vec![false; inc.len()];
        for &v in rows.iter().chain(&cols).flatten() {
            if std::mem::replace(&mut used[v], true) {
                return None;
            }
        }
        let mut marked = vec![false; cells.len()];
        let mut target = vec![vec![Q::zero(); n]; m];
        for (i, u) in rows.iter().enumerate() {
            for (j, v) in cols.iter().enumerate() {
                let (x, y) = (u[0], v[0]);
                let &id = labels.get(&(x.min(y), x.max(y)))?;
                let (map, q) = &cells[id];
                if std::mem::replace(&mut marked[id], true)
                    || map.len() != 2 * k
                    || !u.iter().zip(v).all(|(x, y)| map.get(x) == Some(y))
                {
                    return None;
                }
                target[i][j] = q.clone()
            }
        }
        Some(Self { rows, cols, target })
    }
    fn turn(&mut self) {
        std::mem::swap(&mut self.rows, &mut self.cols);
        self.target = transpose(&self.target);
    }

    fn propose(&self, left: &mut usize) -> Result<Vec<Q>> {
        let (m, n, k) = (self.rows.len(), self.cols.len(), self.rows[0].len());
        spend(left, 3 * m * n * k)?;
        let mut x = vec![Q::zero(); k * (m + n)];
        let mut residual = transpose(&self.target);
        for h in 0..k {
            let Some((norm, u)) = residual
                .iter()
                .map(|r| (project(r, r), r))
                .max_by(|a, b| a.0.cmp(&b.0))
            else {
                break;
            };
            if norm.is_zero() {
                break;
            }
            let u = u.clone();
            for (r, q) in self.rows.iter().zip(&u) {
                x[r[h]] = q.clone()
            }
            for (r, v) in self.cols.iter().zip(&mut residual) {
                let q = project(&u, v) / &norm;
                for (a, b) in v.iter_mut().zip(&u) {
                    *a -= &q * b
                }
                x[r[h]] = q
            }
        }
        Ok(x)
    }

    // Write Z = AB for the submitted fit. Construct R = ZZᵀ - λP,
    // with P the projection onto the orthogonal columns of A. A
    // nonnegative cut and both matrix inequalities are sufficient
    // independently of how the factors were found.
    fn bound(&self, x: &[Q], left: &mut usize) -> Result<Option<Q>> {
        let (m, n, k) = (self.rows.len(), self.cols.len(), self.rows[0].len());
        spend(left, 2 * m * n * k)?;
        let read = |ids: &[Vec<usize>]| {
            ids.iter()
                .map(|r| r.iter().map(|&i| x[i].clone()).collect::<Vec<_>>())
                .collect::<Matrix>()
        };
        let a = read(&self.rows);
        let b = read(&self.cols);
        let z = a
            .iter()
            .map(|r| b.iter().map(|s| project(r, s)).collect())
            .collect::<Matrix>();
        if z == self.target {
            return Ok(Some(Q::zero()));
        }
        if k >= m.min(n) {
            return Ok(None);
        }
        spend(
            left,
            k * k * (m + n) + m * m * (2 * n + k) + k * k * k + m * m * m,
        )?;
        let u = transpose(&a);
        let v = transpose(&b);
        let d = u.iter().map(|r| project(r, r)).collect::<Vec<_>>();
        if d.iter().any(Zero::is_zero)
            || u.iter()
                .enumerate()
                .any(|(i, r)| u[..i].iter().any(|s| !project(r, s).is_zero()))
        {
            return Ok(None);
        }
        let mut h = v
            .iter()
            .map(|r| v.iter().map(|s| project(r, s)).collect())
            .collect::<Matrix>();
        let cut = (0..k)
            .map(|i| {
                &h[i][i] * &d[i]
                    - h[i]
                        .iter()
                        .zip(&d)
                        .enumerate()
                        .filter(|(j, _)| *j != i)
                        .map(|(_, (c, n))| c.abs() * n)
                        .sum::<Q>()
            })
            .min()
            .unwrap();
        if cut.is_negative() {
            return Ok(None);
        }
        for i in 0..k {
            h[i][i] -= &cut / &d[i]
        }
        if positive_squares(h, k).is_none() {
            return Ok(None);
        }
        let mut gap = vec![vec![Q::zero(); m]; m];
        for i in 0..m {
            for j in i..m {
                let p = (0..k).map(|t| &a[i][t] * &a[j][t] / &d[t]).sum::<Q>();
                gap[i][j] =
                    project(&z[i], &z[j]) - project(&self.target[i], &self.target[j]) - &cut * p;
                if i == j {
                    gap[i][j] += &cut
                }
            }
        }
        if positive_squares(gap, m).is_none() {
            return Ok(None);
        }
        let norm = |t: &Matrix| t.iter().map(|r| project(r, r)).sum::<Q>();
        Ok(Some(norm(&self.target) - norm(&z)))
    }
}
