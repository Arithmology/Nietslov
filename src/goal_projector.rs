//! Normalized Gram matrices with a single positive eigenvalue of
//! multiplicity r. A signed square x encodes sign(x) sqrt(|x|) / scale.
use super::{integer, spend, Answer, Domain, Graph, Int, Node, Result};
use crate::{goal::Goal, Rational as Q};
use std::collections::{BTreeMap, BTreeSet};

type Aligned = (Vec<usize>, Vec<(usize, usize)>);
type Matrix = Vec<Vec<i128>>;
fn square(x: i128) -> i128 {
    x * x.abs()
}

struct Projector {
    rank: usize,
    scale: i128,
    entries: Matrix,
}

// Group square roots by rational ratio. Multiplication by the first
// radical in a group turns all terms in that group into integers.
fn add(groups: &mut Vec<(i128, i128)>, x: i128, w: i128, left: &mut usize) -> Result<()> {
    if x == 0 {
        return Ok(());
    }
    spend(left, groups.len())?;
    for (base, sum) in groups.iter_mut() {
        let v = *base * x.abs();
        let k = v.isqrt();
        if k * k == v {
            *sum += w * x.signum() * k;
            return Ok(());
        }
    }
    groups.push((x.abs(), w * x));
    Ok(())
}

impl Projector {
    // At most 128 real axes. Scales are at most 128² and each signed
    // square at most scale², so even four factors fit in i128.
    fn certify(self, d: usize, value: Q, left: &mut usize) -> Result<Option<Answer>> {
        let Self {
            entries: g,
            scale: s,
            rank: r,
        } = self;
        let n = g.len();
        if r == 0
            || r > d
            || s <= 0
            || s > n as i128 * n as i128
            || g.iter().enumerate().any(|(i, row)| {
                row.len() != n || row[i] != s * s || row.iter().any(|a| a.abs() > s * s)
            })
        {
            return Ok(None);
        }
        spend(left, n * n * n + n * n)?;
        let mut terms = vec![];
        for (i, u) in g.iter().enumerate() {
            for (j, v) in g[..=i].iter().enumerate() {
                if u[j] != v[i] {
                    return Ok(None);
                }
                terms.clear();
                add(&mut terms, u[j], -(n as i128) * s, left)?;
                for (&a, &b) in u.iter().zip(v) {
                    add(&mut terms, a * b, r as i128, left)?
                }
                if terms.iter().any(|&(_, v)| v != 0) {
                    return Ok(None);
                }
            }
        }
        let gram = g
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|x| {
                        let k = x.abs().isqrt();
                        if k * k == x.abs() {
                            (integer(k * x.signum()) / Int::from(s)).to_string()
                        } else {
                            let rad = integer(x.abs()) / Int::from(s * s);
                            format!("{}sqrt({rad})", if x < 0 { "-" } else { "" })
                        }
                    })
                    .collect()
            })
            .collect();
        Ok(Some(Answer::GramExtremum {
            value: value.to_string(),
            gram,
        }))
    }

    // Fill each row with unit columns and pairs of columns
    // sharing a residual across adjacent rows. Take the complementary
    // projection when the required redundancy is below two.
    fn frame(n: usize, r: usize) -> Self {
        let s = 2 * r as i128;
        let mut g = vec![vec![0; n]; n];
        let k = r.min(n - r);
        if k != 0 {
            let unit = 2 * k as i128;
            let mut j = 0;
            let mut carry: Vec<(usize, i128)> = vec![];
            for _ in 0..k {
                let mut row = std::mem::take(&mut carry);
                let mut left = 2 * n as i128 - row.iter().map(|&(_, x)| x.abs()).sum::<i128>();
                while left >= unit {
                    row.push((j, unit));
                    j += 1;
                    left -= unit
                }
                if left != 0 {
                    let t = left / 2;
                    row.extend([(j, t), (j + 1, t)]);
                    carry.extend([(j, unit - t), (j + 1, t - unit)]);
                    j += 2;
                }
                for &(x, a) in &row {
                    for &(y, b) in &row {
                        if x != y {
                            // Only a split pair has two common rows.
                            let z = g[x][y];
                            g[x][y] = if z == 0 {
                                a * b
                            } else {
                                square(z.isqrt() - a.abs())
                            };
                        }
                    }
                }
            }
        }
        for (i, row) in g.iter_mut().enumerate() {
            if k != r {
                for a in row.iter_mut() {
                    *a = -*a
                }
            }
            row[i] = s * s;
        }
        Self {
            entries: g,
            rank: r,
            scale: s,
        }
    }
}

