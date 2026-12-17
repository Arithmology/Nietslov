//! Learn predictive states and interaction effects from repeatable trials.
//! A trial records the last reading after a word of opaque attempts from
//! reset. A permission bit, if recorded, describes only the final attempt.
use crate::{finite::Machine, Result};
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;

#[derive(Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trial<T> {
    pub word: Vec<usize>,
    pub reading: T,
    pub permission: Option<bool>,
}

#[derive(serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Discovery<T> {
    /// No attempt token has been observed. Never manufacture one.
    NeedAttempt,
    /// Run this word from reset. If permission is true, the last
    /// attempt also needs an explicit permission observation.
    Ask { word: Vec<usize>, permission: bool },
    /// A smallest explanation of the trials, open to counterexamples.
    Hypothesis {
        machine: Machine<T>,
        /// Raw tokens grouped by identical columns.
        actions: Vec<Vec<usize>>,
        /// Per state and action class. None means unobserved.
        permissions: Vec<Vec<Option<bool>>>,
        /// Access words and distinguishing continuations in raw tokens.
        histories: Vec<Vec<usize>>,
        suffixes: Vec<Vec<usize>>,
        /// A shortest unobserved word over the observed vocabulary.
        challenge: Vec<usize>,
    },
}

type Observation<'a, T> = (&'a T, Option<bool>);

/// No state count, action vocabulary, update family or test suffixes
/// are supplied. Reinvoke with the accumulated trials after each answer.
pub fn discover<T: Eq + Hash + Clone>(trials: &[Trial<T>]) -> Result<Discovery<T>> {
    let mut samples = BTreeMap::new();
    let mut tokens = BTreeSet::new();
    let mut permissions = false;
    for trial in trials {
        if trial.word.is_empty() && trial.permission.is_some() {
            return Err("reset has no last attempt".into());
        }
        let entry = samples
            .entry(trial.word.as_slice())
            .or_insert((&trial.reading, trial.permission));
        if entry.0 != &trial.reading
            || matches!((entry.1,trial.permission),(Some(x),Some(y)) if x!=y)
        {
            return Err(format!("conflicting trials for {:?}", trial.word));
        }
        entry.1 = entry.1.or(trial.permission);
        permissions |= trial.permission.is_some();
        tokens.extend(trial.word.iter().copied());
    }
    let tokens: Vec<_> = tokens.into_iter().collect();
    if tokens.is_empty() {
        return Ok(Discovery::NeedAttempt);
    }
    let mut words: Vec<_> = samples.keys().copied().collect();
    words.sort_by_key(|w| w.len());
    let ask = |word: Vec<usize>| {
        Ok(Discovery::Ask {
            permission: permissions && !word.is_empty(),
            word,
        })
    };
    let mut suffixes = vec![vec![]];
    'refine: loop {
        // A state is a row of observed responses to common continuations.
        // Permission on arrival is an edge label, not a state attribute.
        let mut ids = HashMap::<Vec<Observation<T>>, usize>::new();
        let mut histories = Vec::new();
        let mut out = Vec::new();
        let mut next = Vec::new();
        let mut signals = Vec::new();
        let mut insert = |word: Vec<usize>| -> std::result::Result<_, Vec<usize>> {
            let mut signature = Vec::with_capacity(suffixes.len());
            for suffix in &suffixes {
                let mut probe = word.clone();
                probe.extend_from_slice(suffix);
                let Some(&(reading, signal)) = samples.get(probe.as_slice()) else {
                    return Err(probe);
                };
                if permissions && !probe.is_empty() && signal.is_none() {
                    return Err(probe);
                }
                signature.push((reading, if suffix.is_empty() { None } else { signal }));
            }
            let reading = signature[0].0;
            let id = ids.len();
            let state = *ids.entry(signature).or_insert(id);
            if state == id {
                out.push(reading.clone());
            }
            Ok((state, samples[word.as_slice()].1))
        };
        if let Err(missing) = insert(vec![]) {
            return ask(missing);
        }
        histories.push(vec![]);
        while next.len() < histories.len() {
            let i = next.len();
            let mut row = vec![];
            let mut flags = vec![];
            for &a in &tokens {
                let mut word = histories[i].clone();
                word.push(a);
                let (q, flag) = match insert(word.clone()) {
                    Ok(value) => value,
                    Err(missing) => return ask(missing),
                };
                if q == histories.len() {
                    histories.push(word);
                }
                row.push(q);
                flags.push(flag);
            }
            next.push(row);
            signals.push(flags);
        }

        // Test the candidate against *all* trials. On a mismatch replace
        // successive prefixes by their inferred representatives. The
        // first changed response witnesses a missing column of the table.
        for &word in &words {
            let actual = samples[word];
            let differs = |(reading, flag): Observation<T>| {
                reading != actual.0 || (actual.1.is_some() && flag != actual.1)
            };
            let mut state = 0;
            let mut flag = None;
            for a in word {
                let j = tokens.binary_search(a).unwrap();
                flag = signals[state][j];
                state = next[state][j];
            }
            if !differs((&out[state], flag)) {
                continue;
            }
            state = 0;
            for (i, a) in word.iter().enumerate().take(word.len() - 1) {
                state = next[state][tokens.binary_search(a).unwrap()];
                let tail = &word[i + 1..];
                let mut probe = histories[state].clone();
                probe.extend_from_slice(tail);
                let Some(&answer) = samples.get(probe.as_slice()) else {
                    return ask(probe);
                };
                if actual.1.is_some() && answer.1.is_none() {
                    return ask(probe);
                }
                if differs(answer) {
                    suffixes.push(tail.to_vec());
                    continue 'refine;
                }
            }
            return Err("could not separate a conflicting observation".into());
        }

        // Different columns have an observed context separating the
        // permissions or the successor states. Equal columns can share
        // one interaction in this hypothesis.
        let mut groups = IndexMap::<Vec<_>, Vec<_>>::new();
        for (j, &token) in tokens.iter().enumerate() {
            let column = (0..next.len())
                .map(|i| (next[i][j], signals[i][j]))
                .collect();
            groups.entry(column).or_default().push(token);
        }
        for i in 0..next.len() {
            next[i] = groups.keys().map(|col| col[i].0).collect();
            signals[i] = groups.keys().map(|col| col[i].1).collect();
        }
        for &prefix in &words {
            for &a in &tokens {
                let mut challenge = prefix.to_vec();
                challenge.push(a);
                if !samples.contains_key(challenge.as_slice()) {
                    return Ok(Discovery::Hypothesis {
                        machine: Machine {
                            start: 0,
                            next,
                            out,
                        },
                        actions: groups.into_values().collect(),
                        permissions: signals,
                        histories,
                        suffixes,
                        challenge,
                    });
                }
            }
        }
        unreachable!("a finite nonempty record always has an unobserved extension")
    }
}
