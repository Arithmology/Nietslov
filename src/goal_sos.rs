//! Certify homogeneous quartics by a low-rank Gram decomposition.
//! A trial point supplies only a candidate. The gap must split exactly
//! into nonnegative multiples of polynomial squares over the rationals.
use super::{charge, Answer, Goal, Int, Problem, Result, Q};
use crate::goal::{rational_root, BoundIdentity};
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

type Form = BTreeMap<Vec<usize>, Q>;
pub(super) struct Squares {
    forms: Vec<(Q, Form)>,
    point: Vec<Q>,
    value: Q,
    multiplier: Q,
}

fn shift(m: &[usize], n: &[usize]) -> Vec<usize> {
    m.iter().zip(n).map(|(i, j)| i + j).collect()
}
fn update(f: &mut Form, m: Vec<usize>, a: Q) {
    let c = f.entry(m.clone()).or_default();
    *c += a;
    if c.is_zero() {
        f.remove(&m);
    }
}

// Recover a square by descending monomials. Each next term is forced
// by its cross product with the leading term.
fn square(mut f: Form) -> Option<(Q, Form)> {
    let (m, d) = f.pop_last()?;
    if !d.is_positive() || m.iter().any(|e| e % 2 != 0) {
        return None;
    }
    let lead: Vec<_> = m.iter().map(|e| e / 2).collect();
    let mut a = Form::from([(lead.clone(), Q::one())]);
    let two = &d * Int::from(2);
    while let Some((m, c)) = f.last_key_value() {
        let next: Vec<_> = m
            .iter()
            .zip(&lead)
            .map(|(i, j)| i.checked_sub(*j))
            .collect::<Option<_>>()?;
        if &next >= a.first_key_value()?.0 {
            return None;
        }
        let k = c / &two;
        for (u, v) in &a {
            update(&mut f, shift(u, &next), -&two * v * &k);
        }
        update(&mut f, shift(&next, &next), -&d * &k * &k);
        a.insert(next, k);
    }
    Some((d, a))
}

