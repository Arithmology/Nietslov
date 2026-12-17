//! A portable orbit, checked without the search, samples or fitted equations.
use super::{distances, Problem};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Coefficients in the order 1, x, x², x³, x⁴, y.
pub type Form = [i64; 6];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub problem: Problem,
    pub rows: Vec<Vec<Form>>,
    /// (x,y) starts at (0,0) and advances to (1+x+p*y, x+q*y).
    pub step: [i64; 2],
    /// For a run, the modulus proving minimality. Zero for a fixed sum.
    pub modulus: usize,
    /// For a fixed sum, the signed one-based coordinate proving growth.
    /// Zero for a run, where the value of the first row grows.
    pub measure: i32,
}

type Poly = BTreeMap<(u32, u32), i128>;

fn accumulate(dest: &mut Poly, src: &Poly, scale: i128) {
    for (&key, &c) in src {
        *dest.entry(key).or_default() += scale * c;
    }
    dest.retain(|_, v| *v != 0);
}

fn product(a: &Poly, b: &Poly) -> Poly {
    let mut out = Poly::new();
    for (&(i, j), &x) in a {
        for (&(k, l), &y) in b {
            *out.entry((i + k, j + l)).or_default() += x * y;
        }
    }
    out.retain(|_, v| *v != 0);
    out
}

fn basis(step: Option<[i64; 2]>) -> Vec<Poly> {
    let mut x = Poly::from([((1, 0), 1)]);
    let mut y = Poly::from([((0, 1), 1)]);
    if let Some([p, q]) = step {
        x.insert((0, 0), 1);
        x.insert((0, 1), i128::from(p));
        y = Poly::from([((1, 0), 1), ((0, 1), i128::from(q))]);
    }
    let mut terms = vec![Poly::from([((0, 0), 1)])];
    for i in 0..4 {
        terms.push(product(&terms[i], &x));
    }
    terms.push(y);
    terms
}

fn evaluate(f: &Form, terms: &[Poly]) -> Poly {
    let mut v = Poly::new();
    for (x, &c) in terms.iter().zip(f) {
        if c != 0 {
            accumulate(&mut v, x, i128::from(c));
        }
    }
    v
}

fn total(row: &[Form], power: u32, terms: &[Poly]) -> Poly {
    let mut sum = Poly::new();
    for f in row {
        let v = evaluate(f, terms);
        let mut value = v.clone();
        for _ in 1..power {
            value = product(&value, &v);
        }
        accumulate(&mut sum, &value, 1);
    }
    sum
}

fn constant(p: &Poly) -> i128 {
    p.get(&(0, 0)).copied().unwrap_or(0)
}

impl Certificate {
    pub fn verify(&self) -> bool {
        self.check().is_some()
    }

    // Return the positive increment polynomial as a witness for Lean too.
    fn check(&self) -> Option<Poly> {
        self.problem.validate().ok()?;
        // Bound before doing any arithmetic on untrusted evidence. At most
        // 4 terms with l1 norm <= 16384*(1+10+100+1000+10000+9), to power <=4.
        // Larger learned steps are allowed only on linear forms, whose
        // substituted norm is then bounded by 16384*(1+1026+1025).
        if self.step.iter().any(|a| !(0..=1024).contains(a))
            || self.rows.len() > 16
            || self.rows.iter().any(|row| row.len() > 4)
            || (self.step.iter().any(|&a| a > 8)
                && self.rows.iter().flatten().any(|f| f[2..5] != [0; 3]))
            || self
                .rows
                .iter()
                .flatten()
                .flatten()
                .any(|a| a.unsigned_abs() > 16384)
        {
            return None;
        }
        let p = self.problem.power();
        let now = basis(None);
        let next = basis(Some(self.step));
        let row = self.rows.first()?;
        let mut growth = Poly::new();
        match &self.problem {
            Problem::Sum { terms, value, .. } => {
                if self.rows.len() != 1 || row.len() != *terms || self.modulus != 0 {
                    return None;
                }
                let f = row.get((self.measure.unsigned_abs() as usize).checked_sub(1)?)?;
                let fixed = total(row, p, &now);
                if constant(&fixed) != i128::from(*value) || total(row, p, &next) != fixed {
                    return None;
                }
                let sign = i128::from(self.measure.signum());
                accumulate(&mut growth, &evaluate(f, &next), sign);
                accumulate(&mut growth, &evaluate(f, &now), -sign);
            }
            Problem::Run { counts, .. } => {
                let m = self.modulus;
                if self.measure != 0 || !(2..=16).contains(&m) || self.rows.len() != counts.len() {
                    return None;
                }
                let first = total(row, p, &now);
                let start = constant(&first);
                if start <= 0
                    || first
                        .iter()
                        .any(|(&key, c)| key != (0, 0) && c % m as i128 != 0)
                {
                    return None;
                }
                let d = distances(p, m);
                let after = total(row, p, &next);
                accumulate(&mut growth, &after, 1);
                accumulate(&mut growth, &first, -1);
                for (i, (r, &count)) in self.rows.iter().zip(counts).enumerate() {
                    if r.len() != count || d[((start + i as i128) % m as i128) as usize] != count {
                        return None;
                    }
                    if i == 0 {
                        continue;
                    }
                    let mut gap = total(r, p, &now);
                    accumulate(&mut gap, &first, -1);
                    let mut advanced = total(r, p, &next);
                    accumulate(&mut advanced, &after, -1);
                    if constant(&gap) != i as i128 || gap != advanced {
                        return None;
                    }
                }
            }
        }
        (constant(&growth) > 0 && growth.values().all(|&x| x >= 0)).then_some(growth)
    }
}

#[path = "family_lean.rs"]
mod lean;
