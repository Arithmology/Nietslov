//! Compare gluing across a cut with direct walks starting at one
//! vertex. Every unoriented circuit occurs in both directions.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn walk(adj: &[u64], at: usize, free: u64) -> usize {
    if free == 0 {
        return (adj[at] & 1) as usize;
    }
    let mut total = 0;
    let mut next = adj[at] & free;
    // If a free neighbor has only one other possible edge left,
    // a completion must leave the current end along that neighbor.
    let mut scan = next;
    while scan != 0 {
        let v = scan.trailing_zeros() as usize;
        scan &= scan - 1;
        if (adj[v] & (free | 1)).count_ones() <= 1 {
            next = 1 << v;
            break;
        }
    }
    while next != 0 {
        let i = next.trailing_zeros() as usize;
        next &= next - 1;
        total += walk(adj, i, free ^ (1 << i));
    }
    total
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let k = 6;
    let n = 6 * k;
    for offset in 0..=k / 2 {
        let mut adj = vec![0u64; n];
        let mut add = |u: usize, v: usize| {
            for (a, b) in [(u, v), (n - 1 - u, n - 1 - v)] {
                adj[a] |= 1 << b;
                adj[b] |= 1 << a;
            }
        };
        for i in 0..k {
            add(i, (i + 1) % k);
            for t in 0..2 {
                let v = k + i + t * k;
                add((i + t * offset) % k, v);
                add(v, v + 2 * k);
                if i + 2 < k {
                    add(v, v + 2 * k + 1);
                    add(v + 1, v + 2 * k);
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
    Ok(json!({"cases":cases}))
}
