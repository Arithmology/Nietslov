//! Give the learner only requested trial responses. Keep generator
//! parameters outside the engine and test all continuations afterwards.
use super::sample;
use crate::{
    finite::{distinguish, Machine},
    history::History,
    interactions::{discover, Discovery, Trial},
    Result,
};
use serde_json::{json, Value};

fn learn(a: usize, m: usize) -> Result<(Value, Vec<bool>)> {
    let state = |w: &[usize]| w.iter().fold(0, |x, &u| (a * x + u) % m);
    // One trace exposes four opaque attempt IDs. No separate alphabet,
    // access histories, tests or state limit are given to the learner.
    let mut word = vec![0, 1, 2, 3];
    let mut trials = Vec::new();
    let mut refinements = 0;
    let mut provisional = vec![];
    let (machine, actions, histories, suffixes) = loop {
        if trials.len() >= 256 || trials.iter().any(|t: &Trial<bool>| t.word == word) {
            return Err("unresolved or repeated request".into());
        }
        let reading = state(&word) == 0;
        trials.push(Trial {
            word,
            reading,
            permission: None,
        });
        match discover(&trials)? {
            Discovery::Ask { word: w, .. } => {
                word = w;
                refinements += 1;
            }
            Discovery::Hypothesis {
                machine,
                actions,
                histories,
                suffixes,
                challenge,
                permissions,
            } => {
                if permissions.iter().flatten().any(Option::is_some) {
                    return Err("permission invented from readings".into());
                }
                if provisional.last() != Some(&machine.out.len()) {
                    provisional.push(machine.out.len());
                }
                if challenge.len() > 3 {
                    break (machine, actions, histories, suffixes);
                }
                word = challenge;
            }
            Discovery::NeedAttempt => return Err("lost vocabulary".into()),
        }
    };
    let mut columns = [usize::MAX; 4];
    for (j, group) in actions.iter().enumerate() {
        for &u in group {
            columns[u] = j;
        }
    }
    if columns.contains(&usize::MAX) {
        return Err("incomplete action classes".into());
    }
    let expanded = Machine {
        start: machine.start,
        out: machine.out.clone(),
        next: machine
            .next
            .iter()
            .map(|row| columns.iter().map(|&j| row[j]).collect())
            .collect(),
    };
    let control = Machine {
        start: 0,
        out: (0..m).map(|x| x == 0).collect(),
        next: (0..m)
            .map(|x| (0..4).map(|u| (a * x + u) % m).collect())
            .collect(),
    };
    if distinguish(&control, &expanded)?.is_some() || actions.len() != m || machine.out.len() != m {
        return Err("an unseen continuation separates the machines".into());
    }
    // A separating continuation must exist for every pair of access words.
    for (i, p) in histories.iter().enumerate() {
        for q in &histories[..i] {
            let separates = |s: &Vec<usize>| {
                let read = |h: &Vec<usize>| state(&[h.as_slice(), s].concat()) == 0;
                read(p) != read(q)
            };
            if !suffixes.iter().any(separates) {
                return Err("missing distinguishing trial".into());
            }
        }
    }
    let mut responses = Vec::new();
    for code in 0..4096usize {
        let w: Vec<_> = (0..6).map(|i| (code >> (2 * i)) & 3).collect();
        let q = w.iter().fold(expanded.start, |x, &u| expanded.next[x][u]);
        if expanded.out[q] != (state(&w) == 0) {
            return Err("held-out response mismatch".into());
        }
        responses.push(expanded.out[q]);
    }
    // The existing history path receives the entire machine up front.
    // Time only the final fit on fixed inputs, excluding trial collection.
    let prepared = || History::new(&control);
    if prepared()?.classes().iter().flatten().max().map(|i| i + 1) != Some(machine.out.len()) {
        return Err("different predictive class counts".into());
    }
    Ok((
        json!({
            "multiplier":a,"modulus":m,"trials":trials.len(),"requests":refinements,
            "successive_sizes":provisional,"histories":histories,"suffixes":suffixes,
            "machine":machine,"actions":actions,
            "positives":responses.iter().filter(|&&b|b).count(),
            "given_machine":sample(50,prepared)?,"from_trials":sample(50,||discover(&trials))?
        }),
        responses,
    ))
}

pub fn interactions() -> Result<Value> {
    let (a, _) = learn(1, 2)?;
    let (b, bits) = learn(2, 3)?;
    let (c, other) = learn(3, 4)?;
    let (d, alias) = learn(5, 3)?;
    if bits != alias || b["actions"] != d["actions"] || b["machine"] != d["machine"] {
        return Err("distinguished identical effects".into());
    }
    let both = bits.iter().zip(&other).filter(|(x, y)| **x && **y).count();
    Ok(json!({"cases":[a,b,c,d],"six_step_words":bits.len(),"shared_positives":both}))
}
