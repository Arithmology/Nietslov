//! Recover a common Euclidean coordinate system before replacing a complete
//! set of squared distances by inner products. Gram witnesses need no choice
//! of orientation, even when no rational coordinates attain the bound.
use super::{integer, spend, Answer, Domain, Graph, Int, Node, Result};
use std::collections::BTreeSet;

#[path = "goal_active_sphere.rs"]
mod active_sphere;
#[path = "goal_energy.rs"]
mod energy;
#[path = "goal_projector.rs"]
mod projector;
#[path = "goal_gram_volume.rs"]
mod volume;

struct Sphere {
    n: usize,
    d: usize,
    radius_squared: i128,
    points: Vec<Vec<usize>>,
    edges: Vec<(usize, usize)>,
}

impl Graph {
    fn sphere(&self, left: &mut usize) -> Result<Option<Sphere>> {
        let Node::Var(t) = self.nodes[self.target] else {
            return Ok(None);
        };
        if !self.distinct.is_empty()
            || self.domains.iter().enumerate().any(|(i, d)| {
                *d != Domain::Real
                    && !(i == t && matches!(d, Domain::Positive | Domain::Nonnegative))
            })
        {
            return Ok(None);
        }
        let mut levels = vec![];
        let mut bounds = vec![];
        for (i, &(a, op, b)) in self.rows.iter().enumerate() {
            spend(left, 1)?;
            if let Some((id, r)) = self.level(i) {
                levels.push((id, r));
            } else {
                let (lo, hi) = match op {
                    ">=" | ">" => (b, a),
                    "<=" | "<" => (a, b),
                    _ => return Ok(None),
                };
                if hi == self.target && self.nodes[lo] == Node::Num(0) {
                    continue;
                }
                if lo != self.target || matches!(op, ">" | "<") {
                    return Ok(None);
                }
                bounds.push(hi);
            }
        }
        self.coordinates(levels, bounds, &BTreeSet::from([t]), left)
    }

    fn coordinates(
        &self,
        levels: Vec<(usize, i128)>,
        bounds: Vec<usize>,
        aux: &BTreeSet<usize>,
        left: &mut usize,
    ) -> Result<Option<Sphere>> {
        let mut sizes = vec![];
        let mut owner = vec![None; self.domains.len()];
        let mut radius = None;
        for (id, r) in levels {
            if radius.replace(r).is_some_and(|s| s != r) {
                return Ok(None);
            }
            let point = self.split(id, '+', left)?;
            for &term in &point {
                let Node::Power(j, 2) = self.nodes[term] else {
                    return Ok(None);
                };
                let Node::Var(v) = self.nodes[j] else {
                    return Ok(None);
                };
                if self.domains[v] != Domain::Real
                    || aux.contains(&v)
                    || owner[v].replace(sizes.len()).is_some()
                {
                    return Ok(None);
                }
            }
            sizes.push(point.len());
        }
        let Some(radius_squared) = radius else {
            return Ok(None);
        };
        let n = sizes.len();
        let d = sizes[0];
        if n < 2
            || n * d + aux.len() != owner.len()
            || sizes.iter().any(|&k| k != d)
            || bounds.len() != n * (n - 1) / 2
        {
            return Ok(None);
        }
        // Edges to the first point label the axes. All other matchings
        // must agree with those labels, even if the terms were reordered.
        let mut axis: Vec<_> = (0..owner.len()).collect();
        let mut pairs = BTreeSet::new();
        let mut edges = vec![];
        let mut links = vec![];
        for id in bounds {
            let terms = self.split(id, '+', left)?;
            if terms.len() != d {
                return Ok(None);
            }
            let mut pair = None;
            let mut seen = BTreeSet::new();
            for term in terms {
                let Node::Power(j, 2) = self.nodes[term] else {
                    return Ok(None);
                };
                let Node::Binary('-', a, b) = self.nodes[j] else {
                    return Ok(None);
                };
                let (Node::Var(mut x), Node::Var(mut y)) = (&self.nodes[a], &self.nodes[b]) else {
                    return Ok(None);
                };
                if owner[x] > owner[y] {
                    std::mem::swap(&mut x, &mut y);
                }
                let (Some(i), Some(k)) = (owner[x], owner[y]) else {
                    return Ok(None);
                };
                if i == k
                    || !seen.insert(x)
                    || !seen.insert(y)
                    || pair.replace((i, k)).is_some_and(|p| p != (i, k))
                {
                    return Ok(None);
                }
                if i == 0 {
                    axis[y] = x;
                }
                links.push((x, y));
            }
            let Some(pair) = pair else { return Ok(None) };
            if !pairs.insert(pair) {
                return Ok(None);
            }
            edges.push(pair);
        }
        if links.iter().any(|&(x, y)| axis[x] != axis[y]) {
            return Ok(None);
        }
        let mut points = vec![vec![]; n];
        for (x, id) in owner.into_iter().enumerate() {
            if let Some(i) = id {
                points[i].push(x);
            }
        }
        for point in &mut points {
            point.sort_unstable_by_key(|&x| axis[x]);
        }
        Ok(Some(Sphere {
            points,
            edges,
            n,
            d,
            radius_squared,
        }))
    }