// Recover the same axes from complete matchings between point groups.
// Unifying two axes of one point would change the original problem.
struct Coordinates {
    owner: Vec<usize>,
    axis: Vec<usize>,
    dim: usize,
}
impl Coordinates {
    fn new(owner: Vec<usize>, dim: usize) -> Self {
        Self {
            axis: (0..owner.len()).collect(),
            owner,
            dim,
        }
    }
    fn pair(
        &mut self,
        terms: &[(usize, usize)],
        left: &mut usize,
    ) -> Result<Option<(usize, usize)>> {
        if terms.len() != self.dim {
            return Ok(None);
        }
        let mut edge = None;
        let mut seen = BTreeSet::new();
        for &(x, y) in terms {
            let (i, j) = (self.owner[x], self.owner[y]);
            let p = (i.min(j), i.max(j));
            if (i == j && x != y)
                || edge.replace(p).is_some_and(|e| e != p)
                || !seen.insert(x)
                || (x != y && !seen.insert(y))
            {
                return Ok(None);
            }
            let (a, b) = (self.root(x, left)?, self.root(y, left)?);
            self.axis[a.max(b)] = a.min(b);
        }
        Ok(edge)
    }
    fn root(&mut self, mut x: usize, left: &mut usize) -> Result<usize> {
        while self.axis[x] != x {
            spend(left, 1)?;
            self.axis[x] = self.axis[self.axis[x]];
            x = self.axis[x];
        }
        Ok(x)
    }
    fn coherent(&mut self, left: &mut usize) -> Result<bool> {
        let mut pairs = BTreeSet::new();
        for x in 0..self.owner.len() {
            let axis = self.root(x, left)?;
            if !pairs.insert((self.owner[x], axis)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Graph {
    fn unit_groups(&self, left: &mut usize) -> Result<Option<(Coordinates, i128)>> {
        let n = self.rows.len();
        if n < 2 || self.domains.len() % n != 0 {
            return Ok(None);
        }
        let d = self.domains.len() / n;
        let mut owner = vec![n; self.domains.len()];
        let mut radius = None;
        for i in 0..n {
            let Some((id, r)) = self.level(i) else {
                return Ok(None);
            };
            let terms = self.split(id, '+', left)?;
            if terms.len() != d || radius.replace(r).is_some_and(|q| q != r) {
                return Ok(None);
            }
            for t in terms {
                let Some((x, y)) = self.product_axes(t) else {
                    return Ok(None);
                };
                if x != y || owner[x] != n {
                    return Ok(None);
                }
                owner[x] = i;
            }
        }
        Ok(Some((Coordinates::new(owner, d), radius.unwrap())))
    }
    fn frame_potential(&self, left: &mut usize) -> Result<Option<Answer>> {
        let n = self.rows.len();
        let Some((mut c, r)) = self.unit_groups(left)? else {
            return Ok(None);
        };
        let d = c.dim;
        let terms = self.split(self.target, '+', left)?;
        if terms.len() != n * n {
            return Ok(None);
        }
        let mut weights = BTreeMap::new();
        for term in terms {
            let Node::Power(dot, 2) = self.nodes[term] else {
                return Ok(None);
            };
            let Some(pairs) = self
                .split(dot, '+', left)?
                .into_iter()
                .map(|t| self.product_axes(t))
                .collect::<Option<Vec<_>>>()
            else {
                return Ok(None);
            };
            let Some(edge) = c.pair(&pairs, left)? else {
                return Ok(None);
            };
            *weights.entry(edge).or_insert(0) += 1;
        }
        if !c.coherent(left)?
            || weights
                .iter()
                .any(|(&(i, j), &v)| v != if i == j { 1 } else { 2 })
        {
            return Ok(None);
        }
        let rank = d.min(n);
        spend(left, n * n)?;
        let value = (integer(n) * integer(r)).pow(2) / Int::from(rank);
        Projector::frame(n, rank).certify(d, value, left)
    }
}

impl Graph {
    fn correlations(&self, id: usize, left: &mut usize) -> Result<Option<Answer>> {
        let n = self.rows.len();
        let Some((mut c, r)) = self.unit_groups(left)? else {
            return Ok(None);
        };
        let mut edges = BTreeMap::new();
        let mut stack = vec![(id, 1i128)];
        while let Some((id, s)) = stack.pop() {
            spend(left, 1)?;
            if let Node::Binary(op @ ('+' | '-'), a, b) = self.nodes[id] {
                stack.extend([(a, s), (b, if op == '+' { s } else { -s })]);
            } else {
                let Some((x, y)) = self.product_axes(id) else {
                    return Ok(None);
                };
                let (i, j) = (c.owner[x], c.owner[y]);
                if i == j {
                    return Ok(None);
                }
                let group = edges
                    .entry((i.min(j), i.max(j), s))
                    .or_insert_with(Vec::new);
                group.push((x, y));
                if group.len() > c.dim {
                    return Ok(None);
                }
            }
        }
        let m = edges.len();
        spend(left, n * n)?;
        let mut a = vec![vec![0i128; n]; n];
        for ((i, j, s), pairs) in edges {
            if c.pair(&pairs, left)?.is_none() || a[i][j] != 0 {
                return Ok(None);
            }
            a[i][j] = s;
            a[j][i] = s;
        }
        if !c.coherent(left)? || m == 0 {
            return Ok(None);
        }
        // A³ = λA bounds the signed quadratic form. A constant product
        // h of endpoint degrees makes its degree-normalization A/√h.
        // A² and A³ are symmetric. Contract one triangle of each.
        spend(left, n * n * (n + 1))?;
        let dot = |u: &[i128], v: &[i128]| u.iter().zip(v).map(|(x, y)| x * y).sum::<i128>();
        let mut b = vec![vec![0; n]; n];
        for i in 0..n {
            for j in 0..=i {
                b[i][j] = dot(&a[i], &a[j]);
                b[j][i] = b[i][j];
            }
        }
        let mut parameters = None;
        for i in 0..n {
            if b[i][i] == 0 {
                return Ok(None);
            }
            for j in 0..=i {
                let cube = dot(&a[i], &b[j]);
                if a[i][j] == 0 {
                    if cube != 0 {
                        return Ok(None);
                    }
                } else {
                    let p = (cube * a[i][j], b[i][i] * b[j][j]);
                    if b[i][j] != 0 || p.0 <= 0 || parameters.replace(p).is_some_and(|q| q != p) {
                        return Ok(None);
                    }
                }
            }
        }
        let (lambda, h) = parameters.unwrap();
        if m as i128 % lambda != 0 {
            return Ok(None);
        }
        let rank = (m as i128 / lambda) as usize;
        spend(left, n * n)?;
        let mut g = vec![vec![0; n]; n];
        for i in 0..n {
            for j in 0..n {
                g[i][j] = if a[i][j] == 0 {
                    let (num, den) = (square(b[i][j] * h), b[i][i] * b[j][j]);
                    if num % den != 0 {
                        return Ok(None);
                    }
                    num / den
                } else {
                    a[i][j] * lambda * h
                };
            }
        }
        let value = (integer(m) * integer(r)).pow(2) * Int::from(lambda) / Int::from(h);
        Projector {
            rank,
            scale: h,
            entries: g,
        }
        .certify(c.dim, value, left)
    }
}
impl Graph {
    // Coordinates of one point occur in precisely the same rows.
    // Require a coherent matching of all axes for every pair.
    pub(in crate::goal::input::factored) fn align_distances(
        n: usize,
        d: usize,
        edges: &[Vec<(usize, usize)>],
        left: &mut usize,
    ) -> Result<Option<Aligned>> {
        let mut incident = vec![vec![]; n * d];
        for (i, row) in edges.iter().enumerate() {
            for &(x, y) in row {
                incident[x].push(i);
                incident[y].push(i);
            }
        }
        let mut labels = BTreeMap::new();
        let owner = incident
            .into_iter()
            .map(|list| {
                let next = labels.len();
                *labels.entry(list).or_insert(next)
            })
            .collect();
        if labels.len() != n {
            return Ok(None);
        }
        let mut c = Coordinates::new(owner, d);
        let mut pairs = Vec::with_capacity(edges.len());
        for row in edges {
            let Some((i, j)) = c.pair(row, left)? else {
                return Ok(None);
            };
            if i == j {
                return Ok(None);
            }
            pairs.push((i, j));
        }
        Ok(c.coherent(left)?.then_some((c.owner, pairs)))
    }
    pub(in crate::goal::input::factored) fn difference_pair(
        &self,
        id: usize,
    ) -> Option<(usize, usize)> {
        let Node::Power(delta, 2) = self.nodes[id] else {
            return None;
        };
        let Node::Binary('-', a, b) = self.nodes[delta] else {
            return None;
        };
        let (x, y) = (self.variable(a)?, self.variable(b)?);
        (x != y).then_some((x.min(y), x.max(y)))
    }
    fn dispersion_shape(&self) -> Option<(usize, usize, usize)> {
        let m = self.rows.len();
        let n = (1 + 8 * m).isqrt().div_ceil(2);
        if n < 3 || n * (n - 1) != 2 * m || self.domains.len() % n != 0 {
            return None;
        }
        let d = self.domains.len() / n;
        let rank = d.min(n - 1);
        (n % (rank + 1) == 0).then_some((n, d, rank))
    }

    fn dispersion(&self, left: &mut usize) -> Result<Option<Answer>> {
        let Some((n, d, rank)) = self.dispersion_shape() else {
            return Ok(None);
        };
        spend(left, self.rows.len() + self.domains.len())?;
        let mut edges = Vec::new();
        let mut obj = BTreeSet::new();
        let mut diameter = None;
        for &(a, op, b) in &self.rows {
            let (id, hi) = match op {
                "<=" => (a, b),
                ">=" => (b, a),
                _ => return Ok(None),
            };
            let Node::Num(h) = self.nodes[hi] else {
                return Ok(None);
            };
            if h <= 0 || diameter.replace(h).is_some_and(|v| v != h) {
                return Ok(None);
            }
            let mut terms = vec![];
            for id in self.split(id, '+', left)? {
                let Some((x, y)) = self.difference_pair(id) else {
                    return Ok(None);
                };
                if !obj.insert((x, y)) || terms.len() == d {
                    return Ok(None);
                }
                terms.push((x, y));
            }
            edges.push(terms);
        }
        for id in self.split(self.target, '+', left)? {
            let Some(p) = self.difference_pair(id) else {
                return Ok(None);
            };
            if !obj.remove(&p) {
                return Ok(None);
            }
        }
        if !obj.is_empty() {
            return Ok(None);
        }
        let Some((_, pairs)) = Self::align_distances(n, d, &edges, left)? else {
            return Ok(None);
        };
        if pairs.into_iter().collect::<BTreeSet<_>>().len() != edges.len() {
            return Ok(None);
        }
        // Center the points. With T = tr(G), the distance sum is nT
        // and the sum of fourth powers is at least 2(1+1/rank) T².
        // Repeat each vertex of a regular simplex equally often.
        spend(left, n * n)?;
        let value = integer(diameter.unwrap()) * integer(n * n * rank) / Int::from(2 * (rank + 1));
        let s = rank as i128;
        let entries = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        if i % (rank + 1) == j % (rank + 1) {
                            s * s
                        } else {
                            -1
                        }
                    })
                    .collect()
            })
            .collect();
        Projector {
            rank,
            scale: s,
            entries,
        }
        .certify(d, value, left)
    }
}

