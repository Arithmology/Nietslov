//! Compare backward propagation of observable boundaries with forward
//! exploration of an independently bounded integer register.
use super::sample;
use crate::{
    affine,
    finite::{self, Machine},
    history::History,
    Nat, Result,
};
use serde_json::{json, Value};

// For these rules, a value >= limit stays there or resets to the digit.
// Thus the final raw state represents the whole ray.
fn register(a: usize, radix: usize, below: &[usize], limit: usize) -> Machine<Vec<bool>> {
    Machine {
        start: 0,
        next: (0..=limit)
            .map(|x| (0..radix).map(|b| (a * x + b).min(limit)).collect())
            .collect(),
        out: (0..=limit)
            .map(|x| below.iter().map(|&t| x < t).collect())
            .collect(),
    }
}

fn actions(a: usize, radix: usize) -> Vec<(Nat, Nat)> {
    (0..radix).map(|i| (a.into(), i.into())).collect()
}

pub fn arithmetic() -> Result<Value> {
    let mut cases = vec![];
    for (a, radix, seeds, below) in [
        (0, 2, vec![0], vec![1, 64]),
        (1, 2, vec![0], vec![1, 64]),
        (2, 2, vec![0], vec![1, 64]),
        (3, 2, vec![0], vec![1, 64]),
        (3, 2, vec![0], vec![1]),
        (3, 2, vec![0], vec![1, 32, 64]),
        (3, 2, vec![0, 2], vec![1, 64]),
        (3, 3, vec![0], vec![1, 64]),
    ] {
        let nat = |v: &[usize]| v.iter().copied().map(Nat::from).collect::<Vec<_>>();
        let model = affine::discover(&nat(&seeds), &actions(a, radix), &nat(&below), 65)?
            .ok_or("partition exhausted")?;
        let mut raw = register(a, radix, &below, 64);
        let mut machine = model.machine;
        let reachable = finite::reachable(&raw.next, &seeds, None)?.states.len();
        for (&seed, &start) in seeds.iter().zip(&model.starts) {
            raw.start = seed;
            machine.start = start;
            if finite::distinguish(&raw, &machine)?.is_some() {
                return Err(format!("changed output for multiplier {a} at seed {seed}"));
            }
        }
        // Every pair of discovered states must have a separating word.
        let mut other = machine.clone();
        let size = machine.next.len();
        for i in 0..size {
            machine.start = i;
            for j in 0..i {
                other.start = j;
                if finite::distinguish(&machine, &other)?.is_none() {
                    return Err("indistinguishable states".into());
                }
            }
        }
        cases.push(
            json!({"multiplier":a,"digits":radix,"seeds":seeds,"below":below,
            "reachable_register_states":reachable,"classes":size}),
        );
    }

    // Same question with a larger threshold. The old path needs the
    // register as input. Exclude its construction from the timing.
    let mut timing = vec![];
    for limit in [64usize, 4096] {
        let raw = register(3, 2, &[1, limit], limit);
        let seeds = [Nat::default()];
        let updates = actions(3, 2);
        let below = [1usize.into(), limit.into()];
        let discover = || {
            affine::discover(&seeds, &updates, &below, limit + 1)?
                .ok_or_else(|| "partition exhausted".to_string())
        };
        let model = discover()?;
        let count = History::new(&raw)?
            .classes()
            .into_iter()
            .flatten()
            .max()
            .unwrap()
            + 1;
        if model.machine.next.len() != count || finite::distinguish(&raw, &model.machine)?.is_some()
        {
            return Err("forward and backward models disagree".into());
        }
        timing.push(json!({"threshold":limit, "classes":count,
           "register_history":sample(20, || History::new(&raw))?,
           "affine":sample(100,discover)?}));
    }
    Ok(json!({"cases":cases,"preparation":timing}))
}
