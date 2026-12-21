//! Weyl dimension, orbit completion and multiplication in the dominant
//! chamber. A named irreducible is accepted only at a unique dimension.
use super::{Int, Meter, One, Result, Zero, INVALID};
use std::collections::{BTreeMap, BTreeSet};

type Weight = Vec<i64>;
type Matrix = Vec<Weight>;
type Sum = BTreeMap<Weight, Int>;

pub(in crate::goal::measure) fn cartan(group: &str) -> Result<Matrix> {
    let Some((kind, rank)) = group.split_at_checked(1) else {
        return Err(INVALID.into());
    };
    let n = rank.parse::<u8>().map_err(|_| INVALID)? as usize;
    if n == 0 {
        return Err(INVALID.into());
    }
    // Column j contains the simple coroot pairings of root j.
    let mut a = vec![vec![0; n]; n];
    for i in 0..n {
        a[i][i] = 2;
        if i > 0 {
            a[i - 1][i] = -1;
            a[i][i - 1] = -1;
        }
    }
    match kind {
        "A" => (),
        "B" if n >= 2 => a[n - 1][n - 2] = -2,
        "C" if n >= 2 => a[n - 2][n - 1] = -2,
        "D" if n >= 4 => {
            a[n - 2][n - 1] = 0;
            a[n - 1][n - 2] = 0;
            a[n - 3][n - 1] = -1;
            a[n - 1][n - 3] = -1;
        }
        "E" if (6..=8).contains(&n) => {
            a[n - 2][n - 1] = 0;
            a[n - 1][n - 2] = 0;
            a[2][n - 1] = -1;
            a[n - 1][2] = -1;
        }
        "F" if n == 4 => a[2][1] = -2,
        "G" if n == 2 => a[0][1] = -3,
        _ => return Err(INVALID.into()),
    }
    Ok(a)
}
fn orbit(a: &Matrix, initial: Vec<Weight>, coroots: bool, m: &mut Meter) -> Result<Vec<Weight>> {
    let mut seen = BTreeSet::new();
    let mut stack = initial;
    while let Some(w) = stack.pop() {
        if !seen.insert(w.clone()) {
            continue;
        }
        m.spend(a.len() * a.len())?;
        m.reserve(w.len() * 8 + size_of::<Weight>())?;
        for i in 0..a.len() {
            let mut u = w.clone();
            if coroots {
                u[i] -= a.iter().zip(&w).map(|(row, x)| row[i] * x).sum::<i64>();
            } else {
                for (x, row) in u.iter_mut().zip(a) {
                    *x -= w[i] * row[i];
                }
            }
            if !seen.contains(&u) {
                stack.push(u);
            }
        }
    }
    Ok(seen.into_iter().collect())
}
fn highest(a: &Matrix, dim: usize, m: &mut Meter) -> Result<Weight> {
    let rank = a.len();
    let basis = (0..rank)
        .map(|i| {
            let mut v = vec![0; rank];
            v[i] = 1;
            v
        })
        .collect();
    let mut roots = orbit(a, basis, true, m)?;
    roots.retain(|v| v.iter().all(|&x| x >= 0));
    let heights = roots
        .iter()
        .map(|v| v.iter().sum::<i64>())
        .collect::<Vec<_>>();
    let goal = dim * heights.iter().copied().map(Int::from).product::<Int>();
    // Monotonicity in every Dynkin coordinate bounds each branch by
    // the requested dimension. Nondecreasing indices avoid duplicates.
    let mut stack = vec![(vec![0i64; rank], 0)];
    let mut result = None;
    while let Some((w, first)) = stack.pop() {
        m.spend(roots.len() * rank)?;
        let mut numerator = Int::one();
        for (root, h) in roots.iter().zip(&heights) {
            numerator *= h + root.iter().zip(&w).map(|(b, x)| b * x).sum::<i64>();
            if numerator > goal {
                break;
            }
        }
        if numerator == goal {
            if result.replace(w).is_some() {
                return Err("ambiguous irreducible dimension".into());
            }
        } else if numerator < goal {
            for i in (first..rank).rev() {
                let mut next = w.clone();
                next[i] += 1;
                stack.push((next, i));
            }
            m.usage.table(m.live + stack.len() * (rank * 8 + 32))?;
        }
    }
    result.ok_or_else(|| "no irreducible of this dimension".into())
}
fn dominant(a: &Matrix, w: &mut Weight, regular: bool, m: &mut Meter) -> Result<i32> {
    let mut sign = 1;
    loop {
        m.spend(1)?;
        if regular && w.contains(&0) {
            return Ok(0);
        }
        let Some(i) = w.iter().position(|&x| x < 0) else {
            return Ok(sign);
        };
        let d = w[i];
        for (x, row) in w.iter_mut().zip(a) {
            *x -= d * row[i];
        }
        sign = -sign;
    }
}
fn product(
    a: &Matrix,
    input: &Sum,
    weights: &[Weight],
    zeros: usize,
    m: &mut Meter,
) -> Result<Sum> {
    let mut out = Sum::new();
    // Multiply the Weyl numerator by the weight character. Reflect
    // each shifted exponent into the chamber with its orientation.
    for (lambda, count) in input {
        if zeros > 0 {
            *out.entry(lambda.clone()).or_default() += count * zeros;
        }
        for w in weights {
            let mut v = lambda
                .iter()
                .zip(w)
                .map(|(x, y)| x + y + 1)
                .collect::<Weight>();
            let sign = dominant(a, &mut v, true, m)?;
            if sign != 0 {
                for x in &mut v {
                    *x -= 1;
                }
                *out.entry(v).or_default() += count * sign;
            }
        }
        m.usage.table(
            m.live + (input.len() + out.len()) * (8 * a.len() + size_of::<(Weight, Int)>()),
        )?;
    }
    out.retain(|_, v| !v.is_zero());
    Ok(out)
}

pub(super) fn power(group: &str, dimension: u16, degree: u16, m: &mut Meter) -> Result<Int> {
    let a = cartan(group)?;
    let dim = dimension as usize;
    let lambda = highest(&a, dim, m)?;
    let weights = orbit(&a, vec![lambda], false, m)?;
    // Extremal weights occur once. Every nonzero orbit spans the
    // irreducible reflection representation and sums to zero, hence
    // needs at least rank+1 points. A smaller remainder is all zero.
    let zeros = dim.checked_sub(weights.len()).ok_or(INVALID)?;
    if zeros > a.len() {
        return Err("interior weights unresolved".into());
    }
    let mut v = Sum::from([(vec![0; a.len()], Int::one())]);
    for _ in 0..degree / 2 {
        v = product(&a, &v, &weights, zeros, m)?;
    }
    let other = if degree % 2 == 1 {
        Some(product(&a, &v, &weights, zeros, m)?)
    } else {
        None
    };
    let dual = other.as_ref().unwrap_or(&v);
    let mut total = Int::zero();
    for (w, x) in &v {
        let mut z = w.iter().map(|b| -b).collect();
        dominant(&a, &mut z, false, m)?;
        if let Some(y) = dual.get(&z) {
            total += x * y;
        }
    }
    Ok(total)
}
