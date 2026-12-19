//! Independent controls for two ways of ordering an image. The engine
//! receives only each original model, with the usual resource defaults.
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Rational, Result,
};
use serde_json::{json, Value};

const PAIRS: &str =
    "Model natural a,b,c,d; a>0; b>0; c>0; d>0; a<c; 2*a^2+b^3=2*c^2+d^3; minimum 2*a^2+b^3";
const BLOCK: &str = "Model real a,b,c,d; a*c+b*d=3; minimum 2*(a^2*c^2+b^2*d^2)+a^2*d^2+b^2*c^2";
const MOMENT: &str = "Model real a,b,c,d,e; a^2+b^2+c^2+d^2+e^2=7; minimum a^4+b^4+c^4+d^4+e^4";
const OPEN: &str = "Model real a,b,c,d; a*c+b*d=3; minimum (a*c)^2+(b*d)^2+a^2*d^2";

pub fn study() -> Result<Value> {
    // Directly count representations of consecutive integers. Either
    // coordinate above the tested value would already exceed the sum.
    let first = (1usize..=256)
        .find(|&v| {
            (1..=v)
                .filter(|&a| (1..=v).any(|b| 2 * a * a + b * b * b == v))
                .count()
                > 1
        })
        .ok_or("no control collision")?;
    // Twice the block objective minus 3(ac+bd)^2 is
    // (ac-bd)^2 + 2(ad-bc)^2. Equal factors give equality.
    let block = Rational::new((3 * 3 * 3).into(), 2.into());
    // Cauchy applied to the squares, with all five squares equal.
    let moment = Rational::new((7 * 7).into(), 5.into());
    let mut cases = vec![];
    for (problem, control) in [
        (PAIRS, first.to_string()),
        (BLOCK, block.to_string()),
        (MOMENT, moment.to_string()),
    ] {
        let d = discover_with_resources(problem, Resources::default());
        let c = d.certificate.as_ref().ok_or("missing extremum")?;
        if !matches!(&c.answer,Answer::Extremum{value,..} if *value==control) || !c.verify() {
            return Err("independent extremum control disagrees".into());
        }
        let short = discover_with_resources(problem, Resources::with_work(d.work - 1));
        if short.certificate.is_some() || short.reason.as_deref() != Some("budget exhausted") {
            return Err("accepted an incomplete proof".into());
        }
        cases.push(json!({"control":control,"one_less":short,"result":d}));
    }
    // Equality would require ac = bd = 3/2 and ad = 0 simultaneously.
    let open = discover_with_resources(OPEN, Resources::default());
    if open.certificate.is_some() {
        return Err("unattained infimum accepted".into());
    }
    Ok(json!({"cases":cases,"unattained":{"problem":OPEN,"result":open}}))
}
