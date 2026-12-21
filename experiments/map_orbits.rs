//! A rotation system on fixed paired darts determines a map. Walk
//! from every possible dart to remove arbitrary input labels.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn cycles(p: &[usize]) -> usize {
    let mut left = (1usize << p.len()) - 1;
    let mut n = 0;
    while left != 0 {
        n += 1;
        let mut i = left.trailing_zeros() as usize;
        while left >> i & 1 != 0 {
            left ^= 1 << i;
            i = p[i];
        }
    }
    n
}
fn code(p: &[usize], root: usize) -> Option<Vec<[usize; 2]>> {
    let mut names = vec![None; p.len()];
    let mut todo = vec![root];
    names[root] = Some(0);
    let mut out = vec![];
    for i in 0..p.len() {
        let j = *todo.get(i)?;
        out.push([j ^ 1, p[j]].map(|x| {
            *names[x].get_or_insert_with(|| {
                todo.push(x);
                todo.len() - 1
            })
        }));
    }
    Some(out)
}
fn permutations(p: &mut [usize], i: usize, apply: &mut impl FnMut(&[usize])) {
    if i == p.len() {
        apply(p);
        return;
    }
    for j in i..p.len() {
        p.swap(i, j);
        permutations(p, i + 1, apply);
        p.swap(i, j);
    }
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 1..=4 {
        let mut distinct = vec![BTreeSet::new(); n / 2 + 1];
        permutations(&mut (0..2 * n).collect::<Vec<_>>(), 0, &mut |p| {
            if code(p, 0).is_none() {
                return;
            }
            let faces = (0..2 * n).map(|i| p[i ^ 1]).collect::<Vec<_>>();
            let g = (2 + n - cycles(p) - cycles(&faces)) / 2;
            if let Some(key) = (0..2 * n).filter_map(|i| code(p, i)).min() {
                distinct[g].insert(key);
            }
        });
        for (g, set) in distinct.into_iter().enumerate() {
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"cellular_maps":{"orientable":true,"edges":n,"genus":g}},
                "constraints":["connected"],"quotient":["orientation_preserving"]
            }}}))?;
            let budget = Resources::with_work(100_000);
            let reply = input.discover_with_resources(budget)?;
            let mut proof = reply.certificate().ok_or("map proof unavailable")?;
            if !matches!(&proof.proof.answer,Answer::Count{count} if count==&set.len().to_string())
                || !proof.verify_against(&input, Some(budget))?
            {
                return Err("disagreement with rotation systems".into());
            }
            cases.push(json!({"proof":proof,"direct":set.len(),"work":reply.result.work}));
            proof.proof.answer = Answer::Count {
                count: (set.len() + 1).to_string(),
            };
            if proof.verify_against(&input, Some(budget))? {
                return Err("altered class count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
