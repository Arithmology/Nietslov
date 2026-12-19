//! An attained quadratic bound on a weighted simplex. Edge extrema propose a
//! value only. Certify the full gap after multiplying it by the unit mass.
use super::{affine, charge, Answer, Goal, Problem, Result, Q};
use crate::goal::BoundIdentity;
use num_traits::{One, Signed, Zero};

pub(super) struct Lift {
    point: Vec<Q>,
    value: Q,
    mass: Vec<Q>,
    squares: Vec<(Q, Vec<Q>)>,
    remainder: Vec<(Q, [usize; 3])>,
}

// A single affine equality with a positive coefficient on every
// nonnegative coordinate after normalization, in either orientation.
fn mass(p: &Problem, row: &super::Terms) -> Option<Vec<Q>> {
    let n = p.vars.len();
    let mut covered = vec![false; n];
    for i in p.guards.iter().filter_map(|g| g.nonnegative_axis()) {
        covered[i] = true;
    }
    if covered.contains(&false) {
        return None;
    }
    let (_, constant) = row.iter().find(|(m, _)| m.iter().all(|&e| e == 0))?;
    if constant.is_zero() {
        return None;
    }
    let mut w = vec![Q::zero(); n];
    for (m, c) in row {
        if let Some(i) = m.iter().position(|&e| e == 1) {
            w[i] = Q::new(-c, constant.clone());
        }
    }
    w.iter().all(Signed::is_positive).then_some(w)
}

// Use y_i = mass_i * x_i, sum y_i = 1. Homogenize lower-degree terms
// against the same sum and minimize the signed objective y' A y.
fn matrix(p: &Problem, mass: &[Q]) -> Vec<Vec<Q>> {
    let n = mass.len();
    let (_, terms, den) = p.target.as_ref().unwrap();
    let mut a = vec![vec![Q::zero(); n]; n];
    let mut linear = vec![Q::zero(); n];
    let mut constant = Q::zero();
    for (m, c) in terms {
        let v = Q::new(c.clone(), den.clone());
        let Some(i) = m.iter().position(|&e| e != 0) else {
            constant = v;
            continue;
        };
        let j = m.iter().rposition(|&e| e != 0).unwrap();
        if i == j && m[i] == 1 {
            linear[i] = v / &mass[i];
        } else {
            let v = v / (&mass[i] * &mass[j]);
            if i == j {
                a[i][i] = v;
            } else {
                a[i][j] = v / crate::Int::from(2);
                a[j][i] = a[i][j].clone();
            }
        }
    }
    for (i, row) in a.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v += &constant + (&linear[i] + &linear[j]) / crate::Int::from(2);
            if p.task == Goal::Maximum {
                *v = -v.clone();
            }
        }
    }
    a
}

