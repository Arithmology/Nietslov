//! An independent integer grid grades a different polynomial image over Q.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Rational, Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in -3..=3 {
        for op in [">", "<="] {
            let m = Manifest::from_value(&json!({
                "version":1,"unknowns":{"t":"rational"},
                "constraints":["t*(t^2-1)*(t^2-4)=0",format!("(2*t-1)*(t-({k})){op}0")],
                "goal":{"image":"t^2/3"}
            }))?;
            let d = m.discover(DEFAULT_BUDGET)?;
            let cert = d.certificate().ok_or("missing guarded image")?;
            let Answer::Image { values, .. } = &cert.proof.answer else {
                return Err("expected finite image".into());
            };
            // The product is positive outside the two endpoints 1/2 and k.
            let expected = (-2..=2)
                .filter(|&t| ((t < 1 && t < k) || (t >= 1 && t > k)) == (op == ">"))
                .map(|t| Rational::new((t * t).into(), 3.into()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|q| q.to_string())
                .collect::<Vec<_>>();
            if values != &expected
                || !cert.verify_against(&m, None)?
                || m.discover(0)?.certificate().is_some()
            {
                return Err("range or binding mismatch".into());
            }
            cases.push(json!({"independent":expected,"certificate":cert,"work":d.result.work}));
        }
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
