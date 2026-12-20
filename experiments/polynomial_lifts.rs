//! Two candidate roots and an independent evaluation at each one.
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 2i64..=17 {
        let d = k + 1;
        for (problem, expected, boundary) in [
            (
                format!("Model natural x,y; x*(x-{k})=0; y=x^2+x; maximum y"),
                k * k + k,
                Some(0),
            ),
            (
                format!("Model natural y,x; (x-{k})*(x-{d})=0; y=x^3+{k}*x^2+2*x+3; maximum y-x"),
                d.pow(3) + k * d * d + d + 3,
                None,
            ),
            (
                format!("Model natural u,v; u^2=v^4+2*v^3+v^2; (v-{k})*(v-{d})=0; minimum u+2*v"),
                k * (k + 3),
                None,
            ),
            (
                format!("Model natural x,y; x*(x-{k})=0; y=x^3+{d}*x; minimum 7-y"),
                7 - k.pow(3) - d * k,
                Some(7),
            ),
        ] {
            let r = discover(&problem, DEFAULT_BUDGET);
            let c = r.certificate.as_ref().ok_or("projection missing")?;
            if !matches!(&c.answer,Answer::Extremum{value,..} if value==&expected.to_string())
                || c.problem != problem
                || !c.verify()
                || discover(&problem, r.work - 1).certificate.is_some()
            {
                return Err("unverified polynomial lift".into());
            }
            // The boundary assignment is feasible. A verifier must check
            // the other root before accepting any claim of optimality.
            if let Some(v) = boundary {
                let mut claim = c.clone();
                if let Answer::Extremum { example, value, .. } = &mut claim.answer {
                    for x in example.values_mut() {
                        *x = "0".into()
                    }
                    *value = v.to_string();
                }
                if claim.verify() {
                    return Err("accepted suboptimal boundary point".into());
                }
            }
            cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work,"rejected_boundary":boundary}));
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
