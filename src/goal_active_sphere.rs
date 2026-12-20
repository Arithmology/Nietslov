//! Infer a spherical code from pairwise distances activated by binary
//! variables. All selected points can be relabeled, so the largest
//! rewards go to the active sites. The witness includes inactive sites.
use super::{integer, spend, Answer, Domain, Graph, Int, Node, Result, Sphere};
use crate::{
    goal::{BoundIdentity as Identity, Goal, Problem},
    Rational as Q,
};
use num_traits::{ToPrimitive, Zero};
use std::collections::{BTreeMap, BTreeSet};

impl Graph {
    pub(in crate::goal) fn selection_candidate(&self) -> bool {
        matches!(self.nodes[self.target], Node::Binary('+', _, _))
            && self.distinct.is_empty()
            && self.domains.iter().all(|d| *d == Domain::Real)
            && self.rows.iter().any(|&(a, op, b)| {
                op == "=" && (self.variable(a).is_some() || self.variable(b).is_some())
            })
            && self
                .rows
                .iter()
                .any(|&(_, op, _)| matches!(op, ">=" | "<="))
    }

    pub(in crate::goal::input::factored::attainment) fn active_sphere(
        &self,
        p: &Problem,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        if p.task != Goal::Maximum || !self.selection_candidate() {
            return Ok(None);
        }
        let mut weights = BTreeMap::new();
        for t in self.split(self.target, '+', left)? {
            let (x, w) = match (&self.nodes[t], self.variable(t)) {
                (_, Some(x)) => (x, 1),
                (Node::Binary('*', a, b), _) => match (&self.nodes[*a], &self.nodes[*b]) {
                    (Node::Var(v), Node::Num(w)) | (Node::Num(w), Node::Var(v)) if *w > 0 => {
                        (*v, *w)
                    }
                    _ => return Ok(None),
                },
                _ => return Ok(None),
            };
            *weights.entry(x).or_insert_with(Int::zero) += Int::from(w);
        }
        let mut levels = vec![];
        let mut bounds = vec![];
        let mut labels = vec![];
        let mut bits = BTreeSet::new();
        let mut separation = None;
        for (i, &(a, op, b)) in self.rows.iter().enumerate() {
            spend(left, 1)?;
            if let Some(level) = self.level(i) {
                levels.push(level);
                continue;
            }
            if op == "=" {
                let (x, t) = if let Some(x) = self.variable(a) {
                    (x, b)
                } else if let Some(x) = self.variable(b) {
                    (x, a)
                } else {
                    return Ok(None);
                };
                if self.product_axes(t) != Some((x, x)) || !bits.insert(x) {
                    return Ok(None);
                }
                continue;
            }
            let (id, gate) = match op {
                ">=" => (a, b),
                "<=" => (b, a),
                _ => return Ok(None),
            };
            let mut vars = vec![];
            let mut factor = 1i128;
            for t in self.split(gate, '*', left)? {
                match self.nodes[t] {
                    Node::Var(x) if weights.contains_key(&x) => vars.push(x),
                    Node::Num(s) if s > 0 => {
                        let Some(v) = factor.checked_mul(s) else {
                            return Ok(None);
                        };
                        factor = v;
                    }
                    _ => return Ok(None),
                }
            }
            if vars.len() != 2
                || vars[0] == vars[1]
                || separation.replace(factor).is_some_and(|s| s != factor)
            {
                return Ok(None);
            }
            bounds.push(id);
            labels.push((1u128 << vars[0]) | (1u128 << vars[1]));
        }
        if bits.len() < 3 || bits.len() != levels.len() || !bits.iter().eq(weights.keys()) {
            return Ok(None);
        }
        let Some(s) = self.coordinates(levels, bounds, &bits, left)? else {
            return Ok(None);
        };
        let mut choices = vec![u128::MAX; s.n];
        for (&(a, b), mask) in s.edges.iter().zip(labels) {
            choices[a] &= mask;
            choices[b] &= mask;
        }
        let mut sites = BTreeSet::new();
        let mut priority = vec![];
        for (i, v) in choices.into_iter().enumerate() {
            if !v.is_power_of_two() || !sites.insert(v) {
                return Ok(None);
            }
            let x = v.trailing_zeros() as usize;
            priority.push((weights[&x].clone(), x, i));
        }
        priority.sort_unstable_by(|a, b| b.cmp(a));
        let spacing = Q::new(Int::from(separation.unwrap()), Int::from(s.radius_squared));
        let Some((code, id)) = s.code(&spacing) else {
            return Ok(None);
        };
        if !code.valid(&spacing, left)? {
            return Ok(None);
        }
        let mut example = BTreeMap::new();
        let mut value = Int::zero();
        for (i, (w, b, site)) in priority.into_iter().enumerate() {
            let active = i < code.points.len();
            if active {
                value += w;
            }
            example.insert(p.vars[b].clone(), u8::from(active).to_string());
            let point = &code.points[if active { i } else { 0 }];
            for (j, &x) in s.points[site].iter().enumerate() {
                let q =
                    &code.scale[j] * Int::from(s.radius_squared) * Int::from(point[j] * point[j]);
                let root = crate::goal::rational_root(&q)
                    .map_or_else(|| format!("sqrt({q})"), |v| v.to_string());
                example.insert(
                    p.vars[x].clone(),
                    if point[j] < 0 {
                        format!("-{root}")
                    } else {
                        root
                    },
                );
            }
        }
        Ok(Some(Answer::Extremum {
            identity: Some(id),
            weights: vec![],
            value: value.to_string(),
            example,
        }))
    }
}

