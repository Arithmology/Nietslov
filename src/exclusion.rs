//! Point reachability under any finite word of rational affine updates.
//! Work backwards from the proposed event. A closed set of missing
//! predecessors proves exclusion even when the forward orbit is infinite.
use crate::{finite, Int, Rational as Q, Result};
use indexmap::IndexMap;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    Hit {
        seed: usize,
        word: Vec<usize>,
    },
    /// Each point stays at least its corresponding distance away.
    /// The first point is the target. Bounds need not be sharp.
    Separated {
        points: Vec<Q>,
        bounds: Vec<Q>,
    },
    /// No point in the list occurs. Repeating cycle before suffix
    /// approaches the first point arbitrarily closely.
    Limit {
        points: Vec<Q>,
        cycle: Vec<usize>,
        suffix: Vec<usize>,
    },
    /// Reachable denominators stay coprime to divisor. Together with
    /// the listed exclusions this rules out the target even though
    /// contracting images cover the invariant interval.
    Dense {
        points: Vec<Q>,
        divisor: Int,
    },
}

pub struct System<'a> {
    seeds: &'a [Q],
    updates: &'a [(Q, Q)],
    lower: Option<Q>,
    upper: Option<Q>,
    spacing: Option<Q>,
    cover: Option<Int>,
}

// The first parent of each predecessor gives a forward route to the target.
type Edge = (usize, usize); // action, vertex
type Search = IndexMap<Q, Option<Edge>>;
fn route(nodes: &Search, mut i: usize) -> Vec<usize> {
    let mut word = Vec::new();
    while let Some((action, parent)) = nodes[i] {
        word.push(action);
        i = parent;
    }
    word
}

impl<'a> System<'a> {
    /// Prepare invariant bounds once, independently of any target.
    pub fn new(seeds: &'a [Q], updates: &'a [(Q, Q)]) -> Result<Self> {
        let origin = seeds.first().ok_or("expected at least one seed")?;
        let mut lo = seeds.iter().min().unwrap().clone();
        let mut hi = seeds.iter().max().unwrap().clone();
        let (lower, upper) = if updates.iter().all(|(a, _)| !a.is_negative()) {
            for (a, b) in updates {
                if a < &Q::one() {
                    let fixed = b / (Q::one() - a);
                    lo = lo.min(fixed.clone());
                    hi = hi.max(fixed);
                }
            }
            (
                updates.iter().all(|(a, b)| a * &lo + b >= lo).then_some(lo),
                updates.iter().all(|(a, b)| a * &hi + b <= hi).then_some(hi),
            )
        } else if updates.iter().all(|(a, _)| a.abs() < Q::one()) {
            let r = updates.iter().fold(lo.abs().max(hi.abs()), |r, (a, b)| {
                r.max(b.abs() / (Q::one() - a.abs()))
            });
            (Some(-&r), Some(r))
        } else {
            (None, None)
        };

        // For integer slopes the differences from the origin remain
        // multiples of the gcd of seed differences and one-step offsets.
        let spacing = updates.iter().all(|(a, _)| a.is_integer()).then(|| {
            seeds
                .iter()
                .map(|x| x - origin)
                .chain(updates.iter().map(|(a, b)| a * origin + b - origin))
                .fold(Q::zero(), |g, d| {
                    Q::new(g.numer().gcd(d.numer()), g.denom().lcm(d.denom()))
                })
        });
        let cover = lower.as_ref().zip(upper.as_ref()).and_then(|(lo, hi)| {
            if lo == hi {
                return None;
            }
            // Every point has a preimage in the interval under a strict
            // contraction. Pulling back n times then running the word
            // from any seed gives error at most width * max_slope^n.
            let mut images: Vec<_> = updates
                .iter()
                .filter(|(a, _)| a.abs() < Q::one())
                .map(|(a, b)| {
                    if a.is_negative() {
                        (a * hi + b, a * lo + b)
                    } else {
                        (a * lo + b, a * hi + b)
                    }
                })
                .collect();
            images.sort_unstable();
            let mut end = lo;
            for (l, r) in &images {
                if l > end {
                    return None;
                }
                end = end.max(r);
            }
            if end < hi {
                return None;
            }
            // Reduced denominators can only inherit prime factors
            // from the seeds and the complete action list.
            Some(
                seeds
                    .iter()
                    .chain(updates.iter().flat_map(|(a, b)| [a, b]))
                    .fold(Int::one(), |d, x| d.lcm(x.denom())),
            )
        });
        Ok(Self {
            seeds,
            updates,
            lower,
            upper,
            spacing,
            cover,
        })
    }

