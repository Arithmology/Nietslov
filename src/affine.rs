//! Exact finite observations of unbounded nonnegative integer dynamics.
use crate::{finite::Machine, Nat, Result};
use num_integer::Integer;
use num_traits::Zero;
use std::collections::BTreeSet;

pub struct Observable {
    /// The first seed supplies the default start. Each output row records
    /// the strict comparisons in caller order.
    pub machine: Machine<Vec<bool>>,
    /// Initial class of each supplied seed.
    pub starts: Vec<usize>,
    /// Half-open intervals by state, with no upper bound for the last ray.
    pub intervals: Vec<(Nat, Option<Nat>)>,
}

/// Discover the minimal reachable machine for updates x -> a*x+b and
/// observations x < t. All operands are nonnegative integers. Return None
/// if the full partition (including unreachable intervals) exceeds budget.
pub fn discover(
    seeds: &[Nat],
    updates: &[(Nat, Nat)],
    below: &[Nat],
    budget: usize,
) -> Result<Option<Observable>> {
    if seeds.is_empty() {
        return Err("expected at least one seed".into());
    }
    // A cut t distinguishes all x < t from all x >= t. Prepending one
    // action gives a constant test or a cut at ceil((t-b)/a) <= t.
    // Strict predecessors can therefore be processed in descending order.
    let mut pending = BTreeSet::from([Nat::zero()]);
    for t in below {
        pending.insert(t.clone());
        if pending.len() > budget {
            return Ok(None);
        }
    }
    let mut cuts = Vec::new();
    while let Some(t) = pending.pop_last() {
        if cuts.len() == budget {
            return Ok(None);
        }
        for (a, b) in updates {
            if !a.is_zero() && b < &t {
                let prior = (&t - b).div_ceil(a);
                if prior < t {
                    pending.insert(prior);
                    if cuts.len() + pending.len() >= budget {
                        return Ok(None);
                    }
                }
            }
        }
        cuts.push(t);
    }
    cuts.reverse();

    // Every action takes an entire interval into one interval. Explore
    // from the seeds using the lower endpoint as a representative.
    let mut ids = vec![usize::MAX; cuts.len()];
    let mut queue = Vec::new();
    let mut intern = |x: &Nat, queue: &mut Vec<usize>| {
        let i = cuts.partition_point(|t| t <= x) - 1;
        if ids[i] == usize::MAX {
            ids[i] = queue.len();
            queue.push(i);
        }
        ids[i]
    };
    let starts: Vec<_> = seeds.iter().map(|x| intern(x, &mut queue)).collect();
    let mut machine = Machine {
        start: starts[0],
        next: vec![],
        out: vec![],
    };
    let mut intervals = Vec::new();
    while let Some(&i) = queue.get(intervals.len()) {
        let x = &cuts[i];
        intervals.push((x.clone(), cuts.get(i + 1).cloned()));
        machine.out.push(below.iter().map(|t| x < t).collect());
        machine.next.push(
            updates
                .iter()
                .map(|(a, b)| intern(&(a * x + b), &mut queue))
                .collect(),
        );
    }
    Ok(Some(Observable {
        machine,
        starts,
        intervals,
    }))
}
