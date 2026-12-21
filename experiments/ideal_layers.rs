//! Grow downsets one point at a time without slicing, then compare
//! every size in four dimensions against the public count and replay.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

type Site = [u8; 4];
type Family = BTreeSet<BTreeSet<Site>>;
fn grow(d: usize, old: Family) -> Family {
    let mut next = Family::new();
    for a in old {
        for &u in a.iter().chain(std::iter::once(&[0; 4])) {
            for j in 0..d {
                let mut v = u;
                if !a.is_empty() {
                    v[j] += 1;
                }
                if !a.contains(&v)
                    && (0..d).all(|i| {
                        let mut w = v;
                        if w[i] == 0 {
                            return true;
                        }
                        w[i] -= 1;
                        a.contains(&w)
                    })
                {
                    let mut b = a.clone();
                    b.insert(v);
                    next.insert(b);
                }
            }
        }
    }
    next
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for d in 1..=4 {
        let mut sets = Family::from([BTreeSet::new()]);
        for size in 0..=7 {
            if size > 0 {
                sets = grow(d, sets);
            }
            let count = sets.len();
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"ideals":{"product":vec!["natural";d]}},"constraints":[{"size":size}]
            }}}))?;
            let limits = Resources::with_work(1_000_000);
            let r = input.discover_with_resources(limits)?;
            let mut proof = r.certificate().ok_or("missing ideal count")?;
            if !matches!(&proof.proof.answer,Answer::Count{count:v} if v==&count.to_string())
                || !proof.verify_against(&input, Some(limits))?
            {
                return Err("growth and slices disagree".into());
            }
            cases.push(json!({"direct":count,"proof":proof,"work":r.result.work}));
            proof.proof.answer = Answer::Count {
                count: (count + 1).to_string(),
            };
            if proof.verify_against(&input, Some(limits))? {
                return Err("altered count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
