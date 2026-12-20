//! Do adjacent fractions certify the first admissible integer point?
use crate::{
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 3i64..=18 {
        let d = k * k - 1;
        // These families have small independent controls. In particular
        // y=2k attains the second positive solution. Check every smaller
        // permitted y by squaring its integer square root.
        for (problem, expected) in [
            (
                format!("Model natural x,y; y>0; x^2-{d}*y^2=1; minimum x+y"),
                k + 1,
            ),
            (
                format!("Model natural u,v; v>1; u^2=1+{d}*v^2; maximum 5-2*v"),
                5 - 4 * k,
            ),
            (
                format!(
                    "Model natural b,a; b>0; {}*a^2-{k}*b^2=1; minimum a*b",
                    k + 1
                ),
                1,
            ),
            (
                format!("Model natural r,s; r>0; r^2+1={}*s^2; minimum s", d + 2),
                1,
            ),
        ] {
            let r = discover(&problem, DEFAULT_BUDGET);
            let c = r.certificate.as_ref().ok_or("integer optimum missing")?;
            if !matches!(&c.answer,Answer::Extremum{identity:Some(BoundIdentity::Mediants),value,..} if value==&expected.to_string())
                || c.problem != problem
                || !c.verify()
                || c.verify_with_resources(Resources::with_work(0))
                    .unwrap_or(false)
                || discover(&problem, r.work - 1).certificate.is_some()
            {
                return Err("integer optimum failed verification".into());
            }
            cases
                .push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work}));
        }
        let first = (2..=2 * k).find(|y| {
            let v = 1 + d * y * y;
            v.isqrt().pow(2) == v
        });
        if first != Some(2 * k) {
            return Err("independent control failed".into());
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
