//! Only the anonymous transition table crosses into discovery. The
//! arithmetic, scrambling and independent evaluation belong to the control.
use super::{questions::ITEMS, sample};
use crate::{
    transfer::{
        necessity,
        spectrum::{discover, Spectrum, DEFAULT_BUDGET},
        System,
    },
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

// Reorder both buttons and states before exposing the table.
fn field(
    modulus: usize,
    points: &[usize],
    additive: bool,
) -> (System, Vec<usize>, Vec<Vec<usize>>) {
    let n = modulus.pow(points.len() as u32);
    let hide = |i: usize| (1093 * i + 751) % n;
    let columns: Vec<_> = (0..ITEMS.len())
        .map(|i| (3 * i + 2) % ITEMS.len())
        .collect();
    let weights: Vec<Vec<_>> = points
        .iter()
        .map(|&x| {
            columns
                .iter()
                .map(|&i| {
                    ITEMS[i]
                        .1
                        .iter()
                        .rev()
                        .fold(0, |v, c| (v * x as i32 + c).rem_euclid(modulus as i32))
                        as usize
                })
                .collect()
        })
        .collect();
    let mut table = vec![vec![0; ITEMS.len()]; n];
    for state in 0..n {
        for (j, out) in table[hide(state)].iter_mut().enumerate() {
            let mut s = state;
            let mut place = 1;
            let mut total = 0;
            for row in &weights {
                let digit = s % modulus;
                let image = if additive {
                    digit + row[j]
                } else {
                    digit * row[j]
                };
                total += (image % modulus) * place;
                place *= modulus;
                s /= modulus;
            }
            *out = hide(total);
        }
    }
    (
        table,
        columns.iter().map(|&j| ITEMS[j].0).collect(),
        weights,
    )
}

fn search(t: &System) -> Result<Spectrum> {
    discover(t, DEFAULT_BUDGET)?.ok_or("unfinished spectrum".into())
}

// Check every four-element subset. The control compares two possible
// interpretations of disappearance against exact field evaluation.
fn sweep() -> Result<Vec<Value>> {
    let mut cases = vec![];
    for mask in (0u32..128).filter(|m| m.count_ones() == 4) {
        let points: Vec<_> = (0..7).filter(|i| mask & (1 << i) != 0).collect();
        let (table, _, weights) = field(7, &points, false);
        let d = discover(&table, 150_000_000)?.ok_or("unfinished subset control")?;
        let mut expected: Vec<Vec<_>> = weights
            .iter()
            .map(|r| r.iter().map(|&x| x == 0).collect())
            .collect();
        expected.sort();
        let matched = if let Some(q) = &d.questions {
            let mut rows = q.profiles.clone();
            rows.sort();
            if rows != expected {
                return Err("unexpected inferred domain".into());
            }
            let mut erased: Vec<Vec<_>> = d
                .points
                .iter()
                .map(|p| {
                    d.next[0]
                        .iter()
                        .map(|&a| Some(p.values[a]) == p.absorber)
                        .collect()
                })
                .collect();
            erased.sort();
            Some(erased == expected)
        } else {
            None
        };
        cases.push(json!({"points":points,"effects":d.words.len(),"recovered":d.questions.is_some(),"whole_absorber_matches":matched}));
    }
    Ok(cases)
}

pub fn study() -> Result<Value> {
    let (table, numbers, control) = field(7, &[1, 3, 5, 6], false);
    let found = search(&table)?;
    let q = found.questions.as_ref().ok_or("no common question")?;
    let expected: Vec<Vec<_>> = control
        .iter()
        .map(|row| row.iter().map(|&v| v == 0).collect())
        .collect();
    if q.profiles.len() != expected.len()
        || q.profiles.iter().collect::<BTreeSet<_>>() != expected.iter().collect()
    {
        return Err("discovered profiles differ from direct evaluation".into());
    }
    // Every local class for EVERY word must match the corresponding
    // scalar multiplier, up to a renaming. Test the representation before
    // projecting it to the Boolean answers.
    for (k, row) in expected.iter().enumerate() {
        let i = q
            .profiles
            .iter()
            .position(|v| v == row)
            .ok_or("missing profile")?;
        let mut first = [None; 7];
        for (j, w) in found.words.iter().enumerate() {
            let scale = w.iter().fold(1, |v, &a| v * control[k][a] % 7);
            if found.points[i].values[j] != *first[scale].get_or_insert(j) {
                return Err("local representation changed".into());
            }
        }
        let zero = first[0].ok_or("missing zero multiplier")?;
        if found.points[i].absorber != Some(zero) || found.points[i].vanishing != [zero] {
            return Err("local zero changed".into());
        }
    }
    let mut basis: Vec<_> = q.basis.iter().map(|&i| numbers[i]).collect();
    basis.sort_unstable();
    let masked: Vec<_> = expected
        .iter()
        .map(|r| {
            r.iter()
                .enumerate()
                .map(|(i, &b)| q.basis.contains(&i).then_some(b))
                .collect()
        })
        .collect();
    let answers = found.apply(&masked)?;
    if basis != [103, 272]
        || answers.iter().zip(&expected).any(|(a, r)| {
            a.as_ref()
                .is_none_or(|v| v.iter().copied().ne(r.iter().copied().map(Some)))
        })
    {
        return Err("unexpected joint recovery".into());
    }
    // Same 14 polynomials at every residue modulo three. Change only how
    // the same readings act. A translation is reversible even at zero.
    let (small, _, _) = field(3, &[0, 1, 2], false);
    let (add, _, _) = field(3, &[0, 1, 2], true);
    let triple = search(&small)?;
    let reversible = search(&add)?;
    let old = || necessity(&small, DEFAULT_BUDGET);
    let earlier = old()?.ok_or("unfinished baseline")?;
    if earlier.words != triple.words
        || earlier.next != triple.next
        || triple.questions.is_none()
        || reversible.questions.is_some()
    {
        return Err("unexpected baseline or reversible control".into());
    }
    let timing = json!({
        "necessity_small":sample(10,old)?,
        "spectrum_small":sample(10,||search(&small))?,
        "spectrum":sample(1,||search(&table))?,
        "apply":sample(100,||found.apply(&masked))?,
    });
    Ok(
        json!({"states":table.len(),"numbers":numbers,"basis":basis,"found":found,
        "answers":answers,"small":triple,"additive":reversible,"subsets":sweep()?,"timing":timing}),
    )
}
