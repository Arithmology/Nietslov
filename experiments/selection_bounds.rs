//! Two independent systems on the same labels. Compare complete
//! enumeration against interval induction and a cyclic group action.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 15usize..=18 {
        let edges = (0..n - 3)
            .flat_map(|i| [1, 2].map(move |k| (i, i + k, i + 3)))
            .collect::<Vec<_>>();
        let triples = edges
            .iter()
            .map(|(i, j, k)| format!("a({})+a({})+a({})<3", i + 1, j + 1, k + 1))
            .collect::<Vec<_>>();
        let linear = json!({"version":1,"given":{"J":format!("1..{n}")},
            "unknowns":{"a":{"type":"function","from":"J","to":"0..1"}},
            "constraints":triples, "goal":{"maximum":"sum(j in J: a(j))"}});
        let cycle = json!({"version":1,"goal":{"measure":{
            "domain":{"vertex_sets":{"cayley":{"cyclic":n,"differences":[-3,-1,1,3]}}},
            "constraints":["independent"],"maximum":"size"}}});
        let mut line = 0;
        let mut ring = 0;
        for mask in 0..1u32 << n {
            let has = |i: usize| mask & (1 << i) != 0;
            if edges.iter().all(|&(i, j, k)| !(has(i) && has(j) && has(k))) {
                line = line.max(mask.count_ones())
            }
            if (0..n).all(|i| !has(i) || (!has((i + 1) % n) && !has((i + 3) % n))) {
                ring = ring.max(mask.count_ones())
            }
        }
        for (decl, v) in [(linear, line), (cycle, ring)] {
            let input = Manifest::from_value(&decl)?;
            let limits = Resources::with_work(1_000_000);
            let r = input.discover_with_resources(limits)?;
            let mut proof = r.certificate().ok_or("selection proof missing")?;
            if !matches!(&proof.proof.answer,Answer::Value{value} if value==&v.to_string())
                || !proof.verify_against(&input, Some(limits))?
            {
                return Err("selection bound disagreement".into());
            }
            cases.push(json!({"direct":v,"proof":proof,"work":r.result.work}));
            proof.proof.answer = Answer::Value {
                value: (v + 1).to_string(),
            };
            if proof.verify_against(&input, Some(limits))? {
                return Err("altered bound accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
