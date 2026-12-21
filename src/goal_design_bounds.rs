//! Delsarte bounds in the zonal basis P_i(1)=1. Every total sum of
//! P_i over a spherical Gram matrix is nonnegative by the addition
//! theorem. For equality all positive nonconstant terms must vanish.
use super::{q, rational, Field, Meter, Result, Sphere, Statistic, Q};
use num_traits::{One, Signed, Zero};

type Distribution = [(Field, usize)];

// Include the diagonal and both orientations, with no numerical
// tolerance. A zero total certifies vanishing of every harmonic there.
fn vanishing(s: &Sphere, dist: &Distribution, max: usize) -> Vec<bool> {
    let d = s.dimension;
    let mut total = vec![Field::number(q(s.count)); max + 1];
    for (x, n) in dist {
        let mut a = Field::constant(1);
        let mut b = x.clone();
        let k = q(2 * n);
        for (i, u) in total.iter_mut().enumerate().skip(1) {
            *u = u.add(&b.scale(&k));
            let next = x
                .mul(&b)
                .scale(&q(2 * i + d - 2))
                .sub(&a.scale(&q(i)))
                .scale(&q(i + d - 2).recip());
            a = b;
            b = next;
        }
    }
    total.iter().map(|x| *x == Field::constant(0)).collect()
}

fn zonal(d: usize, poly: &[Q]) -> Vec<Q> {
    let mut out = vec![];
    for c in poly.iter().rev() {
        let mut next = vec![Q::zero(); out.len() + 1];
        next[0] = c.clone();
        for (j, a) in out.iter().enumerate() {
            if j == 0 {
                next[1] += a;
            } else {
                let b = a / q(2 * j + d - 2);
                next[j - 1] += &b * q(j);
                next[j + 1] += b * q(j + d - 2);
            }
        }
        out = next;
    }
    out
}

// Single endpoint roots, double interior roots. If the upper
// endpoint is absent this polynomial is nonnegative on [-1,1].
fn contact(dist: &Distribution, upper: Option<&Q>) -> Option<Vec<Q>> {
    let mut p = vec![Field::constant(1)];
    for (x, _) in dist {
        let endpoint =
            *x == Field::constant(-1) || upper.is_some_and(|s| x.real().as_ref() == Some(s));
        for _ in 0..if endpoint { 1 } else { 2 } {
            let mut next = vec![Field::constant(0); p.len() + 1];
            for (i, c) in p.iter().enumerate() {
                next[i] = next[i].sub(&x.mul(c));
                next[i + 1] = next[i + 1].add(c);
            }
            p = next;
        }
    }
    p.iter().map(Field::real).collect()
}

fn rigid(s: &Sphere, dist: &Distribution) -> Result<bool> {
    let upper = rational(&s.upper)?;
    if s.strict
        || upper <= -Q::one()
        || upper >= Q::one()
        || !dist.iter().any(|(x, _)| x.real().as_ref() == Some(&upper))
    {
        return Ok(false);
    }
    let Some(p) = contact(dist, Some(&upper)) else {
        return Ok(false);
    };
    let c = zonal(s.dimension, &p);
    // F<=0 on the allowed interval. At equality the zeros of F
    // support all distinct pairs. The first m moments then determine
    // their multiplicities by Vandermonde invertibility.
    Ok(c.iter().all(|v| !v.is_negative())
        && c[..dist.len()].iter().all(|v| v.is_positive())
        && p.iter().sum::<Q>() == &c[0] * q(s.count))
}

fn linear_factor(a: &[Q], positive: bool) -> Vec<Q> {
    let mut out = vec![Q::zero(); a.len() + 1];
    for (i, c) in a.iter().enumerate() {
        out[i] += c;
        if positive {
            out[i + 1] += c;
        } else {
            out[i + 1] -= c;
        }
    }
    out
}

// Seek h=(1-P*g)/(1-t). P is the contact polynomial and g a
// nonnegative combination of (1+t)^j(1-t)^(k-j). Normalization
// at one removes the pole. Only coefficients whose moments vanish
// may carry positive weight in the lower bound.
fn support(s: &Sphere, dist: &Distribution, zero: &[bool], m: &mut Meter) -> Result<bool> {
    let Some(p) = contact(dist, None) else {
        return Ok(false);
    };
    for k in 0..=dist.len() {
        let degree = p.len() + k - 2;
        let free = zero[1..=degree].iter().filter(|&&b| b).count();
        let width = k + 1 + free;
        m.usage
            .table(m.live + 3 * (degree + 1) * (width + 1) * size_of::<Q>())?;
        m.spend((k + 1) * (degree + 2).pow(2))?;
        let mut rows = vec![vec![Q::zero(); width + 1]; degree + 1];
        rows[0][width] = Q::one();
        for j in 0..=k {
            let mut a = p.clone();
            for i in 0..k {
                a = linear_factor(&a, i < j);
            }
            let mut v = a.iter().sum::<Q>();
            rows[0][j] = v.clone();
            let h = a[..a.len() - 1]
                .iter()
                .map(|x| {
                    v -= x;
                    v.clone()
                })
                .collect::<Vec<_>>();
            for (i, c) in zonal(s.dimension, &h).into_iter().enumerate().skip(1) {
                rows[i][j] = c;
            }
        }
        let mut slack = k + 1;
        for i in 1..=degree {
            if zero[i] {
                rows[i][slack] = -Q::one();
                slack += 1;
            }
        }
        let before = m.usage.limits.work - m.work;
        let mut left = before;
        let found = crate::goal::input::cone(&rows, &mut left);
        m.spend(before - left)?;
        if found?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn certify(
    s: &Sphere,
    dist: &Distribution,
    scale: &Q,
    m: &mut Meter,
) -> Result<Option<Q>> {
    let (n, d) = (s.count, s.dimension);
    m.spend(1 + dist.len().pow(2))?;
    match &s.stat {
        Statistic::Coherence => {
            let limit = q(n.saturating_sub(d)) / q(d * (n - 1));
            // tr(G^2) >= tr(G)^2/d. Check every off-diagonal entry.
            Ok(dist
                .iter()
                .all(|(x, _)| x.mul(x).real() == Some(limit.clone()))
                .then(|| limit * scale * scale))
        }
        Statistic::Frequency(t) => {
            if !rigid(s, dist)? {
                return Ok(None);
            }
            let x = Field::number(rational(t)?);
            Ok(Some(q(dist
                .iter()
                .filter(|(y, _)| *y == x)
                .map(|(_, n)| *n)
                .sum::<usize>())))
        }
        _ => {
            if dist.iter().any(|(x, _)| *x == Field::constant(1)) {
                return Ok(None);
            }
            let zeros = vanishing(s, dist, 3 * dist.len());
            // A sharp configuration minimizes all completely monotone
            // potentials, including -log(t) up to an additive constant.
            let sharp = zeros[1..2 * dist.len()].iter().all(|&b| b);
            if !sharp && !(matches!(s.stat, Statistic::Energy(1)) && support(s, dist, &zeros, m)?) {
                return Ok(None);
            }
            let mut value = if matches!(s.stat, Statistic::DistanceProduct) {
                Field::constant(1)
            } else {
                Field::constant(0)
            };
            for (x, k) in dist {
                let gap = Field::constant(1).sub(x).scale(&(scale + scale));
                if let Statistic::Energy(power) = s.stat {
                    value = value.add(&gap.inverse()?.pow(power as usize).scale(&q(*k)));
                } else {
                    value = value.mul(&gap.pow(*k));
                }
            }
            Ok(value.real())
        }
    }
}
