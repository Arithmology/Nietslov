//! Run the frozen declarations without passing case labels to discovery.
use crate::{
    goal::{Goal, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn check(doc: &Value, expected: bool) -> Result<Value> {
    let m = Manifest::from_value(doc)?;
    let d = m.discover(DEFAULT_BUDGET)?;
    if d.result.goal != Some(Goal::Impossible) || d.result.trials.is_empty() {
        return Err("declaration did not reach impossibility search".into());
    }
    let verdict = d.impossible();
    let cert = d.certificate();
    if let Some(c) = &cert {
        if verdict != Some(expected) || !c.verify_against(&m, None)? {
            return Err("wrong verdict or failed replay".into());
        }
    }
    Ok(
        json!({"compiled":d.compiled, "impossible":verdict, "reason":d.result.reason,
              "work":d.result.work, "verified":cert.is_some(), "certificate":cert}),
    )
}

pub fn study() -> Result<Value> {
    let input: Value =
        serde_json::from_str(include_str!("impossible100.json")).map_err(|e| e.to_string())?;
    let docs = input.as_object().ok_or("expected named declarations")?;
    let mut cases = serde_json::Map::new();
    let mut proved = 0;
    for (name, doc) in docs {
        let row = check(doc, true)?;
        proved += usize::from(row["impossible"] == true);
        cases.insert(name.clone(), row);
    }

    // Substitution gives 2x = n+1 and 2y = n-1.
    let mut controls = vec![];
    for n in -5..=5 {
        let doc = json!({"version":1,"unknowns":{"x":"integer","y":"integer"},
            "constraints":[format!("x+y={n}"),"x-y=1"],"goal":{"impossible":true}});
        let row = check(&doc, n % 2 == 0)?;
        if row["impossible"].is_null() {
            return Err("undecided parity control".into());
        }
        controls.push(json!({"n":n, "expected":n % 2 == 0, "result":row}));
    }
    Ok(
        json!({"compiled":cases.len(),"proved":proved,"unknown":cases.len()-proved,
              "cases":cases,"controls":controls}),
    )
}
