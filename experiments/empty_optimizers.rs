//! Compare complete finite searches with an independent loop over small grids.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (op, rhs) in [
        ("minimizer", 9),
        ("maximizer", 9),
        ("minimizer", 10),
        ("maximizer", 10),
    ] {
        let m = Manifest::from_value(&json!({
            "version":1,"unknowns":{"u":"0..4","v":"0..4"},
            "constraints":[format!("2*u+2*v={rhs}")],"goal":{(op):"u-v"}
        }))?;
        let d = m.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().ok_or("missing optimizer result")?;
        let feasible = (0..=4)
            .flat_map(|u| (0..=4).map(move |v| (u, v)))
            .filter(|&(u, v)| 2 * u + 2 * v == rhs)
            .map(|(u, v)| u - v);
        let expected = if op == "minimizer" {
            feasible.min()
        } else {
            feasible.max()
        };
        let correct = match (&c.proof.answer, expected) {
            (Answer::Empty, None) => true,
            (Answer::Extremum { value, .. }, Some(v)) => *value == v.to_string(),
            _ => false,
        };
        if !correct || !c.verify_against(&m, None)? || m.discover(0)?.certificate().is_some() {
            return Err("optimizer or replay mismatch".into());
        }
        cases.push(json!({"independent":expected,"certificate":c,"work":d.result.work}));
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