// The stationary value on an edge can beat both vertices only if
// A_ij < min(A_ii,A_jj). A strict improvement keeps every gap diagonal positive.
fn edge(a: &[Vec<Q>], mass: &[Q]) -> Option<(Q, Vec<Q>)> {
    let mut best = (0..a.len()).map(|i| &a[i][i]).min()?.clone();
    let mut point = None;
    for (i, row) in a.iter().enumerate() {
        for (j, c) in row[..i].iter().enumerate() {
            if c >= &row[i] || c >= &a[j][j] {
                continue;
            }
            let u = &row[i] - c;
            let v = &a[j][j] - c;
            let t = &v / (&u + &v);
            let value = c + &u * &t;
            if value < best {
                let mut x = vec![Q::zero(); a.len()];
                x[i] = &t / &mass[i];
                x[j] = (Q::one() - t) / &mass[j];
                point = Some(x);
                best = value;
            }
        }
    }
    Some((best, point?))
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Lift>> {
    let n = p.vars.len();
    let ([(row, _)], Some((_, terms, den))) = (p.rows.as_slice(), &p.target) else {
        return Ok(None);
    };
    if p.space.is_some()
        || p.finite.is_some()
        || p.guards.len() < n
        || row.len() != n + 1
        || !affine(row)
        || affine(terms)
        || terms.iter().any(|(m, _)| m.iter().sum::<usize>() > 2)
    {
        return Ok(None);
    }
    let Some(mass) = mass(p, row) else {
        return Ok(None);
    };
    charge(left, 2 * (terms.len() + row.len() + n * n))?;
    let mut h = matrix(p, &mass);
    let Some((best, point)) = edge(&h, &mass) else {
        return Ok(None);
    };
    let value = if p.task == Goal::Minimum {
        best.clone()
    } else {
        -&best
    };
    if !p.satisfies(&point)
        || !p.admissible(&point, left)?
        || Problem::evaluate_terms(terms, &point) / den != value
    {
        return Ok(None);
    }

    // Subtract best*(sum y)^2. In (sum y)*(y' H y), extract one
    // square d_i y_i (b_i · y)^2 per row with d_i = H_ii > 0.
    // Keep negative cross terms at their full strength so a square
    // can vanish at an unequal split. Cap only the positive side.
    // Check all residual coefficients before accepting the candidate.
    charge(left, n * n + n * n * n)?;
    let mut squares = Vec::with_capacity(n);
    for (i, row) in h.iter_mut().enumerate() {
        for v in row.iter_mut() {
            *v -= &best;
        }
        let d = &row[i];
        let b: Vec<Q> = row.iter().map(|v| (v / d).min(Q::one())).collect();
        squares.push((d.clone(), b));
    }
    let residual = |i: usize, j: usize, k: usize| {
        let (d, b) = &squares[i];
        &h[j][k] - d * &b[j] * &b[k]
    };
    let mut remainder = Vec::new();
    for i in 0..n {
        for j in i..n {
            for k in j..n {
                // Pure cubes cancel. The cyclic sum covers all three
                // permutations with a repeated index, half of six otherwise.
                if i == k {
                    continue;
                }
                let mut c = residual(i, j, k) + residual(j, k, i) + residual(k, i, j);
                if c.is_negative() {
                    return Ok(None);
                }
                if c.is_positive() {
                    if i < j && j < k {
                        c *= crate::Int::from(2);
                    }
                    remainder.push((c, [i, j, k]));
                }
            }
        }
    }
    Ok(Some(Lift {
        point,
        value,
        mass,
        squares,
        remainder,
    }))
}

impl Lift {
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        Answer::Extremum {
            value: self.value.to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::SimplexSquares),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(self.point.iter().map(ToString::to_string))
                .collect(),
        }
    }

    pub(super) fn proof(&self, diff: &str) -> String {
        let y: Vec<_> = self
            .mass
            .iter()
            .enumerate()
            .map(|(i, w)| {
                if w.is_one() {
                    format!("v{i}")
                } else {
                    format!("(({w}:K)*v{i})")
                }
            })
            .collect();
        let sum = y.join("+");
        let mut steps = format!("  have mass : {sum} = 1 := by grind\n");
        let mut terms = vec![];
        for (i, (d, b)) in self.squares.iter().enumerate() {
            let form = b
                .iter()
                .zip(&y)
                .filter(|(v, _)| !v.is_zero())
                .map(|(v, x)| format!("({v}:K)*{x}"))
                .collect::<Vec<_>>()
                .join("+");
            terms.push(format!("({d}:K)*{}*({form})^2", y[i]));
        }
        for (d, [i, j, k]) in &self.remainder {
            terms.push(format!("({d}:K)*{}*{}*{}", y[*i], y[*j], y[*k]));
        }
        let rhs = terms.join(" + ");
        steps += &format!("  have ident : {diff} = {rhs} := by grind (ringSteps := 500000)\n  rw [ident]\n  clear ident mass h0\n");
        for (i, x) in y.iter().enumerate() {
            steps += &format!("  have p{i} : 0 ≤ {x} := by grind\n");
        }
        for (i, (d, _)) in self.squares.iter().enumerate() {
            steps += &format!("  have t{i} : 0 ≤ {} := Lean.Grind.OrderedRing.mul_nonneg (Lean.Grind.OrderedRing.mul_nonneg (show (0:K) ≤ {d} by grind) p{i}) Lean.Grind.OrderedRing.sq_nonneg\n", terms[i]);
        }
        for (j, (d, [a, b, c])) in self.remainder.iter().enumerate() {
            let i = j + self.squares.len();
            steps += &format!("  have t{i} : 0 ≤ {} := Lean.Grind.OrderedRing.mul_nonneg (Lean.Grind.OrderedRing.mul_nonneg (Lean.Grind.OrderedRing.mul_nonneg (show (0:K) ≤ {d} by grind) p{a}) p{b}) p{c}\n", terms[i]);
        }
        steps += "  grind";
        steps
    }
}
