//! Count reachability behaviors of unknown functions on labeled sites.
//! Each connected component is a cycle with in-trees. Contract the cycle:
//! reachability forgets its internal order and which member a tree enters,
//! but determines the entire contracted tree by immediate succession.
use super::{Objective, Split};
use crate::Result;

// A histogram groups answers by the number of sites of each color they
// contain. Sites have the same color iff their seed/response memberships
// agree throughout the transcript and they agree on the candidate seed.
type Hist = Vec<(usize, u64)>;

#[derive(Default)]
struct Forest {
    tree: Hist,
    trees: Hist,
    component: Hist,
    components: Hist,
}

// Reuse one dense accumulator, storing only occupied bins between steps.
struct Bins {
    counts: Vec<u64>,
    used: Vec<usize>,
}

impl Bins {
    fn add(&mut self, answer: usize, n: u64) {
        if self.counts[answer] == 0 {
            self.used.push(answer);
        }
        self.counts[answer] += n;
    }

    fn take(&mut self) -> Hist {
        self.used
            .drain(..)
            .map(|k| (k, std::mem::take(&mut self.counts[k])))
            .collect()
    }
}

fn colors(sites: usize, observations: &[(usize, usize)], query: usize) -> Vec<usize> {
    let mut groups = vec![(1 << sites) - 1];
    for mask in observations
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .chain([query])
    {
        for i in 0..groups.len() {
            let part = groups[i] & mask;
            if part != 0 && part != groups[i] {
                groups[i] ^= part;
                groups.push(part);
            }
        }
    }
    groups
}

// Split off the tree (or whole connected component) containing a fixed
// label, so no ordering of siblings is counted. Subsets are labeled even
// when their histograms are shared. Disjoint answer codes add without carry.
fn forest(set: usize, code: &[usize], dp: &[Forest], bins: &mut Bins, whole: bool) -> Hist {
    let rest = set & (set - 1);
    let mut part = rest;
    loop {
        let left = &dp[code[set ^ part]];
        let right = &dp[code[part]];
        let (one, more) = if whole {
            (&left.component, &right.components)
        } else {
            (&left.tree, &right.trees)
        };
        for &(a, x) in one {
            for &(b, y) in more {
                bins.add(a + b, x * y);
            }
        }
        if part == 0 {
            break;
        }
        part = (part - 1) & rest;
    }
    bins.take()
}

fn partition(
    sites: usize,
    history: &[(usize, usize)],
    probe: usize,
) -> Result<(u64, Split, usize)> {
    // Mixed-radix encoding of a subset's color counts. A submultiset has
    // smaller code, so these representatives are already in dependency order.
    let mut code = vec![0; 1 << sites];
    let mut size = 1;
    for group in colors(sites, history, probe) {
        for (mask, key) in code.iter_mut().enumerate() {
            *key += size * (mask & group).count_ones() as usize;
        }
        size *= group.count_ones() as usize + 1;
    }
    let mut representative = vec![0; size];
    let mut copies = vec![0u64; size];
    for (mask, &i) in code.iter().enumerate() {
        representative[i] = mask;
        copies[i] += 1;
    }
    let mut dp: Vec<_> = (0..size).map(|_| Forest::default()).collect();
    dp[0].trees.push((0, 1));
    dp[0].components.push((0, 1));
    let mut bins = Bins {
        counts: vec![0; size],
        used: vec![],
    };
    'sets: for (id, &set) in representative.iter().enumerate().skip(1) {
        let mut roots = set;
        for &(seed, response) in history {
            // Nothing enters a subtree from outside. A root is reached
            // exactly when the subtree contains an activated site.
            if set & seed == 0 {
                if set & response != 0 {
                    continue 'sets;
                }
            } else {
                roots &= response;
            }
        }
        let reached = set & probe != 0;
        let mut cycle = roots;
        while cycle != 0 {
            let extra = if reached { code[cycle] } else { 0 };
            for &(a, count) in &dp[code[set ^ cycle]].trees {
                bins.add(a + extra, count);
            }
            cycle = (cycle - 1) & roots;
        }
        dp[id].component = bins.take();
        while roots != 0 {
            let root = roots & roots.wrapping_neg();
            let extra = if reached { code[root] } else { 0 };
            for &(a, count) in &dp[code[set ^ root]].trees {
                bins.add(a + extra, count);
            }
            roots ^= root;
        }
        dp[id].tree = bins.take();
        dp[id].trees = forest(set, &code, &dp, &mut bins, false);
        dp[id].components = forest(set, &code, &dp, &mut bins, true);
    }
    let mut total = 0;
    let mut worst = 0;
    let mut squares = 0u128;
    for &(k, mass) in &dp[size - 1].components {
        // Equal numbers of behaviors yield each individual labeled answer.
        debug_assert_eq!(mass % copies[k], 0);
        let one = mass / copies[k];
        total += mass;
        worst = worst.max(one);
        squares += u128::from(mass) * u128::from(one);
    }
    if total == 0 {
        return Err("no successor behavior fits these observations".into());
    }
    // When the total is one, its answer color class also has size one.
    let representative_answer = representative[dp[size - 1].components[0].0];
    Ok((
        total,
        Split {
            probe,
            worst: worst.into(),
            sum_squares: squares.into(),
        },
        representative_answer,
    ))
}

