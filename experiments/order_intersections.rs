//! Two overlapping inequalities on ordered triples. Enumerate the
//! original permutations independently, without using the prefix graph.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn direct(p: &mut [i32], i: usize) -> usize {
    if i < p.len() {
        let mut v = 0;
        for j in i..p.len() {
            p.swap(i, j);
            v += direct(p, i + 1);
            p.swap(i, j);
        }
        return v;
    }
    for a in 0..p.len() {
        for b in a + 1..p.len() {
            for c in b + 1..p.len() {
                if p[a] + p[b] == p[c] + 1 || p[b] - p[c] == 2 {
                    return 0;
                }
            }
        }
    }
    1
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 2..=8 {
        let v = direct(&mut (1..=n).collect::<Vec<_>>(), 0);
        let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
            "domain":{"permutations":n},
            "constraints":[{"forall":"a<b<c","require":"p(a)+p(b)!=p(c)+1"},
                           {"forall":"i<j<k","require":"p(j)-p(k)!=2"}]
        }}}))?;
        let limits = Resources::with_work(1_000_000);
        let r = input.discover_with_resources(limits)?;
        let mut proof = r.certificate().ok_or("no order proof")?;
        if !matches!(&proof.proof.answer,Answer::Count{count} if count==&v.to_string())
            || !proof.verify_against(&input, Some(limits))?
        {
            return Err("order count disagreement".into());
        }
        cases.push(json!({"direct":v,"proof":proof,"work":r.result.work}));
        proof.proof.answer = Answer::Count {
            count: (v + 1).to_string(),
        };
        if proof.verify_against(&input, Some(limits))? {
            return Err("changed count accepted".into());
        }
    }
    Ok(json!({"cases":cases}))
}