impl Graph {
    pub(in crate::goal) fn geometric_candidate(&self, task: Goal) -> bool {
        match task {
            Goal::Minimum => self.energy_candidate() || self.projector_candidate(task),
            Goal::Maximum => {
                self.selection_candidate()
                    || matches!(self.nodes[self.target], Node::Power(_, 2))
                        && self.projector_candidate(task)
            }
            _ => false,
        }
    }

    fn projector_candidate(&self, task: Goal) -> bool {
        if !self.distinct.is_empty()
            || self.rows.len() < 2
            || matches!(self.nodes[self.target],Node::Power(id,2) if matches!(self.nodes[id],Node::Det(_)))
            || self.domains.iter().any(|d| *d != Domain::Real)
        {
            return false;
        }
        match (task, &self.nodes[self.target]) {
            (Goal::Maximum, Node::Binary('+', _, _)) => self
                .rows
                .iter()
                .all(|&(_, op, _)| matches!(op, "<=" | ">=")),
            (Goal::Minimum, Node::Binary('+', _, _)) | (Goal::Maximum, Node::Power(_, 2)) => {
                self.domains.len() % self.rows.len() == 0
                    && (0..self.rows.len()).all(|i| self.level(i).is_some())
            }
            _ => false,
        }
    }

    pub(in crate::goal) fn projector(
        &self,
        task: Goal,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if !self.projector_candidate(task) {
            return Ok(None);
        }
        if matches!(self.nodes[self.target], Node::Binary('+', _, _)) && task == Goal::Maximum {
            return self.dispersion(left);
        }
        spend(left, self.rows.len() + self.domains.len())?;
        if task == Goal::Minimum {
            self.frame_potential(left)
        } else if let Node::Power(id, 2) = self.nodes[self.target] {
            self.correlations(id, left)
        } else {
            Ok(None)
        }
    }
}