#[derive(Debug)]
pub struct SuccessorSweep {
    pub remaining: u64,
    pub split: Option<Split>,
    /// Singleton responses when identified. Union them to answer any seed.
    pub resolved: Option<Vec<usize>>,
}

/// Score distinct reachability behaviors, not labeled wirings. Masks use
/// bit i for site i. By default compare all seed sizes at the start, then
/// singleton seeds, whose responses determine all unions. Explicit probes
/// restrict scoring only. A nonseparating best split can then remain.
/// A missing split certifies one behavior in this family only.
pub fn successor_sweep(
    sites: usize,
    observations: &[(usize, usize)],
    probes: Option<&[usize]>,
    objective: Objective,
) -> Result<SuccessorSweep> {
    // At 14 sites every count fits u64 (at most 14^14 functions or
    // 15^13 rooted forests), every sum of squares fits u128.
    if !(1..=14).contains(&sites) {
        return Err("expected 1 to 14 successor sites".into());
    }
    let end = 1 << sites;
    if observations.iter().any(|&(s, r)| r >= end || s & !r != 0) {
        return Err("expected in-domain responses containing their seeds".into());
    }
    let defaults;
    let candidates = if let Some(p) = probes {
        if p.is_empty() || p.iter().any(|&q| q >= end) {
            return Err("expected nonempty in-domain probes".into());
        }
        p
    } else {
        defaults = if observations.is_empty() {
            (1..=sites).map(|n| (1 << n) - 1).collect::<Vec<_>>()
        } else {
            colors(sites, observations, 0)
                .iter()
                .map(|&g| g & g.wrapping_neg())
                .filter(|q| !observations.iter().any(|(s, _)| q == s))
                .collect()
        };
        // All singletons observed still requires a consistency check.
        if defaults.is_empty() {
            &[0][..]
        } else {
            &defaults
        }
    };
    let mut best = None;
    let mut remaining = 0;
    for &probe in candidates {
        let (count, split, _) = partition(sites, observations, probe)?;
        if count == 1 {
            let mut rows = Vec::with_capacity(sites);
            for i in 0..sites {
                let q = 1 << i;
                let answer = match observations.iter().find(|(s, _)| *s == q) {
                    Some(&(_, a)) => a,
                    None => partition(sites, observations, q)?.2,
                };
                rows.push(answer);
            }
            return Ok(SuccessorSweep {
                remaining: 1,
                split: None,
                resolved: Some(rows),
            });
        }
        remaining = count;
        split.consider(&mut best, objective);
    }
    Ok(SuccessorSweep {
        remaining,
        split: best,
        resolved: None,
    })
}
