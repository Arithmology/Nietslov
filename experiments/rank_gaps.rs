//! Generate all permutations, then compare the rank of each entry
//! in each extracted subsequence with the declared ordering.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};
fn direct(a: &mut [i32], i: usize, p: &[i32]) -> usize {
    if i < a.len() {
        let mut total = 0;
        for j in i..a.len() {
            a.swap(i, j);
            total += direct(a, i + 1, p);
            a.swap(i, j);
        }
        return total;
    }
    for mask in 1usize..1 << a.len() {
        if mask.count_ones() as usize != p.len() {
            continue;
        }
        let word = a
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (mask & (1 << i) != 0).then_some(x))
            .collect::<Vec<_>>();
        let rank = |v: &[i32], x: i32| v.iter().filter(|&&y| y < x).count();
        if word
            .iter()
            .zip(p)
            .all(|(&x, &y)| rank(&word, x) == rank(p, y))
        {
            return 0;
        }
    }
    1
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for p in [
        &[3, 2, 1][..],
        &[0, 1, 4, 3, 7],
        &[10, 7, 2, 6, -3, -5],
        &[1, 3, 0, 2],
    ] {
        for n in 5..=7 {
            let count = direct(&mut (0..n).collect::<Vec<_>>(), 0, p);
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"permutations":n},"constraints":[{"avoids":p}]
            }}}))?;
            let limits = Resources::with_work(10_000_000);
            let r = input.discover_with_resources(limits)?;
            let mut proof = r.certificate().ok_or("missing order count")?;
            if !matches!(&proof.proof.answer,Answer::Count{count:v} if v==&count.to_string())
                || !proof.verify_against(&input, Some(limits))?
            {
                return Err("disagreement with exhaustive order count".into());
            }
            cases.push(json!({"direct":count,"proof":proof,"work":r.result.work}));
            proof.proof.answer = Answer::Count {
                count: (count + 1).to_string(),
            };
            if proof.verify_against(&input, Some(limits))? {
                return Err("altered order count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
