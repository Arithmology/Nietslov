//! Which parts of a history can be retained as a set? The only input is
//! a finite machine. Two states count as equal when no continuation can
//! distinguish their outputs, including the empty continuation.
use crate::{
    finite::{separate, Machine},
    Result,
};
use serde::Serialize;
use std::{collections::HashMap, hash::Hash};

/// Removing every occurrence of `action` leaves identical words, and both
/// contained it. Yet replaying these histories gives different outputs.
#[derive(Debug, Serialize)]
pub struct Witness {
    pub action: usize,
    pub left: Vec<usize>,
    pub right: Vec<usize>,
}

/// Replaying ordered followed by closed preserves every future output.
#[derive(Debug, Serialize)]
pub struct Record<'a, T> {
    pub ordered: Vec<usize>,
    pub closed: &'a [usize],
    pub output: &'a T,
}

/// Prepared representation of every history from the supplied start state.
pub struct History<'a, T> {
    machine: &'a Machine<T>,
    classes: Vec<usize>,
    sets: Vec<Vec<usize>>,
    ordered: Vec<bool>,
    actions: Vec<usize>,
    witnesses: Vec<Witness>,
}

// Refine by one more future action until no output class splits.
fn refine<T: Eq + Hash>(m: &Machine<T>, reachable: &[usize]) -> (Vec<usize>, usize) {
    let mut groups = HashMap::new();
    let mut classes = vec![usize::MAX; m.next.len()];
    for &q in reachable {
        let id = groups.len();
        classes[q] = *groups.entry(&m.out[q]).or_insert(id);
    }
    let mut count = groups.len();
    while count < reachable.len() {
        let mut refined = HashMap::new();
        let mut next = classes.clone();
        for &q in reachable {
            let row: Vec<_> = m.next[q].iter().map(|&r| classes[r]).collect();
            let id = refined.len();
            next[q] = *refined.entry((classes[q], row)).or_insert(id);
        }
        if refined.len() == count {
            break;
        }
        classes = next;
        count = refined.len();
    }
    (classes, count)
}

impl<'a, T: Eq + Hash> History<'a, T> {
    /// An action can be moved to the end and recorded once exactly when
    /// adjacent swaps and duplication preserve all future outputs everywhere
    /// reachable. A single failed rewrite gives a replayable obstruction.
    pub fn new(machine: &'a Machine<T>) -> Result<Self> {
        let width = machine.alphabet()?;
        let mut parent = vec![None; machine.next.len()];
        let mut reachable = vec![machine.start];
        let mut i = 0;
        while i < reachable.len() {
            let q = reachable[i];
            i += 1;
            for (a, &r) in machine.next[q].iter().enumerate() {
                if r != machine.start && parent[r].is_none() {
                    parent[r] = Some((q, a));
                    reachable.push(r);
                }
            }
        }
        let (classes, count) = refine(machine, &reachable);
        // Only one representative per behavioral class needs checking.
        let mut reps = vec![usize::MAX; count];
        for &q in &reachable {
            let slot = &mut reps[classes[q]];
            if *slot == usize::MAX {
                *slot = q;
            }
        }
        let mut witnesses = vec![];
        let mut actions = vec![];
        let mut ordered = vec![false; width];
        let step = |q: usize, a: usize| machine.next[q][a];
        'action: for (a, keep) in ordered.iter_mut().enumerate() {
            for &q in &reps {
                let qa = step(q, a);
                for b in 0..width {
                    let x = step(qa, b);
                    let y = if a == b { qa } else { step(step(q, b), a) };
                    if classes[x] == classes[y] {
                        continue;
                    }
                    let mut prefix = vec![];
                    let mut at = q;
                    while let Some((prev, letter)) = parent[at] {
                        prefix.push(letter);
                        at = prev;
                    }
                    prefix.reverse();
                    let suffix = separate(machine, machine, (x, y))
                        .expect("different classes have a separating continuation");
                    let mut left = prefix.clone();
                    let mut right = prefix;
                    left.extend([a, b]);
                    if a != b {
                        right.push(b);
                    }
                    right.push(a);
                    left.extend(&suffix);
                    right.extend(suffix);
                    witnesses.push(Witness {
                        action: a,
                        left,
                        right,
                    });
                    *keep = true;
                    continue 'action;
                }
            }
            actions.push(a);
        }
        let sets = reps
            .iter()
            .map(|&q| {
                actions
                    .iter()
                    .copied()
                    .filter(|&a| classes[step(q, a)] == classes[q])
                    .collect()
            })
            .collect();
        Ok(Self {
            machine,
            classes,
            sets,
            ordered,
            actions,
            witnesses,
        })
    }
}

impl<T> History<'_, T> {
    /// Largest set of actions whose positions and multiplicities can be discarded.
    pub fn set_actions(&self) -> &[usize] {
        &self.actions
    }

    /// Equal classes certify the same output and successor classes.
    /// Unreachable states have no class.
    pub fn classes(&self) -> Vec<Option<usize>> {
        self.classes
            .iter()
            .map(|&q| (q != usize::MAX).then_some(q))
            .collect()
    }

    pub fn witnesses(&self) -> &[Witness] {
        &self.witnesses
    }

    /// The closed part contains exactly the set actions with no further
    /// observable effect. It can grow even when an ordered action occurs.
    pub fn record(&self, word: &[usize]) -> Result<Record<'_, T>> {
        let mut q = self.machine.start;
        let mut ordered = Vec::new();
        for &a in word {
            q = *self.machine.next[q].get(a).ok_or("unknown action")?;
            if self.ordered[a] {
                ordered.push(a);
            }
        }
        Ok(Record {
            ordered,
            closed: &self.sets[self.classes[q]],
            output: &self.machine.out[q],
        })
    }
}
