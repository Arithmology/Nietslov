//! Coefficient norms of vector polynomials. Recover the convolution
//! before constructing an attaining example and its supporting form.
use super::{integer, spend, Answer, Domain, Goal, Graph, Identity, Int, Node, Problem, Result, Q};
use crate::goal::input::model::bounds::curved::positive_squares;
use crate::{
    goal::{projection::number, rational_root},
    linear,
};
use num_traits::{One, Zero};
use std::collections::{BTreeMap, BTreeSet};

const INVALID: &str = "invalid coefficient bound";

struct Convolution {
    // At each degree, one variable from every component.
    columns: Vec<Vec<usize>>,
    // Original row index and right hand side in degree order.
    rows: Vec<(usize, i128)>,
    target: usize,
}

impl Graph {
    pub(in crate::goal) fn coefficient_candidate(&self) -> bool {
        let rows = self.rows.len();
        let n = rows.div_ceil(2);
        rows >= 3
            && rows % 2 == 1
            && self.domains.len() >= 2 * n
            && self.domains.len() % n == 0
            && self.distinct.is_empty()
            && self.domains.iter().all(|d| *d == Domain::Real)
            && (0..rows).all(|i| self.nonnegative_level(i).is_some())
    }

    fn convolution(&self, left: &mut usize) -> Result<Option<Convolution>> {
        if !self.coefficient_candidate() {
            return Ok(None);
        }
        let n = self.rows.len().div_ceil(2);
        let width = self.domains.len() / n;
        spend(left, self.rows.len() + self.domains.len())?;
        let mut target = BTreeSet::new();
        for t in self.split(self.target, '+', left)? {
            let Some((x, y)) = self.product_axes(t) else {
                return Ok(None);
            };
            if x != y || !target.insert(x) {
                return Ok(None);
            }
        }
        if target.len() != width {
            return Ok(None);
        }
        let mut rows = vec![];
        let mut origin = vec![];
        for i in 0..self.rows.len() {
            let (id, r) = self.nonnegative_level(i).unwrap();
            let mut pairs = vec![];
            for t in self.split(id, '+', left)? {
                if let Some(pair) = self.product_axes(t) {
                    pairs.push(pair);
                    continue;
                }
                // A collected cross term 2xy represents both orders.
                // Keep the same multiplicity and completeness checks below.
                let factors = self.split(t, '*', left)?;
                let [a, b, c] = factors.as_slice() else {
                    return Ok(None);
                };
                let mut axes = vec![];
                for &f in [a, b, c] {
                    match self.nodes[f] {
                        Node::Num(2) => {}
                        Node::Var(x) => axes.push(x),
                        _ => return Ok(None),
                    }
                }
                let [x, y] = axes.as_slice() else {
                    return Ok(None);
                };
                pairs.extend([(*x, *y), (*y, *x)]);
            }
            if pairs.len() % width != 0 || pairs.len() > n * width {
                return Ok(None);
            }
            if origin.is_empty() && pairs.len() == width && pairs.iter().all(|(x, y)| x == y) {
                origin = pairs.iter().map(|p| p.0).collect();
            }
            rows.push((pairs, r));
        }
        if origin.is_empty() {
            return Ok(None);
        }
        // Either endpoint can be degree zero. The row pairing an
        // endpoint with degree j has exactly (j+1) terms per component.
        let mut index = vec![None; self.domains.len()];
        for (i, &x) in origin.iter().enumerate() {
            if index[x].replace((i, 0)).is_some() {
                return Ok(None);
            }
        }
        let mut columns = vec![origin];
        columns.resize(n, vec![usize::MAX; width]);
        for (pairs, _) in &rows {
            let j = pairs.len() / width - 1;
            for &(x, y) in pairs {
                for (u, v) in [(x, y), (y, x)] {
                    if let Some((i, 0)) = index[u] {
                        if index[v].replace((i, j)).is_some_and(|p| p != (i, j)) {
                            return Ok(None);
                        }
                        columns[j][i] = v;
                    }
                }
            }
        }
        if index.iter().any(Option::is_none) || columns.iter().flatten().any(|&v| v == usize::MAX) {
            return Ok(None);
        }
        let Some(k) = columns
            .iter()
            .position(|v| v.iter().all(|x| target.contains(x)))
        else {
            return Ok(None);
        };
        let mut order = vec![None; rows.len()];
        // Require every ordered product, allowing the two operands to
        // commute. A same-size row with one duplicated term is invalid.
        for (i, (pairs, r)) in rows.into_iter().enumerate() {
            let mut degree = None;
            let mut seen = BTreeMap::new();
            for (x, y) in pairs {
                let (u, a) = index[x].unwrap();
                let (v, b) = index[y].unwrap();
                if u != v || degree.replace(a + b).is_some_and(|t| t != a + b) {
                    return Ok(None);
                }
                *seen.entry((x.min(y), x.max(y))).or_insert(0) += 1;
            }
            let t = degree.unwrap();
            if order[t].replace((i, r)).is_some()
                || seen
                    .iter()
                    .any(|(&(x, y), &count)| count != if x == y { 1 } else { 2 })
            {
                return Ok(None);
            }
            let expected = width * (t + 1).min(2 * n - 1 - t).div_ceil(2);
            if seen.len() != expected {
                return Ok(None);
            }
        }
        Ok(Some(Convolution {
            columns,
            rows: order.into_iter().flatten().collect(),
            target: k,
        }))
    }

