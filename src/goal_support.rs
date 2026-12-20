//! On nonnegative coordinates a monomial is nonzero exactly when
//! every variable in its support is positive. Eliminate impossible
//! supports and check whether any surviving term can improve the
//! constant part of the objective. Always require actual attainment.
use super::{charge, Answer, BoundIdentity, Goal, Int, Problem, Result, Terms, Test, Q};
use num_integer::Integer;
use num_traits::{Signed, Zero};

fn masks(ts: &Terms) -> Vec<(usize, bool)> {
    ts.iter()
        .filter(|(_, c)| !c.is_zero())
        .map(|(m, c)| {
            let mask = m
                .iter()
                .enumerate()
                .fold(0, |bits, (j, &d)| bits | ((d != 0) as usize) << j);
            (mask, c.is_positive())
        })
        .collect()
}

// Fermat's descent excludes U⁴ + V⁴ = W² when all three
// monomials are positive. Allow either orientation and any common
// multiplier. The coefficients must also lift to the stated powers.
fn fourths(ts: &Terms) -> bool {
    if ts.len() != 3 || ts.iter().any(|(_, c)| c.is_zero()) {
        return false;
    }
    let plus = ts.iter().filter(|(_, c)| c.is_positive()).count();
    if !(1..=2).contains(&plus) {
        return false;
    }
    let gcd = ts.iter().fold(Int::zero(), |d, (_, c)| d.gcd(c));
    ts.iter().all(|(m, c)| {
        let power = if c.is_positive() == (plus == 2) { 4 } else { 2 };
        let k = c.abs() / &gcd;
        m.iter().all(|v| v % power == 0) && k.nth_root(power as u32).pow(power as u32) == k
    })
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    let n = p.vars.len();
    if !(1..=8).contains(&n) || p.rows.is_empty() || !p.natural_axes(true).0 {
        return Ok(None);
    }
    let Some((_, target, den)) = &p.target else {
        return Ok(None);
    };
    let improve = p.task == Goal::Maximum;
    let terms = masks(target);
    let harmful: Vec<_> = terms
        .iter()
        .filter_map(|&(m, pos)| (pos == improve && m != 0).then_some(m))
        .collect();
    if harmful.is_empty() {
        return Ok(None);
    }
    let constant = Problem::evaluate_terms(target, &vec![Q::zero(); n]);
    let rows = p
        .rows
        .iter()
        .map(|(ts, _)| (masks(ts), fourths(ts)))
        .collect::<Vec<_>>();
    let guards = p
        .guards
        .iter()
        .filter(|g| !matches!(g.test, Test::Integer))
        .map(|g| (masks(&g.terms), g.test))
        .collect::<Vec<_>>();
    let mut witness = None;
    let mut fourth_powers = false;
    for active in 0..1usize << n {
        charge(left, 1 + rows.len() + guards.len())?;
        let signs = |ts: &[(usize, bool)]| {
            let mut positive = false;
            let mut negative = false;
            for &(m, pos) in ts {
                if active & m == m {
                    positive |= pos;
                    negative |= !pos
                }
            }
            (positive, negative)
        };
        if guards.iter().any(|(ts, test)| {
            let (pos, neg) = signs(ts);
            match test {
                Test::Nonnegative => neg && !pos,
                Test::Positive => !pos,
                Test::Nonzero => !pos && !neg,
                Test::Integer => false,
            }
        }) {
            continue;
        }
        if rows.iter().any(|(ts, _)| {
            let (pos, neg) = signs(ts);
            pos != neg
        }) {
            continue;
        }
        if harmful.iter().any(|&m| m & active == m) {
            if rows
                .iter()
                .any(|(ts, rule)| *rule && ts.iter().all(|&(m, _)| m & active == m))
            {
                fourth_powers = true;
                continue;
            }
            return Ok(None);
        }
        if witness.is_none() {
            let point: Vec<_> = (0..n)
                .map(|i| Q::from_integer(((active >> i) & 1).into()))
                .collect();
            if p.satisfies(&point)
                && Problem::evaluate_terms(target, &point) == constant
                && p.admissible(&point, left)?
            {
                witness = Some(point)
            }
        }
    }
    Ok(witness.map(|point| Answer::Extremum {
        value: (constant / den).to_string(),
        example: p
            .vars
            .iter()
            .cloned()
            .zip(point.iter().map(ToString::to_string))
            .collect(),
        weights: vec![],
        identity: Some(BoundIdentity::Support { fourth_powers }),
    }))
}
