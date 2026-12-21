//! Two-column transportation sections are capped simplices. Compare
//! their lattice volumes with inclusion-exclusion in the first column.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3usize..=9 {
        let mut v = 0i64;
        for mask in 0..1u32 << n {
            let j = mask.count_ones() as i64;
            v += (-1i64).pow(j as u32) * (n as i64 - 2 * j).max(0).pow(n as u32 - 1);
        }
        let input = Manifest::from_value(&json!({"version":1,"given":{"I":format!("1..{n}")},
            "unknowns":{"b":{"type":"matrix","rows":n,"columns":2,"domain":"nonnegative"}},
            "constraints":[{"forall":{"i":"I"},"require":"b(i,1)+b(i,2)=2"},
            {"forall":{"j":"1..2"},"require":format!("sum(i in I: b(i,j))={n}")}],
            "goal":{"volume":"normalized_lattice"}}))?;
        let limits = Resources::with_work(20_000_000);
        let r = input.discover_with_resources(limits)?;
        let mut proof = r.certificate().ok_or("volume proof missing")?;
        if !matches!(&proof.proof.answer,Answer::Value{value} if value==&v.to_string())
            || !proof.verify_against(&input, Some(limits))?
        {
            return Err("slice volume disagreement".into());
        }
        cases.push(json!({"direct":v,"proof":proof,"work":r.result.work}));
        proof.proof.answer = Answer::Value {
            value: (v + 1).to_string(),
        };
        if proof.verify_against(&input, Some(limits))? {
            return Err("changed volume accepted".into());
        }
    }
    Ok(json!({"cases":cases}))
}
