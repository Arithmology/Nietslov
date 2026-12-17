//! Can a machine discover which parts of an arbitrary history form a set?
use super::{
    implications::{systems, N},
    sample,
};
use crate::{
    finite::{self, Machine},
    history::History,
    Result,
};
use serde_json::{json, Value};

type Device = Machine<bool>;

// Independent control for one candidate. Remember a single bit saying
// whether a occurred, defer it and apply it once when reporting output.
fn defer(m: &Device, a: usize) -> Device {
    let n = m.next.len();
    let mut next = Vec::new();
    let mut out = Vec::new();
    for seen in [0, n] {
        for (q, row) in m.next.iter().enumerate() {
            next.push(
                row.iter()
                    .enumerate()
                    .map(|(b, r)| if a == b { q + n } else { r + seen })
                    .collect(),
            );
            out.push(m.out[if seen == 0 { q } else { row[a] }]);
        }
    }
    Machine {
        start: m.start,
        next,
        out,
    }
}

fn replay(m: &Device, word: &[usize]) -> bool {
    m.out[word.iter().fold(m.start, |q, &a| m.next[q][a])]
}

fn check<'a>(m: &'a Device, deferred: &[Device]) -> Result<History<'a, bool>> {
    let h = History::new(m)?;
    for (a, control) in deferred.iter().enumerate() {
        let safe = finite::distinguish(m, control)?.is_none();
        if safe != h.set_actions().contains(&a) {
            return Err(format!("disagreement on action {a}"));
        }
    }
    if h.witnesses().len() + h.set_actions().len() != deferred.len() {
        return Err("missing witness".into());
    }
    for w in h.witnesses() {
        let erase = |word: &[usize]| {
            word.iter()
                .copied()
                .filter(|&a| a != w.action)
                .collect::<Vec<_>>()
        };
        if !w.left.contains(&w.action)
            || !w.right.contains(&w.action)
            || erase(&w.left) != erase(&w.right)
            || replay(m, &w.left) == replay(m, &w.right)
        {
            return Err("invalid separating histories".into());
        }
    }
    Ok(h)
}

pub fn histories() -> Result<Value> {
    // All labeled three-state machines with two actions and a binary output.
    let mut counts = [0usize; 3];
    let mut constant = 0;
    for table in 0..3usize.pow(6) {
        let next: Vec<Vec<_>> = (0..3)
            .map(|q| {
                (0..2)
                    .map(|a| (table / 3usize.pow(2 * q + a)) % 3)
                    .collect()
            })
            .collect();
        let reachable = finite::reachable(&next, &[0], None)?.states;
        for bits in 0..8 {
            let m = Machine {
                start: 0,
                next: next.clone(),
                out: (0..3).map(|q| bits & (1 << q) != 0).collect(),
            };
            let h = check(&m, &[defer(&m, 0), defer(&m, 1)])?;
            counts[h.set_actions().len()] += 1;
            constant += usize::from(reachable.iter().all(|&q| m.out[q] == m.out[0]));
        }
    }

    // Positive control. Only a parity bit reveals anything about the hidden
    // legal readings. The phase makes raw actions sensitive to order and
    // repetition, even though no output ever reveals it.
    const PHASES: usize = 5;
    let words: Vec<Vec<_>> = (0..1 << N)
        .map(|mask| (0..N).filter(|i| mask & (1 << i) != 0).collect())
        .collect();
    let mut batch = Vec::new();
    let mut immediate_errors = 0;
    for (successor, _) in systems() {
        let legal: Vec<_> = (0..1 << N)
            .filter(|mask: &usize| {
                successor
                    .iter()
                    .enumerate()
                    .all(|(i, j)| mask & (1 << i) == 0 || mask & (1 << j) != 0)
            })
            .collect();
        let mut m = Machine {
            start: 0,
            next: vec![],
            out: vec![],
        };
        for mask in 0..1 << N {
            let odd = legal.iter().filter(|&&y| mask & !y == 0).count() % 2 == 1;
            for phase in 0..PHASES {
                m.out.push(odd);
                m.next.push(
                    (0..N)
                        .map(|a| (mask | (1 << a)) * PHASES + (2 * phase + a + 1) % PHASES)
                        .collect(),
                );
            }
        }
        let deferred: Vec<_> = (0..N).map(|a| defer(&m, a)).collect();
        let h = check(&m, &deferred)?;
        if h.set_actions().len() != N {
            return Err("missed a set action".into());
        }
        let graph: Vec<_> = successor.iter().map(|&j| vec![j]).collect();
        for word in &words {
            let rec = h.record(word)?;
            let mut expected = finite::reachable(&graph, word, None)?.states;
            expected.sort_unstable();
            if rec.closed != expected
                || !rec.ordered.is_empty()
                || replay(&m, rec.closed) != *rec.output
            {
                return Err(format!("wrong closure for {successor:?} at {word:?}"));
            }
            for a in 0..N {
                let mut extended = word.clone();
                extended.push(a);
                immediate_errors +=
                    usize::from(!expected.contains(&a) && replay(&m, &extended) == *rec.output);
            }
        }
        batch.push((m, deferred));
    }
    // Same classification task, with control machines built before timing.
    let separate = sample(1, || {
        let mut total = 0;
        for (m, deferred) in &batch {
            for other in deferred {
                total += usize::from(finite::distinguish(m, other)?.is_none());
            }
        }
        Ok(total)
    })?;
    let shared = sample(1, || {
        let mut total = 0;
        for (m, _) in &batch {
            total += History::new(m)?.set_actions().len();
        }
        Ok(total)
    })?;
    Ok(json!({
        "machines_by_set_action_count": counts, "constant_output": constant,
        "hidden_systems":batch.len(), "closures_checked":batch.len()*words.len(),
        "false_absorptions_from_current_output":immediate_errors,
        "classification":{"separate_comparisons":separate,"shared_classes":shared}
    }))
}
