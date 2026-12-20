//! Recover homogeneous cubics from commuted products. The centered
//! spectrum and nonnegative square coordinates admit different reductions.
use super::{integer, spend, Answer, Domain, Goal, Graph, Identity, Int, Node, Problem, Result, Q};
use num_traits::{Signed, Zero};
use std::collections::{BTreeMap, BTreeSet};

impl Graph {
    pub(in crate::goal) fn trace_candidate(&self) -> bool {
        self.rows.len() == 2
            && matches!(self.nodes[self.target], Node::Power(_, 2))
            && self.distinct.is_empty()
            && self.domains.iter().all(|d| *d == Domain::Real)
            && (0..2).any(|i| matches!(self.nonnegative_level(i), Some((_, 0))))
    }

    pub(in crate::goal::input::factored) fn centered_trace(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if p.task != Goal::Maximum || !self.trace_candidate() {
            return Ok(None);
        }
        let j = usize::from(!matches!(self.nonnegative_level(0), Some((_, 0))));
        let Some((norm, s)) = self.level(1 - j) else {
            return Ok(None);
        };
        let Node::Power(cube, 2) = self.nodes[self.target] else {
            return Ok(None);
        };
        let mut diag = BTreeSet::new();
        for t in self.split(self.nonnegative_level(j).unwrap().0, '+', left)? {
            let Some(x) = self.variable(t) else {
                return Ok(None);
            };
            if !diag.insert(x) {
                return Ok(None);
            }
        }
        let n = diag.len();
        let m = self.domains.len();
        if n < 2 || m != n && m != n * (n + 1) / 2 {
            return Ok(None);
        }
        let mut count = vec![0usize; m];
        for t in self.split(norm, '+', left)? {
            let Some((x, y)) = self.product_axes(t) else {
                return Ok(None);
            };
            if x != y {
                return Ok(None);
            }
            count[x] += 1
        }
        if count
            .iter()
            .enumerate()
            .any(|(i, &v)| v != if diag.contains(&i) { 1 } else { 2 })
        {
            return Ok(None);
        }
        let Some(mut actual) = self.cubic(cube, false, left)? else {
            return Ok(None);
        };
        let size = if m == n { n } else { n * n * n };
        spend(left, size)?;
        let mut ends = vec![BTreeSet::new(); m];
        for &[a, b, c] in actual.keys() {
            // Each off-diagonal entry is squared with its two endpoints.
            if a != c && (a == b || b == c) {
                let v = if a == b { c } else { a };
                if diag.contains(&b) || !diag.contains(&v) {
                    return Ok(None);
                }
                ends[b].insert(v);
            }
        }
        for &i in &diag {
            if actual.remove(&[i; 3]) != Some(1) {
                return Ok(None);
            }
        }
        if m != n {
            let mut edges = BTreeMap::new();
            for (i, pair) in ends.into_iter().enumerate() {
                if diag.contains(&i) {
                    continue;
                }
                let mut it = pair.into_iter();
                let (Some(a), Some(b), None) = (it.next(), it.next(), it.next()) else {
                    return Ok(None);
                };
                if edges.insert((a, b), i).is_some() {
                    return Ok(None);
                }
                for v in [a, b] {
                    let mut t = [v, i, i];
                    t.sort_unstable();
                    if actual.remove(&t) != Some(3) {
                        return Ok(None);
                    }
                }
            }
            // Distinct pairs of diagonal axes exhaust the complete graph.
            let labels = diag.iter().copied().collect::<Vec<_>>();
            for (i, &x) in labels.iter().enumerate() {
                for (j, &y) in labels.iter().enumerate().skip(i + 1) {
                    for &z in &labels[j + 1..] {
                        let mut t = [edges[&(x, y)], edges[&(x, z)], edges[&(y, z)]];
                        t.sort_unstable();
                        if actual.remove(&t) != Some(6) {
                            return Ok(None);
                        }
                    }
                }
            }
        }
        if !actual.is_empty() {
            return Ok(None);
        }
        // On the centered sphere, at an extremum of the cubic the
        // multipliers force each entry to be a root of one quadratic.
        // For multiplicities k,n-k the squared value is
        // s³ (n²/(k(n-k)) - 4)/n. Its maximum occurs at k=1.
        let q = Q::new(Int::from(s), Int::from(n * (n - 1)));
        let value = integer(s).pow(2) * &q * Int::from((n - 2) * (n - 2));
        let root = |t: Q| {
            crate::goal::rational_root(&t).map_or_else(|| format!("sqrt({t})"), |v| v.to_string())
        };
        let mut v = vec!["0".to_owned(); m];
        for (i, &x) in diag.iter().enumerate() {
            v[x] = if i == 0 {
                root(&q * Int::from((n - 1) * (n - 1)))
            } else {
                format!("-{}", root(q.clone()))
            };
        }
        Ok(Some(Answer::Extremum {
            identity: Some(Identity::CenteredTrace),
            weights: vec![],
            example: p.vars.iter().cloned().zip(v).collect(),
            value: value.to_string(),
        }))
    }
}

