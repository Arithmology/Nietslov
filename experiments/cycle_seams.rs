//! Compare gluing across a cut with direct walks starting at one
//! vertex. Every unoriented circuit occurs in both directions.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn walk(adj: &[u32], at: usize, free: u32) -> usize {
    if free == 0 {
        return (adj[at] & 1) as usize;
    }
    let mut total = 0;
    let mut next = adj[at] & free;
    while next != 0 {
        let i = next.trailing_zeros() as usize;
        next &= next - 1;
        total += walk(adj, i, free ^ (1 << i));
    }
    total
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for h in 13..=15 {
        let n = 2 * h;
        for chord in [2, 3] {
            let mut adj = vec![0u32; n];
            for i in 0..h {
                for j in [1, chord] {
                    if j == chord && i >= h - 11 {
                        continue;
                    }
                    let v = (i + j) % h;
                    adj[i] |= 1 << v;
                    adj[n - 1 - i] |= 1 << (n - 1 - v);
                }
                if i >= h - 11 {
                    adj[i] |= 1 << (i + 11);
                }
            }
            for r in 0..4 {
                for i in [h - 11 + r, h - 2 - r] {
                    adj[i] |= 1 << (i + 12);
                }
            }
            for i in 0..n {
                for j in 0..n {
                    if adj[i] >> j & 1 != 0 {
                        adj[j] |= 1 << i;
                    }
                }
            }
            let edges = (0..n)
                .flat_map(|i| (0..i).map(move |j| [i + 1, j + 1]))
                .filter(|&[i, j]| adj[i - 1] >> (j - 1) & 1 != 0)
                .collect::<Vec<_>>();
            let count = walk(&adj, 0, (1 << n) - 2) / 2;
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"edge_sets":{"vertices":n,"edges":edges}},"constraints":["connected",{"degree":2}]
            }}}))?;
            let limits = Resources::with_work(20_000_000);
            let r = input.discover_with_resources(limits)?;
            let mut proof = r.certificate().ok_or("missing closed chain count")?;
            if !matches!(&proof.proof.answer,Answer::Count{count:v} if v==&count.to_string())
                || !proof.verify_against(&input, Some(limits))?
            {
                return Err("disagreement with exhaustive walks".into());
            }
            cases.push(json!({"direct":count,"proof":proof,"work":r.result.work}));
            proof.proof.answer = Answer::Count {
                count: (count + 1).to_string(),
            };
            if proof.verify_against(&input, Some(limits))? {
                return Err("altered circuit count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
