//! A formal input must survive either transport, including YAML line breaks.
use crate::{manifest::Manifest, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 2..=4 {
        for field in ["real", "positive"] {
            let document = json!({"version":1,"unknowns":{"x":field,"y":field},
                "constraints":[format!("x + y = {n}")],"goal":{"minimum":"x^2 + y^2"}});
            let input = Manifest::from_value(&document)?;
            let compiled = input.compile()?;
            for gap in ["  ", "\n    ", " \n      "] {
                let relation = format!("x + y = {n}").replace(' ', gap);
                let yaml = format!("version: 1\nunknowns: {{x: {field}, y: {field}}}\nconstraints:\n  - >-\n    {relation}\ngoal: {{minimum: 'x^2 + y^2'}}");
                let source = Manifest::parse(&yaml)?;
                if source.compile()? != compiled {
                    return Err("line breaks changed the compiled problem".into());
                }
                cases.push(json!({"yaml":yaml,"control":document,"compiled":compiled}));
            }
        }
    }
    Ok(json!({"cases":cases}))
}
