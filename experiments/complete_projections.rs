//! Can a root count turn a short witness list into an exhaustive search?
use crate::{
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 3u64..=14 {
        let (a, b) = (k.pow(3), (k + 2).pow(3));
        let m = k * (k + 1);
        // Controls supply no search bounds. The known positive pairs in
        // the second family have x = 1 or 2k+1. The third uses Dujella's
        // extension after division by k. In the last two x = 1 suffices.
        let controls = [
            (
                format!("Model natural x,y; (x^3-{a})*(x^3-{b})=0; y=x^2+2; maximum 3*y-x"),
                3 * ((k + 2).pow(2) + 2) - (k + 2),
            ),
            (
                format!("Model natural y,x; {}*x^4={m}*y^2+1; maximum y-x", m + 1),
                (2 * k + 1).pow(2) + 2 - (2 * k + 1),
            ),
            (
                format!(
                    "Model natural d,s,u,v; s^2=1+{}*d; {}*d+1=u^2; {m}*d+1=v^2; maximum d+s",
                    4 * k * k,
                    k * (k - 1)
                ),
                24 * k * k - 5,
            ),
            (
                format!("Model natural x,y; {}*x^4-y^2=1; maximum x+y", k * k + 1),
                k + 1,
            ),
            (
                format!(
                    "Model natural x,y; {}*x^4-{}*y^2=2; maximum x+y",
                    2 * k + 3,
                    2 * k + 1
                ),
                2,
            ),
        ];
        for (problem, expected) in controls {
            let result = discover(&problem, DEFAULT_BUDGET);
            let c = result
                .certificate
                .as_ref()
                .ok_or("missing finite projection")?;
            if c.problem != problem
                || !matches!(&c.answer, Answer::Extremum {value, identity:Some(BoundIdentity::CompleteProjection{..}),..} if value == &expected.to_string())
                || !c.verify_with_resources(Resources::with_work(256))?
            {
                return Err("unverified integer projection".into());
            }
            let short = discover(&problem, result.work - 1);
            if short.certificate.is_some() {
                return Err("incomplete projection certified an optimum".into());
            }
            cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work,"interrupted":short.reason}));
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
