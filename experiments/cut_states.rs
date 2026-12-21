//! Check that changing both the edge order and the separator width
//! preserves an exact count. The control explicitly lists assignments.
use crate::{goal::Answer, manifest::Manifest, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for order in [[1, 2, 3, 4, 5, 6], [1, 6, 2, 5, 3, 4], [4, 2, 5, 1, 6, 3]] {
        let edges = [
            [0, 1],
            [1, 2],
            [0, 2],
            [2, 3],
            [3, 4],
            [4, 5],
            [5, 0],
            [1, 5],
        ]
        .map(|[a, b]| [order[b], order[a]]);
        for colors in 2u32..=4 {
            let count = (0..colors.pow(6))
                .filter(|&word| {
                    let color = |i: u32| word / colors.pow(i - 1) % colors;
                    edges.iter().all(|&[a, b]| color(a) != color(b))
                })
                .count();
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"colorings":{"graph":{"vertices":6,"edges":edges},"colors":colors}},
                "constraints":["proper"]
            }}}))?;
            let reply = input.discover(100_000)?;
            let mut proof = reply.certificate().ok_or("missing coloring proof")?;
            if !matches!(&proof.proof.answer,Answer::Count{count:n} if n==&count.to_string())
                || !proof.verify_against(&input, None)?
            {
                return Err("disagreement with explicit colorings".into());
            }
            cases.push(json!({"proof":proof,"direct":count,"work":reply.result.work}));
            proof.proof.answer = Answer::Count {
                count: (count + 1).to_string(),
            };
            if proof.verify_against(&input, None)? {
                return Err("altered coloring count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