    fn distance(&self, x: &Q) -> Q {
        let d = match (&self.lower, &self.upper) {
            (Some(lo), _) if x < lo => lo - x,
            (_, Some(hi)) if x > hi => x - hi,
            _ => Q::zero(),
        };
        let Some(step) = &self.spacing else {
            return d;
        };
        let origin = &self.seeds[0];
        let offset = if origin.is_zero() {
            x.abs()
        } else {
            (x - origin).abs()
        };
        if step.is_zero() {
            return offset;
        }
        let r = offset % step;
        if r.is_zero() {
            d
        } else {
            d.max(r.clone().min(step - r))
        }
    }

    // Strip every prime supported by the inputs without factoring.
    // A surviving factor excludes this point. Only use this shortcut
    // when the cover independently settles the distance question.
    fn forbidden(&self, x: &Q) -> Option<Int> {
        let base = self.cover.as_ref()?;
        let mut d = x.denom().clone();
        while !d.is_one() {
            let common = base.gcd(&d);
            if common.is_one() {
                return Some(d);
            }
            d /= common;
        }
        None
    }

    /// Return None if the budget for distinct inverse points runs out
    /// before a proof is found. The budget never certifies absence.
    pub fn discover(&self, target: &Q, budget: usize) -> Result<Option<Proof>> {
        if budget == 0 {
            return Ok(None);
        }
        let distance = self.distance(target);
        if distance.is_positive() {
            return Ok(Some(Proof::Separated {
                points: vec![target.clone()],
                bounds: vec![distance],
            }));
        }
        if let Some(divisor) = self.forbidden(target) {
            return Ok(Some(Proof::Dense {
                points: vec![target.clone()],
                divisor,
            }));
        }
        let mut divisor = Int::one();
        let mut nodes = Search::from([(target.clone(), None)]);
        let mut edges = Vec::new();
        let mut bounds = Vec::new();
        let mut truncated = false;
        while let Some((point, _)) = nodes.get_index(edges.len()) {
            let i = edges.len();
            let point = point.clone();
            let mut row = Vec::new();
            if let Some(seed) = self.seeds.iter().position(|x| x == &point) {
                return Ok(Some(Proof::Hit {
                    seed,
                    word: route(&nodes, i),
                }));
            }
            // Lattice points are already a full step apart. No
            // distance propagation is necessary in that case.
            let mut bound = self
                .spacing
                .clone()
                .unwrap_or_else(|| self.seeds.iter().map(|x| (x - &point).abs()).min().unwrap());
            for (action, (a, b)) in self.updates.iter().enumerate() {
                let delta = &point - b;
                if a.is_zero() {
                    if delta.is_zero() {
                        let mut word = vec![action];
                        word.extend(route(&nodes, i));
                        return Ok(Some(Proof::Hit { seed: 0, word }));
                    }
                    bound = bound.min(delta.abs());
                    continue;
                }
                let prior = delta / a;
                let d = self.distance(&prior);
                if !d.is_zero() {
                    if self.spacing.is_none() {
                        bound = bound.min(a.abs() * d);
                    }
                    continue;
                }
                if let Some(factor) = self.forbidden(&prior) {
                    divisor = divisor.lcm(&factor);
                    continue;
                }
                let entry = nodes.entry(prior);
                let j = entry.index();
                if j == budget {
                    // A pending point may still be a seed or a reset.
                    truncated = true;
                    continue;
                }
                entry.or_insert(Some((action, i)));
                if self.spacing.is_none() {
                    row.push((action, j));
                }
            }
            bounds.push(bound);
            edges.push(row);
        }
        if truncated {
            return Ok(None);
        }
        if !divisor.is_one() {
            return Ok(Some(Proof::Dense {
                points: nodes.into_keys().collect(),
                divisor,
            }));
        }
        self.separate(nodes, edges, bounds).map(Some)
    }

    // Relax d[i] <= |a| d[j] along each inverse edge. Every chosen
    // successor records a strict improvement. Around a chosen cycle,
    // at least one successor has become strictly smaller since its
    // predecessor's last update (including a self-update).
    // Multiplying around the cycle therefore gives a factor below one.
    // Without such cycles the minima are attained on simple paths.
    fn separate(&self, nodes: Search, edges: Vec<Vec<Edge>>, mut bounds: Vec<Q>) -> Result<Proof> {
        if self.spacing.is_some() {
            return Ok(Proof::Separated {
                bounds,
                points: nodes.into_keys().collect(),
            });
        }
        let mut next: Vec<_> = (0..nodes.len()).collect();
        let mut actions = vec![None; nodes.len()];
        loop {
            let mut changed = false;
            for (i, row) in edges.iter().enumerate().rev() {
                for &(action, j) in row {
                    let candidate = self.updates[action].0.abs() * &bounds[j];
                    if candidate < bounds[i] {
                        bounds[i] = candidate;
                        next[i] = j;
                        actions[i] = Some(action);
                        changed = true;
                    }
                }
            }
            if !changed {
                return Ok(Proof::Separated {
                    points: nodes.into_keys().collect(),
                    bounds,
                });
            }
            for path in finite::cycles(&next)? {
                if actions[path[0]].is_some() {
                    let suffix = route(&nodes, path[0]);
                    let cycle = path.iter().rev().map(|&j| actions[j].unwrap()).collect();
                    return Ok(Proof::Limit {
                        points: nodes.into_keys().collect(),
                        cycle,
                        suffix,
                    });
                }
            }
        }
    }

