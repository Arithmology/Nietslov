//! Recover an exact point on an affine line when a remaining equation is
//! quadratic. This proves attainment only. The projection identity still
//! has to fix the observation for every solution.
use super::{number, spend, Point, Problem, Row, LIMIT, MISSING, Q};
use crate::{goal::Goal, linear, questions, Int, Result};
use num_traits::{Signed, Zero};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuadraticWitness {
    /// Positive integer d. Every coordinate uses the same root of z² = d.
    pub square: String,
    /// Rational (a,b) pairs in variable order, representing a + b z.
    pub coordinates: Vec<(String, String)>,
}

fn applicable(p: &Problem) -> Result<()> {
    if !p.real_coordinates || p.task != Goal::Determine || p.finite.is_some() {
        return Err(MISSING.into());
    }
    Ok(())
}

impl QuadraticWitness {
    pub(super) fn recover(p: &Problem, basis: &[Row], left: &mut usize) -> Result<Self> {
        applicable(p)?;
        let n = p.vars.len();
        // A quadratic cutting an affine line bounds every coordinate.
        // Wait for a pure leading power on each hidden axis. Earlier,
        // a missing rational point can just mean elimination is incomplete.
        for j in 0..n {
            if !basis.iter().any(|row| {
                let m = row.lead();
                m[j] != 0 && m.iter().sum::<usize>() == m[j]
            }) {
                return Err(MISSING.into());
            }
        }
        // A combination of the original equations can be affine even
        // when no individual row is. Cancel all nonlinear columns together.
        // Include coordinate multiples of linear constraints so that,
        // for instance, a fixed parameter can cancel mixed terms.
        let mut sources = vec![];
        for (row, _) in &p.rows {
            sources.push((row, None));
            if row.iter().all(|(m, _)| m.iter().sum::<usize>() <= 1) {
                sources.extend((0..n).map(|j| (row, Some(j))));
            }
        }
        let count = sources.len();
        spend(left, count * (n + 1))?;
        let mut nonlinear = std::collections::BTreeMap::new();
        let mut affine = vec![vec![Q::zero(); n + 1]; count];
        for (i, (terms, shift)) in sources.into_iter().enumerate() {
            for (powers, c) in terms {
                let mut m = powers.clone();
                if let Some(j) = shift {
                    m[j] += 1
                }
                if m.iter().sum::<usize>() <= 1 {
                    affine[i][m.iter().position(|k| *k != 0).unwrap_or(n)] =
                        Q::from_integer(c.clone());
                } else {
                    nonlinear.entry(m).or_insert_with(|| vec![Q::zero(); count])[i] =
                        Q::from_integer(c.clone());
                }
            }
        }
        let mut rows = if nonlinear.is_empty() {
            affine
        } else {
            spend(left, nonlinear.len() * count)?;
            linear::nullspace(&nonlinear.into_values().collect::<Vec<_>>())?
                .basis
                .into_iter()
                .map(|w| {
                    (0..=n)
                        .map(|j| w.iter().zip(&affine).map(|(a, r)| a * &r[j]).sum())
                        .collect()
                })
                .collect()
        };
        // Elimination can cancel a shared nonlinear term, revealing
        // additional affine constraints. Ignore terms in the observation.
        for eq in basis {
            if eq
                .f
                .keys()
                .any(|m| m[n] != 0 || m.iter().sum::<usize>() > 1)
            {
                continue;
            }
            let mut row = vec![Q::zero(); n + 1];
            for (m, c) in &eq.f {
                row[m.iter().position(|k| *k != 0).unwrap_or(n)] = c.clone();
            }
            rows.push(row);
        }
        if rows.is_empty() {
            rows.push(vec![Q::zero(); n + 1]);
        }
        spend(left, rows.len() * (n + 1))?;
        let kernel = linear::nullspace(&rows)?;
        if kernel.free.last() != Some(&n) {
            return Err(MISSING.into());
        }
        let [direction, origin] = kernel.basis.as_slice() else {
            return Err(MISSING.into());
        };
        let dirs = std::slice::from_ref(direction);
        for expr in &p.original {
            spend(left, 1)?;
            let (terms, _) = expr.restrict(&origin[..n], dirs)?;
            if terms.last().is_none_or(|(m, _)| m[0] != 2) {
                continue;
            }
            let mut poly = vec![Int::zero(); 3];
            for (m, c) in terms {
                poly[m[0]] = c;
            }
            let poly = questions::primitive(poly);
            let [c, b, a] = poly.as_slice() else {
                return Err(MISSING.into());
            };
            let square: Int = b * b - 4 * a * c;
            if !square.is_positive() || square.bits() > 128 {
                return Err(MISSING.into());
            }
            let scale = Q::new(1.into(), a * 2);
            let shift = -b;
            let coordinates = origin[..n]
                .iter()
                .zip(direction)
                .map(|(x, v)| {
                    let slope = v * &scale;
                    ((x + &slope * &shift).to_string(), slope.to_string())
                })
                .collect();
            return Ok(Self {
                square: square.to_string(),
                coordinates,
            });
        }
        Err(MISSING.into())
    }

