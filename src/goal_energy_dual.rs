//! Certify an energy dual on the zero-sum unit sphere. Rays span the
//! ordered chamber. Every accepted cone has either a strict Taylor bound
//! or the local inequality at a two-level contact. See docs/reference.md.
#[path = "goal_dyadic.rs"]
mod interval;
pub(super) fn prove(n: usize, left: &mut usize) -> bool {
    Dual::new(n).and_then(|d| d.cover(left)).is_some()
}

use interval::{int, I, ONE_I as ONE, ZERO};
type Ray = Vec<I>;
fn dot(x: &[I], y: &[I]) -> I {
    x.iter().zip(y).fold(ZERO, |a, (&b, &c)| a + b * c)
}
fn norm(x: &[I]) -> I {
    x.iter().fold(ZERO, |a, &b| a + b.sq()).sqrt()
}
fn normalize(mut v: Ray) -> Option<Ray> {
    let d = norm(&v);
    if !d.positive() {
        return None;
    }
    for a in &mut v {
        *a = *a / d;
    }
    Some(v)
}
fn ray(n: usize, k: usize) -> Option<Ray> {
    normalize(
        (0..n)
            .map(|i| if i < k { int(n - k) } else { -int(k) })
            .collect(),
    )
}
struct Dual {
    n: usize,
    a: I,
    b: I,
    c: I,
    goal: I,
    local_sq: I,
    star: Ray,
}
fn contact(p: I) -> (I, I) {
    let f = ((p - ONE) / (int(2) * p)).sqrt();
    (f, (f * f) * f)
}
fn curvature(w: I, dx: I, dy: I, a: I, r: I) -> I {
    let low = w - r * (dx.sq() + dy.sq()).sqrt() + a * r.sq() / int(2);
    let z = low.max(ONE / int(8)).cbrt();
    ONE / (int(3) * z.sq().sq() * z)
}
impl Dual {
    fn new(n: usize) -> Option<Self> {
        let k = n / 2;
        let (p, q) = (int(k), int(n - k));
        let star = ray(n, k)?;
        let (x, y) = (star[0], star[k]);
        let gap = x - y;
        let (fp, u) = contact(p);
        let (fq, v) = contact(q);
        let cross = (ONE / int(2)).sqrt();
        let w = cross / int(2);
        // Interpolate f' at both within-block angles and at orthogonality.
        let a = (u + v - int(2) * w) / gap.sq();
        let b = (u - w) / gap - a * x;
        let c = u - int(2) * b * x - a * x.sq();
        if !(-a).positive() || !c.positive() {
            return None;
        }
        let goal = p * (p - ONE) / int(2) * fp + q * (q - ONE) / int(2) * fq + p * q * cross;
        let (dx, dy) = (b + a * x, b + a * y);
        // Halve a candidate radius until the quadratic gain dominates
        // the curvature remainder in all zero-sum tangent directions.
        let mut r = ONE;
        loop {
            let mp = curvature(u, dx, dx, a, r);
            let mq = curvature(v, dy, dy, a, r);
            let mx = curvature(w, dx, dy, a, r);
            let cp = mp * dx.sq() * (p - int(2)) + mx * q * dy.sq();
            let cq = mq * dy.sq() * (q - int(2)) + mx * p * dx.sq();
            let cs = mp * dx.sq() + mq * dy.sq() - int(2) * mx * dx * dy;
            let ratio = r.sq() / (int(4) * gap.sq());
            let main = -a * q / (q - ONE);
            let correction = -a * (ONE / (p - ONE) + ONE / (q - ONE)) * ratio;
            let loss = ((cp.max(cq) + cs * ratio).sqrt()
                - a * (mp.max(mq).max(mx) / int(2)).sqrt() * r)
                .sq();
            if (main - correction - loss).positive() {
                break;
            }
            let next = r / int(2);
            if !(r - next).positive() {
                return None;
            }
            r = next;
        }
        Some(Self {
            n,
            a,
            b,
            c,
            goal,
            star,
            local_sq: r.sq(),
        })
    }
    fn near(&self, cell: &[Ray]) -> bool {
        let inside = |d: I| (self.local_sq - int(2) * (ONE - d)).positive();
        cell.iter().all(|v| inside(dot(v, &self.star)))
            || cell.iter().all(|v| {
                inside(
                    v.iter()
                        .rev()
                        .zip(&self.star)
                        .fold(ZERO, |t, (&x, &y)| t - x * y),
                )
            })
    }
    fn test(&self, x: &[I], r: I, b: I) -> bool {
        let n = self.n;
        let a = self.a;
        let mut value = -(int(n) * self.c + a) / int(2);
        let mut g = vec![ZERO; n];
        for i in 0..n {
            for j in 0..i {
                let w = self.c + b * (x[i] + x[j]) + a * x[i] * x[j];
                let z = w.max(ONE / int(8)).cbrt();
                let slope = ONE / (int(2) * z.sq()) - ONE;
                value = value + z + w * slope;
                g[i] = g[i] + slope * (b + a * x[j]);
                g[j] = g[j] + slope * (b + a * x[i]);
            }
        }
        // Remove the normal components. On the unit sphere the radial
        // derivative contributes exactly -lambda * distance²/2.
        let lambda = dot(&g, x);
        let avg = g.iter().fold(ZERO, |t, &v| t + v) / int(n);
        for (gi, &xi) in g.iter_mut().zip(x) {
            *gi = *gi - avg - lambda * xi;
        }
        let bound = (int(2) * (a.sq() + int(n) * b.sq())).sqrt() - a * r / int(2).sqrt();
        let loss = (lambda - a * int(n - 1) + int(32) / int(3) * bound.sq()).max(ZERO);
        (value - self.goal - r * norm(&g) - loss * r.sq() / int(2)).positive()
    }
    fn cover(&self, left: &mut usize) -> Option<()> {
        let n = self.n;
        let mut stack = vec![(1..n).map(|i| ray(n, i)).collect::<Option<Vec<_>>>()?];
        while let Some(mut cell) = stack.pop() {
            // A full cone tests two orientations over all pairs. Charge
            // the square of the number of labels even for a contact cap.
            if *left < n * n {
                *left = 0;
                return None;
            }
            *left -= n * n;
            if self.near(&cell) {
                continue;
            }
            let x = normalize(
                (0..n)
                    .map(|i| cell.iter().fold(ZERO, |s, v| s + v[i]))
                    .collect(),
            )?;
            let radius_sq = cell
                .iter()
                .fold(ZERO, |s, v| s.max(int(2) * (ONE - dot(&x, v))));
            if !(int(2) - radius_sq).positive() {
                return None;
            }
            let r = radius_sq.sqrt();
            if self.test(&x, r, self.b) || self.test(&x, r, -self.b) {
                continue;
            }
            let (mut best, mut s, mut t) = (i128::MAX, 0, 0);
            for i in 0..cell.len() {
                for j in 0..i {
                    let d = dot(&cell[i], &cell[j]).midpoint_key();
                    if d < best {
                        best = d;
                        s = i;
                        t = j;
                    }
                }
            }
            // Replacing either endpoint by their normalized sum covers
            // the entire parent cone, regardless of how the edge was chosen.
            let mid = normalize(cell[s].iter().zip(&cell[t]).map(|(&x, &y)| x + y).collect())?;
            let mut other = cell.clone();
            cell[s] = mid.clone();
            other[t] = mid;
            stack.push(cell);
            stack.push(other);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equality_uses_a_proved_neighborhood_not_a_strict_bound() {
        for n in 4..=8 {
            let d = Dual::new(n).unwrap();
            let reverse = d.star.iter().rev().map(|&x| -x).collect::<Vec<_>>();
            assert!(d.near(std::slice::from_ref(&d.star)));
            assert!(d.near(std::slice::from_ref(&reverse)));
            assert!(!d.test(&d.star, ZERO, d.b));
            assert!(!d.test(&reverse, ZERO, -d.b));
            assert!(!d.near(&[ray(n, 1).unwrap(), d.star.clone()]));
        }
    }
}
