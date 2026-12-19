//! Find an admissible point of the affine space already used to prove
//! constancy. Project inequalities onto its free parameters only.
use super::{Problem, Result, Test, Q};
use crate::linear;
use num_traits::{One, Signed, Zero};

pub(super) struct Constraint {
    // Homogeneous coordinates [1, t1, ..., tk]. Positive means allowed.
    pub(super) row: Vec<Q>,
    pub(super) strict: bool,
}

pub(super) fn charge(left: &mut usize, entries: usize) -> Result<()> {
    *left = left.checked_sub(entries).ok_or("budget exhausted")?;
    Ok(())
}

impl Problem {
    pub(in crate::goal) fn feasible_point(
        &self,
        origin: &[Q],
        directions: &[Vec<Q>],
        left: &mut usize,
    ) -> Result<Option<Vec<Q>>> {
        let mut rows = vec![];
        let width = directions.len() + 1;
        for g in &self.guards {
            // Integrality and disequality are checked on the actual point.
            if !matches!(g.test, Test::Positive | Test::Nonnegative) {
                continue;
            }
            charge(left, width * (g.terms.len() + 1))?;
            let mut row = vec![Q::zero(); width];
            for (m, c) in &g.terms {
                if m.iter().sum::<usize>() > 1 {
                    return Ok(None);
                }
                let c = Q::new(c.clone(), g.den.clone());
                if let Some(j) = m.iter().position(|&e| e == 1) {
                    row[0] += &c * &origin[j];
                    for (a, v) in row[1..].iter_mut().zip(directions) {
                        *a += &c * &v[j];
                    }
                } else {
                    row[0] += c;
                }
            }
            rows.push(Constraint {
                row,
                strict: matches!(g.test, Test::Positive),
            });
        }
        let mut t = vec![Q::zero(); width];
        t[0] = Q::one();
        if rows.is_empty()
            || !extend(rows, &mut t, left, 1, &mut |rows, _| {
                rows.iter()
                    .all(|c| c.row[0].is_positive() || (!c.strict && c.row[0].is_zero()))
            })?
        {
            return Ok(None);
        }
        let mut point = origin[..self.vars.len()].to_vec();
        for (x, v) in t[1..].iter().zip(directions) {
            for (a, b) in point.iter_mut().zip(v) {
                *a += x * b;
            }
        }
        // Witness search can never authorize a missing equation or guard.
        Ok((self.satisfies(&point) && self.admissible(&point, left)?).then_some(point))
    }
}

// Fourier–Motzkin elimination. Use the coordinate generating the fewest
// pairs. Constraints independent of that coordinate pass through once.
// Keep the first `fixed` columns for the caller. Any trailing columns
// past t.len() carry proof coefficients and never participate in a pivot.
pub(super) fn extend(
    rows: Vec<Constraint>,
    t: &mut [Q],
    left: &mut usize,
    fixed: usize,
    finish: &mut impl FnMut(&[Constraint], &mut [Q]) -> bool,
) -> Result<bool> {
    let n = t.len();
    let mut pivot = None;
    for j in fixed..n {
        let (mut lo, mut hi) = (0, 0);
        for c in &rows {
            let a = &c.row[j];
            lo += usize::from(a.is_positive());
            hi += usize::from(a.is_negative());
        }
        if lo + hi > 0 && pivot.is_none_or(|(cost, _)| lo * hi < cost) {
            pivot = Some((lo * hi, j));
        }
    }
    if rows
        .iter()
        .flat_map(|c| &c.row)
        .any(|a| a.numer().bits() > 512 || a.denom().bits() > 512)
    {
        return Ok(false);
    }
    let Some((pairs, j)) = pivot else {
        return Ok(finish(&rows, t));
    };
    if pairs > 256 {
        return Ok(false);
    }
    charge(left, (pairs + rows.len()) * rows[0].row.len())?;
    let (mut lower, mut upper, mut reduced) = (vec![], vec![], vec![]);
    for mut c in rows {
        let a = std::mem::take(&mut c.row[j]);
        if a.is_zero() {
            reduced.push(c);
            continue;
        }
        // Store the bound itself, so expansion and back substitution
        // both use the same normalized row.
        let lower_bound = a.is_positive();
        let scale = -a.recip();
        for k in &mut c.row {
            *k *= &scale;
        }
        if lower_bound {
            lower.push(c);
        } else {
            upper.push(c);
        }
    }
    // Opposite copies of an equation normalize to the same bound,
    // including the proof columns. Substitute it once per inequality.
    let equality = lower.iter().enumerate().find_map(|(i, a)| {
        upper
            .iter()
            .position(|b| !a.strict && !b.strict && a.row == b.row)
            .map(|k| (i, k))
    });
    for (i, a) in lower.iter().enumerate() {
        for (k, b) in upper.iter().enumerate() {
            if equality.is_some_and(|(x, y)| (i == x) == (k == y)) {
                continue;
            }
            reduced.push(Constraint {
                row: b.row.iter().zip(&a.row).map(|(x, y)| x - y).collect(),
                strict: a.strict || b.strict,
            });
        }
    }
    if !extend(reduced, t, left, fixed, finish)? {
        return Ok(false);
    }
    let lo = lower.iter().map(|c| linear::project(&c.row, t)).max();
    let hi = upper.iter().map(|c| linear::project(&c.row, t)).min();
    t[j] = match (lo, hi) {
        (Some(a), Some(b)) => {
            // Prefer a small integral witness when it lies strictly inside.
            // Preserve a rational midpoint for narrow or singleton slices.
            let mid = (&a + &b) / Q::from_integer(2.into());
            let rounded = mid.round();
            if a < rounded && rounded < b {
                rounded
            } else {
                mid
            }
        }
        (Some(a), None) => a + Q::one(),
        (None, Some(b)) => b - Q::one(),
        _ => unreachable!(),
    };
    Ok(t[j].numer().bits() <= 128 && t[j].denom().bits() <= 128)
}
