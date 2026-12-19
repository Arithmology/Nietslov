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
    if !p.real_coordinates
        || p.task != Goal::Determine
        || !p.guards.is_empty()
        || p.finite.is_some()
    {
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
        let mut rows = vec![];
        for (terms, _) in &p.rows {
            if terms.iter().any(|(m, _)| m.iter().sum::<usize>() > 1) {
                continue;
            }
            let mut row = vec![Q::zero(); n + 1];
            for (m, c) in terms {
                row[m.iter().position(|k| *k != 0).unwrap_or(n)] = Q::from_integer(c.clone());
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

        // Reduce the original equations and the requested observation modulo
        // z²-d. Both coefficients must vanish for either choice of sign.
        let query = &p.target.as_ref().ok_or(MISSING)?.0;
        let dirs = [direction];
        for (i, e) in p.original.iter().chain([query]).enumerate() {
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

    pub(super) fn lean(&self) -> (String, String) {
        let start = format!("obtain ⟨s, hs⟩ := squares {} (by grind)\n    ", self.square);
        let point = self
            .coordinates
            .iter()
            .map(|(a, b)| format!("(({a}:K)+({b}:K)*s)"))
            .collect::<Vec<_>>()
            .join(", ");
        (start, point)
    }
}
