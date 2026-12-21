//! Two inverse equations give independently known reduced fractions.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Int, Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for e in [10, 19, 20, 23, 31] {
        let m = Manifest::from_value(&json!({
            "version":1,"unknowns":{"x":"rational","y":"rational"},
            "constraints":[format!("(10^{e})^2*x=7"), "y*(x+1)=1"],"goal":{"image":"x"}
        }))?;
        let d = m.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().ok_or("missing inverse")?;
        let a = Int::from(100).pow(e);
        let x = Rational::new(7.into(), a.clone()).to_string();
        let y = Rational::new(a.clone(), a + 7).to_string();
        if !matches!(&c.proof.answer,Answer::Image{values,examples}
            if values==std::slice::from_ref(&x) && examples.len()==1 && examples[0]["x"]==x && examples[0]["y"]==y)
            || !c.verify_against(&m, None)?
            || m.discover(0)?.certificate().is_some()
        {
            return Err("inverse or replay mismatch".into());
        }
        cases.push(json!({"independent":[x,y],"certificate":c,"work":d.result.work}));
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
