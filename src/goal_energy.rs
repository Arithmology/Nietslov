//! Recover a complete inverse-power interaction on a common sphere.
//! A Gram witness records the configuration without choosing an orientation.
use super::{integer, spend, Answer, Domain, Graph, Node, Result, Sphere};
use crate::{Int, Rational as Q};
use std::collections::{BTreeMap, BTreeSet};
#[path = "goal_energy_dual.rs"]
mod dual;

impl Graph {
    fn interaction(&self, id: usize) -> Option<(usize, u32, usize)> {
        let Node::Binary('*', a, b) = self.nodes[id] else {
            return None;
        };
        [(a, b), (b, a)].into_iter().find_map(|(t, distance)| {
            let (j, power) = match self.nodes[t] {
                Node::Power(j, 2) => (j, 1),
                Node::Var(_) => (t, 2),
                _ => return None,
            };
            let Node::Var(v) = self.nodes[j] else {
                return None;
            };
            matches!(self.domains[v], Domain::Positive | Domain::Nonnegative)
                .then_some((v, power, distance))
        })
    }

    pub(in crate::goal) fn energy_candidate(&self) -> bool {
        self.distinct.is_empty()
            && self.domains.contains(&Domain::Real)
            && self.rows.iter().enumerate().any(|(i, _)| {
                self.level(i)
                    .and_then(|(id, _)| self.interaction(id))
                    .is_some()
            })
    }
    pub(in crate::goal) fn energy(&self, left: &mut usize) -> Result<Option<Answer>> {
        if !self.energy_candidate() {
            return Ok(None);
        }
        let mut levels = vec![];
        let mut distances = vec![];
        let mut variables = BTreeMap::new();
        let mut scale = None;
        for i in 0..self.rows.len() {
            spend(left, 1)?;
            let Some((id, r)) = self.level(i) else {
                return Ok(None);
            };
            if let Some((v, e, d)) = self.interaction(id) {
                if variables.insert(v, e).is_some() || scale.replace(r).is_some_and(|a| a != r) {
                    return Ok(None);
                }
                distances.push(d);
            } else {
                levels.push((id, r));
            }
        }
        let mut aux = BTreeSet::new();
        let mut exponent = None;
        for id in self.split(self.target, '+', left)? {
            let (v, k) = match self.nodes[id] {
                Node::Power(v, k) => (v, k),
                _ => (id, 1),
            };
            let Node::Var(j) = self.nodes[v] else {
                return Ok(None);
            };
            let Some(power) = variables.get(&j) else {
                return Ok(None);
            };
            let order = k * power;
            if !aux.insert(j) || exponent.replace(order).is_some_and(|e| e != order) {
                return Ok(None);
            }
        }
        if aux.len() != variables.len() {
            return Ok(None);
        }
        let Some(Sphere {
            n,
            d,
            radius_squared,
            ..
        }) = self.coordinates(levels, distances, &aux, left)?
        else {
            return Ok(None);
        };
        let (Some(k), Some(scale)) = (exponent, scale) else {
            return Ok(None);
        };
        spend(left, n * n)?;
        // Each block gives a centered regular simplex. Blocks are orthogonal.
        let blocks = if n <= d + 1 {
            // Jensen, with equality at the mean off-diagonal product.
            vec![n]
        } else if n == 2 * d {
            // The quadratic support at -1 and 0 is sharp for opposite pairs.
            vec![2; d]
        } else if n == d + 2 && n >= 4 && k == 1 {
            if !dual::prove(n, left) {
                if *left == 0 {
                    return Err(super::super::EXHAUSTED.into());
                }
                return Ok(None);
            }
            vec![n / 2, n - n / 2]
        } else {
            return Ok(None);
        };
        Ok(Some(witness(
            &blocks,
            integer(scale) / (integer(radius_squared) * integer(2)),
            k,
        )))
    }
}
fn witness(blocks: &[usize], scale: Q, k: u32) -> Answer {
    let n = blocks.iter().sum::<usize>();
    let mut gram = vec![vec!["0".to_owned(); n]; n];
    let mut pairs = BTreeMap::<Q, usize>::new();
    let mut start = 0;
    for &m in blocks {
        let off = (-integer(1) / integer(m - 1)).to_string();
        for (i, row) in gram.iter_mut().enumerate().skip(start).take(m) {
            row[start..start + m].fill(off.clone());
            row[i] = "1".into();
        }
        *pairs
            .entry(&scale * integer(m - 1) / integer(m))
            .or_default() += m * (m - 1) / 2;
        *pairs.entry(scale.clone()).or_default() += start * m;
        start += m;
    }
    let mut rational = integer(0);
    let mut radicals = vec![];
    for (q, count) in pairs {
        if count == 0 {
            continue;
        }
        let coefficient = integer(count) * q.pow((k / 2) as i32);
        if k % 2 == 0 {
            rational += coefficient;
            continue;
        }
        let product: Int = q.numer() * q.denom();
        let root = product.sqrt();
        let factor = coefficient * integer(q.numer().clone());
        if &root * &root == product {
            rational += factor / integer(root);
        } else {
            radicals.push(format!("{factor}/sqrt({product})"));
        }
    }
    if rational != integer(0) {
        radicals.insert(0, rational.to_string());
    }
    Answer::GramExtremum {
        value: radicals.join("+"),
        gram,
    }
}
