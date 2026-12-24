//! Sparse polynomials over the rationals, for eliminating coordinates.
//! A product costs one unit for every 64 pairs of terms.
use super::{feasible::charge, Int, Terms, Q};
use crate::Result;
use num_integer::Integer;
use num_traits::{One, Zero};
use std::collections::BTreeMap;

/// A substitution stops once a partial result has more terms.
const LONG: usize = 4096;

pub(super) type Sparse = BTreeMap<Vec<usize>, Q>;

pub(super) fn read(p: &Terms) -> Sparse {
    p.iter()
        .map(|(m, c)| (m.clone(), Q::from_integer(c.clone())))
        .collect()
}

pub(super) fn fraction(p: &Terms, den: &Int) -> Sparse {
    p.iter()
        .map(|(m, c)| (m.clone(), Q::new(c.clone(), den.clone())))
        .collect()
}

pub(super) fn constant(n: usize, c: Q) -> Sparse {
    Sparse::from([(vec![0; n], c)])
}

/// Integer coefficients without a common factor. The sign stays.
pub(super) fn integral(p: &Sparse) -> Terms {
    let den = p.values().fold(Int::one(), |a, c| a.lcm(c.denom()));
    let whole = |c: &Q| (c * &den).to_integer();
    let common = p.values().fold(Int::zero(), |a, c| a.gcd(&whole(c)));
    let terms = p.iter().filter(|(_, c)| !c.is_zero());
    terms
        .map(|(m, c)| (m.clone(), whole(c) / &common))
        .collect()
}

pub(super) fn times(a: &Sparse, b: &Sparse, left: &mut usize) -> Result<Sparse> {
    charge(left, a.len() * b.len() / 64)?;
    let mut out = Sparse::new();
    for (m, c) in a {
        for (n, d) in b {
            let m = m.iter().zip(n).map(|(a, b)| a + b).collect();
            *out.entry(m).or_default() += c * d;
        }
    }
    out.retain(|_, c| !c.is_zero());
    Ok(out)
}

pub(super) fn add(a: &mut Sparse, b: Sparse) {
    for (m, c) in b {
        *a.entry(m).or_default() += c;
    }
    a.retain(|_, c| !c.is_zero());
}

/// The coefficients of the powers of one coordinate.
pub(super) fn powers(p: &Sparse, axis: usize) -> BTreeMap<usize, Sparse> {
    let mut out: BTreeMap<usize, Sparse> = BTreeMap::new();
    for (m, c) in p {
        let mut m = m.clone();
        let k = std::mem::take(&mut m[axis]);
        out.entry(k).or_default().insert(m, c.clone());
    }
    out
}

/// Put -b/a for a coordinate and multiply by the k-th power of a, where
/// k is the degree in that coordinate. None if the result grows too long.
pub(super) fn replace(
    p: &Sparse,
    axis: usize,
    a: &Sparse,
    b: &Sparse,
    left: &mut usize,
) -> Result<Option<(Sparse, usize)>> {
    let parts = powers(p, axis);
    let k = parts.keys().last().copied().unwrap_or(0);
    let minus = b.iter().map(|(m, c)| (m.clone(), -c)).collect();
    let mut out = Sparse::new();
    let mut scale: Option<Sparse> = None;
    for j in (0..=k).rev() {
        out = times(&out, &minus, left)?;
        if let Some(c) = parts.get(&j) {
            let term = match &scale {
                Some(s) => times(c, s, left)?,
                None => c.clone(),
            };
            add(&mut out, term);
        }
        if j > 0 {
            scale = Some(match scale {
                Some(s) => times(&s, a, left)?,
                None => a.clone(),
            });
        }
        if out.len() > LONG || scale.as_ref().is_some_and(|s| s.len() > LONG) {
            return Ok(None);
        }
    }
    Ok(Some((out, k)))
}

/// The coordinates that occur, as a set of bits.
pub(super) fn occurs<'a>(powers: impl IntoIterator<Item = &'a Vec<usize>>) -> u64 {
    powers.into_iter().fold(0, |mask, m| {
        let used = m.iter().enumerate().filter(|(_, k)| **k != 0);
        used.fold(mask, |mask, (i, _)| mask | 1 << i)
    })
}