    pub(super) fn example(&self, p: &Problem) -> Point {
        p.vars
            .iter()
            .cloned()
            .zip(self.coordinates.iter().map(|(a, b)| {
                if b == "0" {
                    a.clone()
                } else {
                    format!("{a}+({b})*sqrt({})", self.square)
                }
            }))
            .collect()
    }

    pub(super) fn verify(
        &self,
        p: &Problem,
        example: &Point,
        root: &Q,
        left: &mut usize,
    ) -> Result<()> {
        applicable(p)?;
        let small = |s: &str| -> Result<Q> {
            let v = number(s)?;
            if v.numer().bits() > 128 || v.denom().bits() > 128 {
                return Err(LIMIT.into());
            }
            Ok(v)
        };
        let d = small(&self.square)?;
        if !d.is_positive() || !d.is_integer() || self.coordinates.len() != p.vars.len() {
            return Err(MISSING.into());
        }
        let mut origin = vec![];
        let mut direction = vec![];
        for (a, b) in &self.coordinates {
            origin.push(small(a)?);
            direction.push(small(b)?);
        }
        if direction.iter().all(Zero::is_zero) || self.example(p) != *example {
            return Err(MISSING.into());
        }
        // Choose the nonnegative square root. Require a direct proof of
        // every sign constraint on this same branch.
        for g in &p.guards {
            if g.fixed_guard(&origin, &direction) {
                continue;
            }
            let j = g.nonnegative_axis().ok_or(MISSING)?;
            if origin[j].is_negative() || direction[j].is_negative() {
                return Err(MISSING.into());
            }
        }

        // Reduce the original equations and the requested observation modulo
        // z²-d. Both coefficients must vanish for either choice of sign.
        let (query, terms, den) = p.target.as_ref().ok_or(MISSING)?;
        if let Some(q) = &p.quotient {
            // Stay in the quadratic algebra for high powers. Expanding
            // (a + b z)^k into 2^k products would lose the work bound.
            let mut eval = |terms: &crate::polynomial::Terms, den: &Int| -> Result<(Q, Q)> {
                let (mut u, mut v) = (Q::zero(), Q::zero());
                for (powers, c) in terms {
                    let (mut x, mut y) = (Q::new(c.clone(), den.clone()), Q::zero());
                    for (i, &k) in powers.iter().enumerate() {
                        spend(left, k + 1)?;
                        if k > 64 {
                            return Err(LIMIT.into());
                        }
                        for _ in 0..k {
                            (x, y) = (
                                &x * &origin[i] + &y * &direction[i] * &d,
                                &y * &origin[i] + &x * &direction[i],
                            );
                        }
                    }
                    u += x;
                    v += y;
                }
                Ok((u, v))
            };
            let (ts, k) = &q.coefficients;
            let (u, v) = eval(ts, k)?;
            if eval(terms, den)? != (root * u, root * v) {
                return Err(MISSING.into());
            }
        }
        let dirs = [direction];
        for (i, e) in p
            .original
            .iter()
            .chain(p.quotient.is_none().then_some(query))
            .enumerate()
        {
            let (terms, den) = e.restrict(&origin, &dirs)?;
            spend(left, terms.len() + 1)?;
            let mut rem = [Int::zero(), Int::zero()];
            for (m, c) in terms {
                if m[0] > 64 {
                    return Err(LIMIT.into());
                }
                rem[m[0] % 2] += c * d.numer().pow((m[0] / 2) as u32);
            }
            let target = if i == p.original.len() {
                root.clone()
            } else {
                Q::zero()
            };
            if !rem[1].is_zero() || Q::new(rem[0].clone(), den) != target {
                return Err(MISSING.into());
            }
        }
        Ok(())
    }

    pub(super) fn lean(&self, guarded: bool) -> (String, String) {
        let start = if guarded {
            format!("have root : ∃ s : K, s^2 = {} ∧ 0 ≤ s := by\n      obtain ⟨z, hz⟩ := squares {} (by grind)\n      by_cases h : 0 ≤ z\n      · exact ⟨z, hz, h⟩\n      · exact ⟨-z, by grind⟩\n    obtain ⟨s, hs, hp⟩ := root\n    ",self.square,self.square)
        } else {
            format!("obtain ⟨s, hs⟩ := squares {} (by grind)\n    ", self.square)
        };
        let point = self
            .coordinates
            .iter()
            .map(|(a, b)| format!("(({a}:K)+({b}:K)*s)"))
            .collect::<Vec<_>>()
            .join(", ");
        (start, point)
    }
}
