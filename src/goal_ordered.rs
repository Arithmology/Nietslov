//! A homogeneous equality turns a proposed extremum into one polynomial
//! sign question. Prove it in ordered coordinates, possibly after removing
//! a block of variables by the principal-minor criterion.
use super::{charge, Answer, Goal, Int, Problem, Result, Q};
use crate::goal::{rational_root, BoundIdentity};
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

type Form = BTreeMap<Vec<usize>, Int>;

fn add(f: &mut Form, m: Vec<usize>, c: Int) {
    let v = f.entry(m.clone()).or_default();
    *v += c;
    if v.is_zero() {
        f.remove(&m);
    }
}

fn product(out: &mut Form, a: &Form, b: &Form, scale: &Int, left: &mut usize) -> Result<()> {
    for (x, c) in a {
        charge(left, b.len())?;
        let c = scale * c;
        for (y, d) in b {
            add(out, x.iter().zip(y).map(|(i, j)| i + j).collect(), &c * d);
        }
    }
    Ok(())
}

fn symmetric(f: &Form, axes: &[usize]) -> bool {
    axes.windows(2).all(|pair| {
        f.iter().all(|(m, c)| {
            let mut other = m.clone();
            other.swap(pair[0], pair[1]);
            f.get(&other) == Some(c)
        })
    })
}

// The derivative along the common translation must vanish identically
// before fixing the least coordinate at zero.
fn translation_invariant(f: &Form) -> bool {
    let mut derivative = Form::new();
    for (m, c) in f {
        for (i, &e) in m.iter().enumerate().filter(|(_, e)| **e > 0) {
            let mut k = m.clone();
            k[i] -= 1;
            add(&mut derivative, k, c * e);
        }
    }
    derivative.is_empty()
}

// For an ordered input, successive differences are nonnegative. Descending
// substitutions implement x[i] = gap[0] + ... + gap[i] without distributing
// a product of long sums. Collect equal monomials after every substitution.
fn chamber(f: &Form, axes: &[usize], translate: bool, left: &mut usize) -> Result<bool> {
    let mut g = f.clone();
    for pair in axes.windows(2).rev() {
        let (i, j) = (pair[0], pair[1]);
        let mut next = Form::new();
        for (m, c) in g {
            let e = m[j];
            charge(left, e + 1)?;
            let mut choose = 1usize;
            for k in 0..=e {
                let mut v = m.clone();
                v[i] += k;
                v[j] -= k;
                add(&mut next, v, &c * choose);
                choose = choose * (e - k) / (k + 1);
            }
        }
        g = next;
    }
    if translate {
        g.retain(|m, _| m[axes[0]] == 0);
    }
    let positive = |poly: &Form| poly.values().all(|c| !c.is_negative());
    if positive(&g) {
        return Ok(true);
    }
    // A positive multiplier can remove cancellations in the coefficient
    // test. At the all-zero gap vector homogeneity proves equality directly.
    let mut lifted = Form::new();
    for (m, c) in g {
        charge(left, axes.len())?;
        for &i in &axes[usize::from(translate)..] {
            let mut k = m.clone();
            k[i] += 1;
            add(&mut lifted, k, c.clone());
        }
    }
    Ok(positive(&lifted))
}

fn orders(
    f: &Form,
    axes: &mut [usize],
    start: usize,
    translate: bool,
    left: &mut usize,
) -> Result<bool> {
    if start == axes.len() {
        return chamber(f, axes, translate, left);
    }
    for i in start..axes.len() {
        axes.swap(i, start);
        let ok = orders(f, axes, start + 1, translate, left)?;
        axes.swap(i, start);
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

fn nonnegative(f: &Form, left: &mut usize) -> Result<bool> {
    let Some((lead, _)) = f.first_key_value() else {
        return Ok(true);
    };
    let mut axes: Vec<_> = (0..lead.len())
        .filter(|&j| f.keys().any(|m| m[j] != 0))
        .collect();
    if axes.is_empty() {
        return Ok(f.values().all(|c| !c.is_negative()));
    }
    let squares = f.keys().all(|m| m.iter().all(|e| e % 2 == 0));
    let reduced;
    let f = if squares {
        if f.values().all(|c| !c.is_negative()) {
            return Ok(true);
        }
        reduced = f
            .iter()
            .map(|(m, c)| (m.iter().map(|e| e / 2).collect(), c.clone()))
            .collect();
        &reduced
    } else {
        if !translation_invariant(f) {
            return Ok(false);
        }
        f
    };
    if symmetric(f, &axes) {
        chamber(f, &axes, !squares, left)
    } else {
        orders(f, &mut axes, 0, !squares, left)
    }
}

fn degree(m: &[usize], mask: usize) -> usize {
    m.iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, e)| e)
        .sum()
}

fn determinant(
    matrix: &[Vec<Form>],
    rows: &[usize],
    cols: usize,
    left: &mut usize,
) -> Result<Form> {
    let (&r, tail) = rows.split_first().unwrap();
    if tail.is_empty() {
        return Ok(matrix[r][cols.trailing_zeros() as usize].clone());
    }
    let mut out = Form::new();
    let mut sign = Int::one();
    let mut bits = cols;
    while bits != 0 {
        let j = bits.trailing_zeros() as usize;
        if !matrix[r][j].is_empty() {
            let minor = determinant(matrix, tail, cols ^ (1 << j), left)?;
            product(&mut out, &matrix[r][j], &minor, &sign, left)?;
        }
        sign = -sign;
        bits &= bits - 1;
    }
    Ok(out)
}