// Coordinate j is an integer multiple of sqrt(scale[j]). Every dot
// product and distance check therefore stays rational.
struct Code {
    scale: Vec<Q>,
    points: Vec<Vec<i32>>,
}
impl Code {
    fn valid(&self, gap: &Q, left: &mut usize) -> Result<bool> {
        for (i, p) in self.points.iter().enumerate() {
            spend(left, (i + 1) * self.scale.len())?;
            let norm = |q: Option<&Vec<i32>>| {
                self.scale
                    .iter()
                    .enumerate()
                    .map(|(j, s)| s * Int::from((p[j] - q.map_or(0, |v| v[j])).pow(2)))
                    .sum::<Q>()
            };
            if norm(None) != integer(1) || self.points[..i].iter().any(|q| norm(Some(q)) < *gap) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn simplex(d: usize, m: usize) -> Self {
        let mut points = vec![vec![0; d]; m];
        let mut scale = vec![integer(1); d];
        if m == 1 {
            points[0][0] = 1;
        }
        // An orthogonal basis of the centered hyperplane.
        for k in 1..m {
            scale[k - 1] = integer(m) / integer((m - 1) * k * (k + 1));
            for row in &mut points[..k] {
                row[k - 1] = 1;
            }
            points[k][k - 1] = -(k as i32);
        }
        Self { scale, points }
    }
}
impl Sphere {
    fn code(&self, gap: &Q) -> Option<(Code, Identity)> {
        let (n, d) = (self.n, self.d);
        let mut id = Identity::SphericalSelection;
        let mut code = if *gap > integer(2) {
            // Negative mutual products imply at most d+1 vectors by
            // affine dependence. The squared sum gives m(gap-2)<=gap.
            let m = (gap / (gap - integer(2)))
                .to_integer()
                .to_usize()
                .unwrap_or(n)
                .min(n)
                .min(d + 1);
            Code::simplex(d, m)
        } else if n <= 2 * d || d == 1 || *gap > integer(1) {
            // For inner products t<=s, t^2 <= s+(s-1)t off the
            // diagonal. Sum and use tr(G^2)>=m^2/d and sum(G)>=0.
            let s = integer(1) - gap / integer(2);
            let denominator = integer(1) / integer(d) - s;
            if n > 2 * d && (denominator <= Q::zero() || gap / denominator >= integer(2 * d + 1)) {
                return None;
            }
            let mut points = vec![];
            for j in 0..d {
                for sign in [-1, 1] {
                    let mut v = vec![0; d];
                    v[j] = sign;
                    points.push(v);
                }
            }
            Code {
                scale: vec![integer(1); d],
                points,
            }
        } else if d == 2 {
            // A triangle and its antipodes. At unit separation each
            // consecutive arc has angle at least pi/3.
            let mut code = Code::simplex(d, d + 1);
            let opposite: Vec<_> = code
                .points
                .iter()
                .map(|v| v.iter().map(|x| -x).collect())
                .collect();
            code.points.extend(opposite);
            if n > code.points.len() && (*gap != integer(1) || code.points.len() != 6) {
                return None;
            }
            code
        } else {
            // The normalized roots of D_d. In dimensions three and
            // four the kissing theorems prove optimality at contact.
            let mut points = vec![];
            'outer: for i in 0..d {
                for j in 0..i {
                    for x in [-1, 1] {
                        for y in [-1, 1] {
                            let mut v = vec![0; d];
                            v[i] = x;
                            v[j] = y;
                            points.push(v);
                            if points.len() == n {
                                break 'outer;
                            }
                        }
                    }
                }
            }
            if n > points.len() {
                if *gap != integer(1) || !matches!(d, 3 | 4) || points.len() != 2 * d * (d - 1) {
                    return None;
                }
                id = Identity::KissingBound { dimension: d };
            }
            Code {
                scale: vec![integer(1) / integer(2); d],
                points,
            }
        };
        code.points.truncate(n);
        Some((code, id))
    }
}
