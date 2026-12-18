//! Discover infinite families of paths that meet paths from smaller starts.
//! Branch r of a table of length d sends d*k+r to p*k+q.
use crate::{Nat, Result};
use indexmap::IndexSet;
use num_integer::Integer;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::HashMap;

pub const DEFAULT_BUDGET: usize = 8_000_000;
const MAX_STEPS: usize = 256;

/// For every natural t the paths from bases[i] + strides[i]*t meet
/// after steps[i] updates, and the second start is positive and smaller.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Rule {
    pub steps: [usize; 2],
    pub bases: [u64; 2],
    pub strides: [Nat; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    pub branches: Vec<[u64; 2]>,
    pub rules: Vec<Rule>,
}

pub struct Discovery {
    /// Last completely processed start, including the initial reference 1.
    pub through: u64,
    pub work: usize,
    pub drops: u64,
    /// Starts with a certified meeting and no direct drop within depth.
    pub reduced: u64,
    pub unresolved: Vec<u64>,
    pub certificate: Option<Certificate>,
}

fn step(branches: &[[u64; 2]], x: u64) -> Result<u64> {
    let d = branches.len() as u64;
    let [p, q] = branches[(x % d) as usize];
    p.checked_mul(x / d)
        .and_then(|v| v.checked_add(q))
        .ok_or_else(|| "sampled orbit exceeds u64".into())
}

impl Rule {
    fn reduce(&self, n: u64) -> Option<u64> {
        let delta = n.checked_sub(self.bases[0])?;
        if delta == 0 {
            return Some(self.bases[1]);
        }
        // A stride larger than u64 admits only the base in this query domain.
        let stride = self.strides[0].to_u64()?;
        if delta % stride != 0 {
            return None;
        }
        Some(self.bases[1] + self.strides[1].to_u64()? * (delta / stride))
    }

    // Replay the two affine progressions without using discovery or samples.
    fn valid(&self, branches: &[[u64; 2]]) -> bool {
        let [n, m] = self.bases;
        let [d, e] = &self.strides;
        if m == 0 || m >= n || e.is_zero() || e > d || self.steps.iter().any(|&a| a > MAX_STEPS) {
            return false;
        }
        let modulus = branches.len() as u64;
        let endpoint = |i: usize| {
            let mut stride = self.strides[i].clone();
            let mut base = Nat::from(self.bases[i]);
            if !stride.is_multiple_of(&Nat::from(modulus).pow(self.steps[i] as u32)) {
                return None;
            }
            for _ in 0..self.steps[i] {
                let [p, q] = branches[(&base % modulus).to_usize()?];
                base = base / modulus * p + q;
                stride = stride / modulus * p;
            }
            Some((stride, base))
        };
        endpoint(0).is_some_and(|x| Some(x) == endpoint(1))
    }
}

impl Certificate {
    /// Verify once, then return the first matching (rule index, smaller start)
    /// for each input. A miss makes no claim about other possible reductions.
    pub fn apply(&self, starts: &[u64]) -> Result<Vec<Option<(usize, u64)>>> {
        if !self.verify() {
            return Err("invalid reduction certificate".into());
        }
        Ok(starts
            .iter()
            .map(|&n| {
                self.rules
                    .iter()
                    .enumerate()
                    .find_map(|(i, r)| Some((i, r.reduce(n)?)))
            })
            .collect())
    }

    pub fn verify(&self) -> bool {
        !self.branches.is_empty()
            && !self.rules.is_empty()
            && self.rules.iter().all(|r| r.valid(&self.branches))
    }
}

// Shifting a start by d^a preserves all a branch choices. Its endpoint
// then moves by the product of those branches' multipliers.
fn product(branches: &[[u64; 2]], mut x: u64, steps: usize) -> Result<Nat> {
    let mut p = Nat::one();
    for _ in 0..steps {
        p *= branches[(x % branches.len() as u64) as usize][0];
        x = step(branches, x)?;
    }
    Ok(p)
}

fn lift(branches: &[[u64; 2]], n: u64, m: u64, a: usize, b: usize) -> Result<Option<Rule>> {
    let p = product(branches, n, a)?;
    let q = product(branches, m, b)?;
    let g = p.gcd(&q);
    let power = |k| Nat::from(branches.len()).pow(k as u32);
    let (d, e) = if g.is_zero() {
        let stride = power(a.max(b));
        (stride.clone(), stride)
    } else {
        (power(a) * (q / &g), power(b) * (p / g))
    };
    if e.is_zero() || e > d {
        return Ok(None);
    }
    // Move back to the earliest parameter preserving strict order and positivity.
    let mut k = Nat::from(m - 1) / &e;
    if d > e {
        k = k.min(Nat::from(n - m - 1) / (&d - &e));
    }
    let rule = Rule {
        steps: [a, b],
        bases: [
            n - (&k * &d).to_u64().unwrap(),
            m - (&k * &e).to_u64().unwrap(),
        ],
        strides: [d, e],
    };
    Ok(Some(rule))
}

/// Scan starts 1..=through. Try the earliest meeting with an earlier start
/// within depth and up to extra additional steps on the smaller side.
/// Budget counts visited states. Exhaustion leaves a complete prefix.
pub fn discover(
    branches: &[[u64; 2]],
    through: u64,
    depth: usize,
    extra: usize,
    budget: usize,
) -> Result<Discovery> {
    if branches.is_empty() || through < 2 || depth.saturating_add(extra) > MAX_STEPS {
        return Err("expected branches, through >= 2 and depth + extra <= 256".into());
    }
    let mut out = Discovery {
        through: 0,
        work: 0,
        drops: 0,
        reduced: 0,
        unresolved: vec![],
        certificate: None,
    };
    let mut best = HashMap::<u64, (usize, u64)>::new();
    let mut rules = IndexSet::new();
    let mut path = Vec::new();
    'starts: for n in 1..=through {
        path.clear();
        let mut x = n;
        let mut meeting = None;
        let mut drop = false;
        for a in 0..=depth + extra {
            if out.work == budget {
                break 'starts;
            }
            out.work += 1;
            // A smaller positive state is already indexed from time zero.
            // From here its entire suffix has an equally good or earlier visitor.
            if x > 0 && x < n {
                drop = a <= depth;
                break;
            }
            let old = best.get(&x).copied();
            if let Some((b, m)) = old {
                if meeting.is_none() && a <= depth && b <= a + extra {
                    meeting = Some((m, a, b));
                }
            }
            if old.is_none_or(|(b, _)| a < b) {
                path.push((x, a));
            }
            if a < depth + extra {
                x = step(branches, x)?;
            }
        }
        // Defer insertion to exclude self-meetings. Cycles can revisit a state.
        for &(y, a) in &path {
            let entry = best.entry(y).or_insert((a, n));
            if a < entry.0 {
                *entry = (a, n);
            }
        }
        out.through = n;
        if n == 1 {
            continue;
        }
        if drop {
            out.drops += 1;
            continue;
        }
        if let Some((m, a, b)) = meeting {
            if let Some(rule) = lift(branches, n, m, a, b)? {
                rules.insert(rule);
                out.reduced += 1;
                continue;
            }
        }
        out.unresolved.push(n);
    }
    if !rules.is_empty() {
        let cert = Certificate {
            branches: branches.to_vec(),
            rules: rules.into_iter().collect(),
        };
        if !cert.verify() {
            return Err("invalid inferred reduction".into());
        }
        out.certificate = Some(cert);
    }
    Ok(out)
}