fn factor(gap: &Form, n: usize, point: &[Q], left: &mut usize) -> Result<Vec<(Q, Form)>> {
    if gap.is_empty() {
        return Ok(vec![]);
    }
    if let Some(a) = square(gap.clone()) {
        return Ok(vec![a]);
    }
    // Rotate the two square coordinates so that only the first
    // contains x_i². Its x_i*x_j terms are then known too.
    let axis = |i: usize, j: usize| {
        let mut m = vec![0; n];
        m[i] += 1;
        m[j] += 1;
        m
    };
    for i in 0..n {
        let lead = axis(i, i);
        let Some(d) = gap.get(&shift(&lead, &lead)) else {
            continue;
        };
        if !d.is_positive() {
            return Ok(vec![]);
        }
        let mut a = Form::from([(lead.clone(), Q::one())]);
        let mut free = vec![];
        for j in 0..n {
            if j == i {
                continue;
            }
            let m = axis(i, j);
            if let Some(c) = gap.get(&shift(&m, &lead)) {
                a.insert(m, c / (d * Int::from(2)));
            }
            for k in j..n {
                if k != i {
                    free.push((axis(j, k), &point[j] * &point[k]));
                }
            }
        }
        let eval = |m: &[usize]| {
            m.iter()
                .zip(point)
                .fold(Q::one(), |s, (&k, x)| s * x.pow(k as i32))
        };
        let offset: Q = a.iter().map(|(m, c)| c * eval(m)).sum();
        // Every square must vanish at the point. Eliminate one free
        // coefficient, then search small integral ratios for the others.
        let pivot = free
            .iter()
            .rposition(|(_, x)| !x.is_zero())
            .map(|k| free.remove(k));
        if pivot.is_none() && !offset.is_zero() {
            continue;
        }
        let base = a.clone();
        let alphabet = [0, 1, -1, 2, -2, 3, -3, 4, -4];
        let count = alphabet.len().saturating_pow(free.len() as u32);
        for mut code in 0..count {
            charge(left, 1 + free.len())?;
            a.clone_from(&base);
            let mut y = offset.clone();
            for (m, x) in &free {
                let v = alphabet[code % alphabet.len()];
                code /= alphabet.len();
                if v != 0 {
                    let q = Q::from_integer(v.into());
                    y += &q * x;
                    a.insert(m.clone(), q);
                }
            }
            if let Some((m, x)) = &pivot {
                if !y.is_zero() {
                    a.insert(m.clone(), -y / x);
                }
            }
            if a.iter().any(|(m, c)| {
                m.contains(&2) && gap.get(&shift(m, m)).is_none_or(|v| v < &(d * c * c))
            }) {
                continue;
            }
            charge(left, a.len() * a.len() + gap.len())?;
            let mut residual = gap.clone();
            for (u, x) in &a {
                for (v, y) in &a {
                    update(&mut residual, shift(u, v), -d * x * y);
                }
            }
            if let Some(b) = square(residual) {
                return Ok(vec![(d.clone(), a), b]);
            }
        }
    }
    Ok(vec![])
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Squares>> {
    let n = p.vars.len();
    let [(row, den)] = p.rows.as_slice() else {
        return Ok(None);
    };
    let (_, target, q) = p.target.as_ref().unwrap();
    if !(2..=4).contains(&n)
        || row.len() != n + 1
        || target.iter().any(|(m, _)| m.iter().sum::<usize>() != 4)
    {
        return Ok(None);
    }
    let mut norm = Form::new();
    let mut radius = Q::zero();
    for (m, c) in row {
        if m.iter().all(|&d| d == 0) {
            radius = -Q::new(c.clone(), den.clone())
        } else if m.contains(&2) && m.iter().sum::<usize>() == 2 {
            norm.insert(m.clone(), Q::new(c.clone(), den.clone()));
        } else {
            return Ok(None);
        }
    }
    if radius.is_zero()
        || norm
            .values()
            .any(|c| c.is_positive() != radius.is_positive())
    {
        return Ok(None);
    }
    let sign = if p.task == Goal::Minimum {
        Q::one()
    } else {
        -Q::one()
    };
    let mut best: Option<(Q, Vec<Q>)> = None;
    for mut code in 1..3usize.pow(n as u32) {
        let dir: Vec<Q> = (0..n)
            .map(|_| {
                let x = [0, 1, -1][code % 3];
                code /= 3;
                Q::from_integer(x.into())
            })
            .collect();
        if dir
            .iter()
            .find(|x| !x.is_zero())
            .is_some_and(Signed::is_negative)
        {
            continue;
        }
        charge(left, row.len() + 1)?;
        let s = Problem::evaluate_terms(row, &dir) / den + &radius;
        let Some(t) = rational_root(&(&radius / s)) else {
            continue;
        };
        let point: Vec<_> = dir.iter().map(|x| x * &t).collect();
        charge(left, target.len())?;
        let v = Problem::evaluate_terms(target, &point) / q;
        if best.as_ref().is_none_or(|(w, _)| &sign * &v < &sign * w)
            && p.admissible(&point, left)?
        {
            best = Some((v, point))
        }
    }
    let Some((value, point)) = best else {
        return Ok(None);
    };
    if !p.satisfies(&point) {
        return Ok(None);
    }
    let multiplier = -&sign * &value / (&radius * &radius);
    let mut gap = Form::new();
    for (m, c) in target {
        update(&mut gap, m.clone(), &sign * Q::new(c.clone(), q.clone()))
    }
    for (m, c) in &norm {
        for (k, d) in &norm {
            update(&mut gap, shift(m, k), &multiplier * c * d)
        }
    }
    let forms = factor(&gap, n, &point, left)?;
    if forms.is_empty() && !gap.is_empty() {
        return Ok(None);
    }
    Ok(Some(Squares {
        forms,
        point,
        value,
        multiplier,
    }))
}

impl Squares {
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        Answer::Extremum {
            value: self.value.to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::SumOfSquares),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(self.point.iter().map(ToString::to_string))
                .collect(),
        }
    }
    pub(super) fn proof(&self, p: &Problem, diff: &str) -> String {
        let norm = p.original[0].lean();
        let radius =
            -Problem::evaluate_terms(&p.rows[0].0, &vec![Q::zero(); p.vars.len()]) / &p.rows[0].1;
        let mut sum = "(0:K)".to_owned();
        let mut proof = String::new();
        for (i, (d, f)) in self.forms.iter().enumerate() {
            let mut form = "(0:K)".to_owned();
            for (m, c) in f {
                form += &format!("+({c}:K)");
                for (j, k) in m.iter().enumerate() {
                    if *k > 0 {
                        form += &format!("*v{j}^{k}")
                    }
                }
            }
            sum += &format!("+({d}:K)*({form})^2");
            proof +=
                &format!("  have sq{i} : 0 ≤ ({form})^2 := Lean.Grind.OrderedRing.sq_nonneg\n");
        }
        proof+=&format!("  have eq : {diff} = {sum} - ({}:K)*{norm}*({norm}+2*({radius}:K)) := by grind (ringSteps := 500000)\n  rw [h0] at eq\n  grind",self.multiplier);
        proof
    }
}
