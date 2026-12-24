//! Which certificates can Lean check? Ask for a proof of every worked
//! example. A refusal must say that no export exists or that the table is
//! too large for Lean. The verifier must repeat it with or without Lean.
use crate::{api, execute, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let mut refusals = BTreeMap::<String, usize>::new();
    for operation in ["construct", "manifest"] {
        let examples = api::specification(operation)?
            .as_object()
            .ok_or("missing examples")?
            .iter()
            .filter(|(name, _)| name.ends_with("example"));
        for (name, request) in examples {
            let certificate = &execute(request)?["certificate"];
            // Some examples show a search that stops without an answer.
            if certificate.is_null() {
                continue;
            }
            // Allow each check the budget that found the answer.
            let ask = |mut check: Value| {
                check["certificate"] = certificate.clone();
                if let Some(budget) = request.get("budget") {
                    check["budget"] = budget.clone();
                }
                execute(&check)
            };
            if ask(json!({"operation":"verify"}))?["valid"] != true {
                return Err(format!("{operation} {name} does not replay"));
            }
            let refusal = ask(json!({"operation":"lean_source"})).err();
            if let Some(reason) = &refusal {
                let verdict = ask(json!({"operation":"verify","verifier":"lean"}));
                let known = reason.contains("no Lean export") || reason == "Lean table limit";
                if !known || verdict.as_ref() != Err(reason) {
                    return Err(format!(
                        "{operation} {name} gives {reason:?} and then {verdict:?}"
                    ));
                }
                *refusals.entry(reason.clone()).or_default() += 1;
            }
            cases.push(json!({"operation":operation,"example":name,"refusal":refusal}));
        }
    }
    let native = refusals.values().sum::<usize>();
    Ok(
        json!({"certificates":cases.len(),"exported":cases.len()-native,
        "native_only":native,"refusals":refusals,"cases":cases}),
    )
}
