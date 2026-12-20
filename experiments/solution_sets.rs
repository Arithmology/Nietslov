//! Compare complete point lists with direct product enumeration and
//! integer roots with a family of independently known linear factors.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn check(input: Value, expected: Value) -> Result<Value> {
    let m = Manifest::from_value(&input)?;
    let discovery = m.discover(DEFAULT_BUDGET)?;
    let c = discovery.certificate().ok_or("missing set")?;
    let actual = match &c.proof.answer {
        Answer::Points { variables, points } if variables == &["a", "b"] => json!(points),
        Answer::IntegerRoots {
            variable, values, ..
        } if variable == "t" => json!(values),
        _ => return Err("wrong solution domain".into()),
    };
    if actual != expected
        || !c.verify_against(&m, None)?
        || m.discover(discovery.result.work.saturating_sub(1))?
            .certificate()
            .is_some()
    {
        return Err("solution set, replay or budget mismatch".into());
    }
    Ok(json!({"independent":expected,"certificate":c,"work":discovery.result.work}))
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 1..=5 {
        let domain = format!("0..{n}");
        for target in 0..=3 * n + 1 {
            let points = (0..=n)
                .flat_map(|a| (0..=n).map(move |b| [a, b]))
                .filter(|[a, b]| 2 * a + b == target)
                .collect::<Vec<_>>();
            cases.push(check(
                json!({"version":1,"unknowns":{"b":domain,"a":domain},
                "constraints":[format!("2*a+b={target}")],"goal":{"solve":"all"}}),
                json!(points),
            )?);
        }
    }
    for n in -4i32..=4 {
        for a in [2, 3] {
            // One repeated integer root and one rational root. Their
            // coincidence, when n=0, must yield just one solution.
            let mut values = vec![n];
            if n % a == 0 && n != 0 {
                values.push(-n / a);
            }
            values.sort_unstable();
            cases.push(check(
                json!({"version":1,"unknowns":{"t":"integer"},
                "constraints":[format!("(t-({n}))^2*({a}*t+({n}))=0")],"goal":{"solve":"all"}}),
                json!(values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            )?);
        }
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
