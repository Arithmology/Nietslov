//! Two opposite offsets, each repeated. Grade the complete image by
//! the identity 1 + 3 + ... + (2n-1) = n², independent of discovery.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in [2, 3, 4, 5, 8, 12, 16, 24, 32] {
        let m = Manifest::from_value(&json!({
            "version":1,"given":{"n":n},"unknowns":{"z":"rational"},
            "definitions":{"A":{"value":"sum(j in 1..n: 2*j-1)"},
                           "R":{"value":"(A+n)/(3*(n+1))"}},
            "constraints":["(z-R)*(z+R)*(z-R)*(z+R)=0"],"goal":{"image":"z"}
        }))?;
        let compiled = m.compile()?;
        let d = m.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().ok_or("missing image")?;
        let expected = [-n, n].map(|x| Rational::new(x.into(), 3.into()).to_string());
        if d.compiled != compiled
            || !matches!(&c.proof.answer, Answer::Image{values,..} if values == &expected)
            || !c.verify_against(&m, None)?
            || m.discover(0)?.certificate().is_some()
        {
            return Err("coefficient, coverage or replay mismatch".into());
        }
        cases.push(json!({"independent":expected,"certificate":c,"work":d.result.work}));
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