// For each fixed complement, 2*gap = uᵀ M u. ALL principal minors
// (including singular faces) must be nonnegative for the entire complement.
fn quadratic_block(gap: &Form, n: usize, mask: usize, left: &mut usize) -> Result<bool> {
    let axes: Vec<_> = (0..n).filter(|i| mask & (1 << i) != 0).collect();
    let d = axes.len();
    let mut matrix = vec![vec![Form::new(); d]; d];
    for (m, c) in gap {
        let mut residual = m.clone();
        let mut indices = axes
            .iter()
            .enumerate()
            .flat_map(|(i, &j)| std::iter::repeat_n(i, m[j]));
        let (i, j) = (indices.next().unwrap(), indices.next().unwrap());
        residual[axes[i]] -= 1;
        residual[axes[j]] -= 1;
        add(&mut matrix[i][j], residual.clone(), c.clone());
        add(&mut matrix[j][i], residual, c.clone());
    }
    for cols in 1usize..1 << d {
        let rows: Vec<_> = (0..d).filter(|i| cols & (1 << i) != 0).collect();
        let minor = determinant(&matrix, &rows, cols, left)?;
        if !nonnegative(&minor, left)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn binary(f: &Form, mask: usize) -> Int {
    f.iter()
        .filter(|(m, _)| degree(m, !mask) == 0)
        .map(|(_, c)| c)
        .sum()
}

pub(super) fn derive(
    p: &Problem,
    left: &mut usize,
    claim: Option<&Answer>,
) -> Result<Option<Answer>> {
    let [(row, _)] = p.rows.as_slice() else {
        return Ok(None);
    };
    let Some((_, target, den)) = &p.target else {
        return Ok(None);
    };
    let n = p.vars.len();
    if !p.real_coordinates
        || p.guards.iter().any(|g| g.nonnegative_axis().is_none())
        || !p.checks.is_empty()
        || !matches!(p.task, Goal::Minimum | Goal::Maximum)
        || n < 2
        || n >= usize::BITS as usize
        || target.is_empty()
        || target.iter().any(|(m, _)| m.iter().sum::<usize>() != 4)
    {
        return Ok(None);
    }
    let mut constraint: Form = row.iter().cloned().collect();
    let Some(radius) = constraint.remove(&vec![0; n]).map(|c| -c) else {
        return Ok(None);
    };
    if radius.is_zero()
        || constraint.is_empty()
        || constraint.keys().any(|m| m.iter().sum::<usize>() != 2)
    {
        return Ok(None);
    }
    let objective: Form = target.iter().cloned().collect();
    // On replay the witness specifies a single direction. Reconstruct the
    // exact scale, value and proof using only that support and the input.
    let supports = if let Some(Answer::Extremum { example, .. }) = claim {
        let mask = p.vars.iter().enumerate().fold(0usize, |mask, (i, x)| {
            mask | (usize::from(example.get(x).is_some_and(|v| v != "0")) << i)
        });
        mask..mask + 1
    } else {
        1..1 << n
    };
    let axes: Vec<_> = (0..n).collect();
    let symmetric =
        claim.is_none() && symmetric(&constraint, &axes) && symmetric(&objective, &axes);
    let sign = Int::from(if p.task == Goal::Minimum { 1 } else { -1 });
    // A direction only proposes a value. Even a missed direction cannot
    // yield a wrong answer since acceptance requires a global sign proof.
    let mut best: Option<(Q, usize, Int, Int)> = None;
    for mask in supports {
        if symmetric && mask & (mask + 1) != 0 {
            continue;
        }
        charge(left, constraint.len())?;
        let b = binary(&constraint, mask);
        if b.is_zero() || b.sign() != radius.sign() {
            continue;
        }
        charge(left, objective.len())?;
        let t = binary(&objective, mask);
        let ratio = Q::new(&sign * &t, &b * &b);
        if best.as_ref().is_none_or(|(v, ..)| ratio < *v) {
            best = Some((ratio, mask, b, t));
        }
    }
    let Some((_, support, b, t)) = best else {
        return Ok(None);
    };
    let mut gap = Form::new();
    for (m, c) in &objective {
        add(&mut gap, m.clone(), &sign * &b * &b * c);
    }
    product(&mut gap, &constraint, &constraint, &(-&sign * &t), left)?;
    let mut identity = BoundIdentity::OrderedGaps;
    let mut scale_axes = None;
    if !nonnegative(&gap, left)? {
        identity = BoundIdentity::PrincipalMinors;
        for mask in 1usize..1 << n {
            charge(left, 1)?;
            if constraint.keys().all(|m| degree(m, mask) == 1)
                && objective.keys().all(|m| degree(m, mask) == 2)
                && quadratic_block(&gap, n, mask, left)?
            {
                scale_axes = Some(mask);
                break;
            }
        }
        if scale_axes.is_none() {
            return Ok(None);
        }
    }
    // Scale the direction by sqrt(radius / b), or just the linear block
    // by radius / b. Homogeneity gives equality in both original forms.
    let ratio = Q::new(radius, b);
    let value = Q::from_integer(t) * &ratio * &ratio / den;
    let factor = if scale_axes.is_some() {
        ratio.to_string()
    } else {
        rational_root(&ratio).map_or_else(|| format!("sqrt({ratio})"), |q| q.to_string())
    };
    let example = p
        .vars
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let entry = if support & (1 << i) == 0 {
                "0"
            } else if scale_axes.is_some_and(|s| s & (1 << i) == 0) {
                "1"
            } else {
                &factor
            };
            (x.clone(), entry.to_owned())
        })
        .collect();
    Ok(Some(Answer::Extremum {
        value: value.to_string(),
        example,
        weights: vec![],
        identity: Some(identity),
    }))
}