type Cubic = BTreeMap<[usize; 3], i128>;

impl Graph {
    // Collect ordered terms as a symmetric tensor. In square coordinates
    // use a final constant axis for the missing powers.
    fn cubic(&self, root: usize, squares: bool, left: &mut usize) -> Result<Option<Cubic>> {
        let mut terms = Cubic::new();
        let mut stack = vec![(root, 1i128)];
        while let Some((id, sign)) = stack.pop() {
            spend(left, 1)?;
            if let Node::Binary(op @ ('+' | '-'), a, b) = self.nodes[id] {
                stack.extend([(a, sign), (b, if op == '+' { sign } else { -sign })]);
                continue;
            }
            let mut vars = vec![];
            let mut c = sign;
            let mut factors = vec![id];
            while let Some(u) = factors.pop() {
                spend(left, 1)?;
                match self.nodes[u] {
                    Node::Binary('*', a, b) => factors.extend([a, b]),
                    Node::Binary('-', a, b) if matches!(self.nodes[a], Node::Num(0)) => {
                        let Some(v) = c.checked_neg() else {
                            return Ok(None);
                        };
                        c = v;
                        factors.push(b);
                    }
                    Node::Num(q) => {
                        let Some(v) = c.checked_mul(q) else {
                            return Ok(None);
                        };
                        c = v;
                    }
                    Node::Var(x) => vars.push(x),
                    Node::Power(a, k @ 1..=6) => {
                        let Some(x) = self.variable(a) else {
                            return Ok(None);
                        };
                        vars.extend(std::iter::repeat_n(x, k as usize));
                    }
                    _ => return Ok(None),
                }
                if vars.len() > 6 {
                    return Ok(None);
                }
            }
            vars.sort_unstable();
            if squares {
                if vars.len() % 2 != 0 || vars.chunks_exact(2).any(|p| p[0] != p[1]) {
                    return Ok(None);
                }
                vars = vars.into_iter().step_by(2).collect();
                vars.resize(3, self.domains.len());
            }
            let Ok(key) = <[usize; 3]>::try_from(vars) else {
                return Ok(None);
            };
            let entry = terms.entry(key).or_default();
            let Some(sum) = entry.checked_add(c) else {
                return Ok(None);
            };
            *entry = sum
        }
        terms.retain(|_, v| *v != 0);
        Ok(Some(terms))
    }

    pub(in crate::goal) fn support_candidate(&self) -> bool {
        self.rows.is_empty()
            && self.distinct.is_empty()
            && self.domains.len() >= 2
            && self.domains.iter().all(|d| *d == Domain::Real)
            && self
                .nodes
                .iter()
                .any(|t| matches!(t, Node::Power(_, 4 | 6)))
    }

    // Fix one extra square at one. On a simplex vary two positive
    // entries at fixed sum. A symmetric cubic is affine in the product.
    // If an extremum has unequal positive entries, it is constant along
    // that segment. An extremizer of least support therefore has equal
    // nonzero entries. Check every support including the boundary.
    pub(in crate::goal::input::factored) fn cubic_support(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if !matches!(p.task, Goal::Minimum | Goal::Maximum) || !self.support_candidate() {
            return Ok(None);
        }
        let Some(mut t) = self.cubic(self.target, true, left)? else {
            return Ok(None);
        };
        let m = self.domains.len();
        let n = m + 1;
        spend(left, t.len() + n)?;
        let constant = t.remove(&[m; 3]).unwrap_or_default();
        let mut coefficients = [None; 3];
        let mut counts = [0usize; 3];
        for ([x, y, z], q) in t {
            let j = usize::from(x != y) + usize::from(y != z);
            if coefficients[j].replace(q).is_some_and(|c| c != q) {
                return Ok(None);
            }
            counts[j] += 1;
        }
        let expected = [n - 1, n * (n - 1), n * (n - 1) * (n - 2) / 6];
        if counts
            .into_iter()
            .zip(expected)
            .any(|(a, b)| a != 0 && a != b)
        {
            return Ok(None);
        }
        let [a, b, c] = coefficients.map(|x| Int::from(x.unwrap_or_default()));
        let mut width = None;
        for k in 1..=n {
            let v = &a * k + &b * (k * (k - 1)) + &c * (k * (k - 1) * k.saturating_sub(2) / 6);
            if v.is_zero() {
                width = Some(k)
            } else if v.is_positive() != (p.task == Goal::Minimum) {
                return Ok(None);
            }
        }
        let Some(k) = width else { return Ok(None) };
        let x = (1..n).map(|i| integer(u8::from(i < k))).collect::<Vec<_>>();
        let value = integer(Int::from(constant) - a);
        if !self.attained(&x, &value, left)? {
            return Ok(None);
        }
        Ok(Some(Self::answer(p, Identity::CubicSupport, value, x)))
    }
}
