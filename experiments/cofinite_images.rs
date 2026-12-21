//! Two independent denominators. A zero of the first may also kill its residual.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for b in [0, 1] {
        for c in [2, 3, 7] {
            let m = Manifest::from_value(&json!({
                "version":1,"unknowns":{"t":"rational","u":"rational","v":"rational"},
                "constraints":[format!("(t+2)^2*u={b}"),format!("(t+{c})*v=1")],
                "goal":{"image":"t"}
            }))?;
            let d = m.discover(DEFAULT_BUDGET)?;
            let cert = d.certificate().ok_or("missing cofinite image")?;
            let mut excluded = vec![(-c).to_string()];
            if b != 0 && c != 2 {
                excluded.push("-2".into());
            }
            let expected = Answer::Cofinite { excluded };
            if cert.proof.answer != expected
                || !cert.verify_against(&m, None)?
                || m.discover(0)?.certificate().is_some()
            {
                return Err("exception or binding mismatch".into());
            }
            cases.push(json!({"independent":expected,"certificate":cert,"work":d.result.work}));
        }
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