    pub(in crate::goal::input::factored) fn coefficient_bound(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if p.task != Goal::Maximum {
            return Ok(None);
        }
        let Some(c) = self.convolution(left)? else {
            return Ok(None);
        };
        let Some(point) = c.factor(left)? else {
            return Ok(None);
        };
        let Some(dual) = c.dual(&point, left)? else {
            return Ok(None);
        };
        let value = point[c.target].pow(2);
        let mut x = vec![Q::zero(); p.vars.len()];
        for (j, a) in point.into_iter().enumerate() {
            x[c.columns[j][j % 2]] = a;
        }
        if !c.proves(&dual, &value, left)? || !self.attained(&x, &value, left)? {
            return Ok(None);
        }
        let mut a = Self::answer(p, Identity::Hankel, value, x);
        if let Answer::Extremum { weights, .. } = &mut a {
            for ((i, _), v) in c.rows.iter().zip(dual) {
                if !v.is_zero() {
                    weights.push((*i, v.to_string()));
                }
            }
            weights.sort_unstable();
        }
        Ok(Some(a))
    }

    pub(super) fn check_coefficient(
        &self,
        p: &Problem,
        a: &Answer,
        left: &mut usize,
    ) -> Result<()> {
        let Answer::Extremum {
            example,
            value,
            weights,
            ..
        } = a
        else {
            return Err(INVALID.into());
        };
        if p.task != Goal::Maximum
            || example.len() != p.vars.len()
            || weights.len() > self.rows.len()
        {
            return Err(INVALID.into());
        }
        let c = self.convolution(left)?.ok_or(INVALID)?;
        let value = number(value)?;
        let x = p
            .vars
            .iter()
            .map(|s| number(example.get(s).ok_or(INVALID)?))
            .collect::<Result<Vec<_>>>()?;
        let mut rows = vec![None; self.rows.len()];
        for (i, s) in weights {
            if rows
                .get_mut(*i)
                .ok_or(INVALID)?
                .replace(number(s)?)
                .is_some()
            {
                return Err(INVALID.into());
            }
        }
        let dual = c
            .rows
            .iter()
            .map(|&(i, _)| rows[i].take().unwrap_or_default())
            .collect::<Vec<_>>();
        if !self.attained(&x, &value, left)? || !c.proves(&dual, &value, left)? {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

impl Convolution {
    // One matrix inequality suffices for every component. Replay checks
    // this slack and the attained value without searching for factors.
    fn proves(&self, y: &[Q], value: &Q, left: &mut usize) -> Result<bool> {
        let n = self.columns.len();
        spend(left, n * n * n)?;
        if self
            .rows
            .iter()
            .zip(y)
            .map(|(&(_, b), q)| q * Int::from(b))
            .sum::<Q>()
            != *value
        {
            return Ok(false);
        }
        let mut h: Vec<_> = (0..n).map(|i| y[i..i + n].to_vec()).collect();
        h[self.target][self.target] -= Q::one();
        Ok(positive_squares(h, n).is_some())
    }

    // Complementarity requires the slack to annihilate both component
    // coefficient vectors. Reflection lets the odd multipliers vanish.
    fn dual(&self, x: &[Q], left: &mut usize) -> Result<Option<Vec<Q>>> {
        let n = x.len();
        spend(left, n * n * n)?;
        let mut equations = vec![vec![Q::zero(); n]; n];
        for (j, row) in equations.iter_mut().enumerate() {
            for (i, a) in row.iter_mut().enumerate() {
                if let Some(t) = (2 * j).checked_sub(i).and_then(|k| x.get(k)) {
                    *a = t.clone();
                }
            }
        }
        let mut rhs = vec![Q::zero(); n];
        rhs[self.target] = x[self.target].clone();
        let mut factor = linear::factor(&equations, &[rhs])?;
        let Some(weights) = factor.queries.pop().flatten() else {
            return Ok(None);
        };
        let mut y = vec![Q::zero(); 2 * n - 1];
        for (j, w) in factor.ports.into_iter().zip(weights) {
            y[2 * j] = w;
        }
        Ok(Some(y))
    }
}

// Divide the even part by a² + b² z, retaining only positive integer
// coefficients. All factors are proposals until primal and dual replay.
fn divide(f: &[i128], a: i128, b: i128) -> Option<Vec<i128>> {
    let (u, v) = (a.checked_mul(a)?, b.checked_mul(b)?);
    let mut q = Vec::with_capacity(f.len() - 1);
    let mut carry = 0;
    for &t in &f[..f.len() - 1] {
        let r = t - carry;
        if r <= 0 || r % u != 0 {
            return None;
        }
        q.push(r / u);
        carry = v.checked_mul(r / u)?;
    }
    (carry == f[f.len() - 1]).then_some(q)
}

fn peel(f: &[i128], left: &mut usize) -> Result<Option<(i128, i128, Vec<i128>)>> {
    use num_traits::ToPrimitive;
    let n = f.len() - 1;
    let (lo, hi) = (f[0].isqrt(), f[n].isqrt());
    if lo * lo != f[0] || hi * hi != f[n] {
        return Ok(None);
    }
    // A repeated direction is determined by the first coefficient ratio.
    spend(left, n)?;
    if let Some(t) = rational_root(&(integer(f[1]) / integer(n) / integer(f[0]))) {
        if let (Some(a), Some(b)) = (t.denom().to_i128(), t.numer().to_i128()) {
            if let Some(q) = divide(f, a, b) {
                return Ok(Some((a, b, q)));
            }
        }
    }
    // A primitive factor's two entries divide the endpoint roots.
    // Probe pairs by increasing height, with no free trial divisions.
    for h in 1..=lo.max(hi) {
        spend(left, 1)?;
        for (u, v, reverse) in [(lo, hi, false), (hi, lo, true)] {
            if u % h != 0 {
                continue;
            }
            for k in 1..=h.min(v) {
                spend(left, 1)?;
                if v % k != 0 || reverse && k == h {
                    continue;
                }
                let (a, b) = if reverse { (k, h) } else { (h, k) };
                spend(left, n)?;
                if let Some(q) = divide(f, a, b) {
                    return Ok(Some((a, b, q)));
                }
            }
        }
    }
    Ok(None)
}
impl Convolution {
    fn factor(&self, left: &mut usize) -> Result<Option<Vec<Q>>> {
        if self
            .rows
            .iter()
            .enumerate()
            .any(|(i, &(_, v))| (i % 2 == 0) != (v > 0))
        {
            return Ok(None);
        }
        let mut f: Vec<_> = self.rows.iter().step_by(2).map(|p| p.1).collect();
        let mut x = vec![Q::one()];
        while f.len() > 1 {
            let Some((a, b, q)) = peel(&f, left)? else {
                return Ok(None);
            };
            f = q;
            spend(left, x.len())?;
            x.push(Q::zero());
            for i in (0..x.len()).rev() {
                x[i] *= Int::from(a);
                if i > 0 {
                    let t = &x[i - 1] * Int::from(b);
                    x[i] += t;
                }
            }
        }
        let Some(scale) = rational_root(&integer(f[0])) else {
            return Ok(None);
        };
        // Real and imaginary coefficients of the product of a + ibt.
        for (j, t) in x.iter_mut().enumerate() {
            *t *= &scale;
            if j % 4 >= 2 {
                *t = -t.clone()
            }
        }
        Ok(Some(x))
    }
}