    pub(in crate::goal) fn packing(
        &self,
        left: &mut usize,
        replay: Option<&Answer>,
    ) -> Result<Option<Answer>> {
        if !matches!(self.nodes[self.target], Node::Var(_)) {
            return self.gram_volume(left);
        }
        let Some(Sphere {
            n,
            d,
            radius_squared,
            ..
        }) = self.sphere(left)?
        else {
            return Ok(None);
        };
        spend(left, n * n)?;
        let diameter_factor = integer(Int::from(radius_squared) * 2);
        let mut gram = vec![vec!["0".to_string(); n]; n];
        for (i, row) in gram.iter_mut().enumerate() {
            row[i] = "1".into();
        }
        let value = if n <= d + 1 {
            // The squared norm of the sum bounds the mean off-diagonal
            // product below by -1/(n-1). The centered simplex has rank n-1.
            let dot = (-integer(1) / integer(n - 1)).to_string();
            for (i, row) in gram.iter_mut().enumerate() {
                for (j, a) in row.iter_mut().enumerate() {
                    if i != j {
                        *a = dot.clone();
                    }
                }
            }
            (diameter_factor * integer(n) / integer(n - 1)).to_string()
        } else if n <= 2 * d {
            // An affine dependence splits into equal convex combinations
            // on disjoint supports. Their dot product cannot be negative.
            for i in d..n {
                gram[i][i - d] = "-1".into();
                gram[i - d][i] = "-1".into();
            }
            diameter_factor.to_string()
        } else if n == d * (d + 1) {
            // For s=1/sqrt(d+2), F(u)=(u+1)(u+s)^2(u-s).
            // Summing over ordered pairs gives at least n F(1), by
            // the moment inequalities proved in the API guide. Equality
            // with every off-diagonal u<s would force all u negative.
            let m = n / 2;
            let q = d + 2;
            let root = q.isqrt();
            let dot = if root * root == q {
                format!("1/{root}")
            } else {
                format!("1/sqrt({q})")
            };
            // Seek m lines with Gram matrix I+sS. The projection identity
            // certifies PSD and rank d, without extracting any coordinates.
            let Some(signs) = lines(m, d, replay, left)? else {
                return Ok(None);
            };
            for (i, row) in gram.iter_mut().enumerate() {
                for (j, x) in row.iter_mut().enumerate() {
                    let a = i % m;
                    let b = j % m;
                    let negative = (i / m != j / m) ^ (signs[a][b] < 0);
                    let magnitude = if a == b { "1" } else { &dot };
                    *x = if negative {
                        format!("-{magnitude}")
                    } else {
                        magnitude.to_owned()
                    };
                }
            }
            if root * root == q {
                (diameter_factor * integer(root - 1) / integer(root)).to_string()
            } else {
                format!("{diameter_factor}-{diameter_factor}/sqrt({q})")
            }
        } else {
            return Ok(None);
        };
        Ok(Some(Answer::GramExtremum { value, gram }))
    }
}

// S²=(m-1)I + λS implies (I+sS)²=(m/d)(I+sS). Symmetry and
// trace m then give exactly d positive eigenvalues, all equal to m/d.
fn lines(
    m: usize,
    d: usize,
    replay: Option<&Answer>,
    left: &mut usize,
) -> Result<Option<Vec<Vec<i32>>>> {
    let q = d + 2;
    let k = (m as i32 - 2 * d as i32) * q.isqrt() as i32;
    if (k != 0 && q.isqrt().pow(2) != q) || k % d as i32 != 0 {
        return Ok(None);
    }
    let lambda = k / d as i32;
    let mut s = vec![vec![0; m]; m];
    // Switching representatives fixes the first row to positive signs.
    let mut free = vec![];
    for i in 0..m {
        for j in i + 1..m {
            s[i][j] = 1;
            s[j][i] = 1;
            if i > 0 {
                free.push((i, j));
            }
        }
    }
    if let Some(Answer::GramExtremum { gram, .. }) = replay {
        if gram.len() != 2 * m || gram.iter().any(|row| row.len() != 2 * m) {
            return Ok(None);
        }
        for &(i, j) in &free {
            if gram[i][j].starts_with('-') {
                s[i][j] = -1;
                s[j][i] = -1;
            }
        }
        free.clear();
    }
    'candidates: loop {
        let mut valid = true;
        'rows: for i in 0..m {
            for j in i + 1..m {
                spend(left, m)?;
                let sum: i32 = s[i].iter().zip(&s[j]).map(|(x, y)| x * y).sum();
                if sum != lambda * s[i][j] {
                    valid = false;
                    break 'rows;
                }
            }
        }
        if valid {
            return Ok(Some(s));
        }
        // Flip the free edges as binary digits. Empty on replay.
        for &(i, j) in &free {
            s[i][j] *= -1;
            s[j][i] = s[i][j];
            if s[i][j] < 0 {
                continue 'candidates;
            }
        }
        return Ok(None);
    }
}