    fn apply(&self, x: &Q, word: &[usize]) -> Option<Q> {
        word.iter().try_fold(x.clone(), |x, &i| {
            let (a, b) = self.updates.get(i)?;
            Some(a * x + b)
        })
    }

    /// Check only the supplied witness and local induction obligations.
    /// No search, depth limit or trust in a reported verdict is required.
    pub fn verify(&self, target: &Q, proof: &Proof) -> bool {
        let (points, bounds, divisor) = match proof {
            Proof::Dense { points, divisor } => {
                if divisor <= &Int::one()
                    || !self
                        .cover
                        .as_ref()
                        .is_some_and(|base| base.gcd(divisor).is_one())
                    || !self.distance(target).is_zero()
                {
                    return false;
                }
                (points, None, Some(divisor))
            }
            Proof::Hit { seed, word } => {
                return self
                    .seeds
                    .get(*seed)
                    .and_then(|x| self.apply(x, word))
                    .as_ref()
                    == Some(target)
            }
            Proof::Separated { points, bounds } => {
                if bounds.len() != points.len() || !bounds.iter().all(Q::is_positive) {
                    return false;
                }
                (points, Some(bounds), None)
            }
            Proof::Limit {
                points,
                cycle,
                suffix,
            } => {
                let Some(b) = self.apply(&Q::zero(), cycle) else {
                    return false;
                };
                let a = self.apply(&Q::one(), cycle).unwrap() - &b;
                if a.abs() >= Q::one()
                    || self.apply(&(b / (Q::one() - a)), suffix).as_ref() != Some(target)
                {
                    return false;
                }
                (points, None, None)
            }
        };
        let forbidden = |x: &Q| divisor.is_some_and(|d| !x.denom().gcd(d).is_one());
        let ids: std::collections::HashMap<_, _> =
            points.iter().enumerate().map(|(i, x)| (x, i)).collect();
        if points.first() != Some(target) || ids.len() != points.len() {
            return false;
        }
        for (i, q) in points.iter().enumerate() {
            let enough = |d: Q| bounds.map_or_else(|| d.is_positive(), |r| d >= r[i]);
            if forbidden(q) || enough(self.distance(q)) {
                continue;
            }
            if !self.seeds.iter().all(|x| enough((x - q).abs())) {
                return false;
            }
            for (a, b) in self.updates {
                if a.is_zero() {
                    if !enough((b - q).abs()) {
                        return false;
                    }
                    continue;
                }
                let p = (q - b) / a;
                if forbidden(&p) || enough(a.abs() * self.distance(&p)) {
                    continue;
                }
                let Some(&j) = ids.get(&p) else {
                    return false;
                };
                if let Some(r) = bounds {
                    if !enough(a.abs() * &r[j]) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Portable witness for a non-attained limit under increasing affine maps.
/// The problem travels with the witness. No search state or verifier is needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    pub seeds: Vec<Q>,
    pub updates: Vec<(Q, Q)>,
    pub target: Q,
    pub interval: [Q; 2],
    pub points: Vec<Q>,
    pub cycle: Vec<usize>,
    pub suffix: Vec<usize>,
}

impl System<'_> {
    /// Export only a discovered cyclic limit with a bounded invariant interval.
    pub fn certify(&self, target: &Q, budget: usize) -> Result<Certificate> {
        let proof = self
            .discover(target, budget)?
            .ok_or("search inconclusive")?;
        let (
            Proof::Limit {
                points,
                cycle,
                suffix,
            },
            Some(lo),
            Some(hi),
        ) = (proof, &self.lower, &self.upper)
        else {
            return Err("certificate requires a cyclic limit on a bounded interval".into());
        };
        if !self.updates.iter().all(|(a, _)| a.is_positive()) {
            return Err("certificate requires strictly increasing updates".into());
        }
        Ok(Certificate {
            seeds: self.seeds.to_vec(),
            updates: self.updates.to_vec(),
            target: target.clone(),
            interval: [lo.clone(), hi.clone()],
            points,
            cycle,
            suffix,
        })
    }
}

impl Certificate {
    pub fn proof(&self) -> Proof {
        Proof::Limit {
            points: self.points.clone(),
            cycle: self.cycle.clone(),
            suffix: self.suffix.clone(),
        }
    }

    /// Check the supplied invariant directly, without rediscovering it.
    pub fn verify(&self) -> bool {
        let [lo, hi] = &self.interval;
        if self.seeds.is_empty()
            || !self
                .seeds
                .iter()
                .chain(&self.points)
                .all(|x| lo <= x && x <= hi)
            || !self
                .updates
                .iter()
                .all(|(a, b)| a.is_positive() && a * lo + b >= *lo && a * hi + b <= *hi)
        {
            return false;
        }
        let system = System {
            seeds: &self.seeds,
            updates: &self.updates,
            lower: Some(lo.clone()),
            upper: Some(hi.clone()),
            spacing: None,
            cover: None,
        };
        system.verify(&self.target, &self.proof())
    }
}

/// A finite partition discovered without a target. Reachable residues
/// are given in discovery order so verification can check both halves.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Residues {
    pub modulus: usize,
    pub reachable: Vec<usize>,
    pub excluded: Vec<usize>,
}

impl Residues {
    fn implies(&self, m: usize, r: usize) -> bool {
        m % self.modulus == 0 && self.excluded.binary_search(&(r % self.modulus)).is_ok()
    }
}

impl System<'_> {
    // Reduction commutes with every permitted action when all input
    // denominators are invertible. Otherwise this quotient is unusable.
    fn quotient(&self, m: usize) -> Option<(Vec<usize>, Vec<Vec<usize>>)> {
        let modulus = Int::from(m);
        let reduce = |x: &Q| {
            let n = if x.is_integer() {
                x.numer().mod_floor(&modulus)
            } else {
                (x.numer() * x.denom().modinv(&modulus)?).mod_floor(&modulus)
            };
            usize::try_from(n).ok()
        };
        let starts = self.seeds.iter().map(reduce).collect::<Option<Vec<_>>>()?;
        let steps = self
            .updates
            .iter()
            .map(|(a, b)| Some((reduce(a)? as u128, reduce(b)? as u128)))
            .collect::<Option<Vec<_>>>()?;
        let graph = (0..m)
            .map(|x| {
                steps
                    .iter()
                    .map(|(a, b)| ((a * x as u128 + b) % m as u128) as usize)
                    .collect()
            })
            .collect();
        Some((starts, graph))
    }

    /// Find whole families of excluded values without a target or
    /// modulus. Charge m states for each attempted modulus m = 2,3,...
    /// Omit a partition if smaller divisors already explain all its gaps.
    pub fn exclusions(&self, mut budget: usize) -> Result<Vec<Residues>> {
        let mut proofs: Vec<Residues> = vec![];
        for m in 2.. {
            if m > budget {
                break;
            }
            budget -= m;
            let Some((seeds, graph)) = self.quotient(m) else {
                continue;
            };
            let reachable = finite::reachable(&graph, &seeds, None)?.states;
            if reachable.len() == m {
                continue;
            }
            let mut possible = vec![false; m];
            for &r in &reachable {
                possible[r] = true;
            }
            let excluded: Vec<_> = (0..m).filter(|&r| !possible[r]).collect();
            if excluded
                .iter()
                .any(|&r| !proofs.iter().any(|p| p.implies(m, r)))
            {
                proofs.push(Residues {
                    modulus: m,
                    reachable,
                    excluded,
                });
            }
        }
        Ok(proofs)
    }

    /// Check just the claimed modulus. Every reached residue needs a
    /// seed or earlier predecessor, and no move may enter the complement.
    pub fn verify_residues(&self, proof: &Residues) -> bool {
        let m = proof.modulus;
        if m < 2 || proof.excluded.is_empty() || proof.reachable.len() + proof.excluded.len() != m {
            return false;
        }
        let Some((seeds, graph)) = self.quotient(m) else {
            return false;
        };
        let mut seen = vec![false; m];
        for s in seeds {
            seen[s] = true;
        }
        let mut used = vec![false; m];
        for &r in &proof.reachable {
            if r >= m || !seen[r] || used[r] {
                return false;
            }
            used[r] = true;
            for &y in &graph[r] {
                seen[y] = true;
            }
        }
        proof
            .excluded
            .iter()
            .copied()
            .eq((0..m).filter(|&r| !seen[r]))
    }
}
