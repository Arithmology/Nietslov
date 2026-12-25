//! Replay mathematical inputs and independent controls from the former
//! intake studies. Only the declaration goes to the solver.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    manifest: Manifest,
    expected: Value,
    budget: Option<usize>,
    #[serde(default)]
    optional: bool,
}

pub(crate) fn compare(data: &str) -> Result<Value> {
    let mut cases = vec![];
    let mut solved = 0;
    for (i, line) in data.lines().enumerate() {
        let Case {
            manifest,
            expected,
            budget,
            optional,
        } = serde_json::from_str(line).map_err(|e| format!("case {}: {e}", i + 1))?;
        let d = manifest.discover(budget.unwrap_or(DEFAULT_BUDGET))?;
        let certificate = d.certificate();
        if let Some(c) = &certificate {
            let correct = match &c.proof.answer {
                Answer::Determined { value, .. }
                | Answer::PolynomialIdentity { value, .. }
                | Answer::Integral { value, .. }
                | Answer::Value { value }
                | Answer::Count { count: value }
                | Answer::NormalizedExtremum { value, .. }
                | Answer::GramExtremum { value, .. }
                | Answer::Quadrature { value, .. }
                | Answer::Extremum { value, .. }
                    if expected.is_string() =>
                {
                    expected == value.as_str()
                }
                Answer::AlgebraicExtremum { value, .. } if expected.is_string() => {
                    value.closed.as_deref() == expected.as_str()
                }
                Answer::Image { values, .. } if expected.is_array() => json!(values) == expected,
                other => json!(other) == expected,
            };
            if !correct
                || !c.verify_against(&manifest, budget.map(crate::goal::Resources::with_work))?
            {
                return Err(format!("invalid proof in case {}", i + 1));
            }
            solved += 1;
        } else if !optional {
            return Err(format!("missing proof in case {}", i + 1));
        }
        if manifest.discover(0)?.certificate().is_some() {
            return Err("unfunded proof".into());
        }
        cases.push(
            json!({"manifest":manifest,"expected":expected,"work":d.result.work,
            "reason":d.result.reason,"certificate":certificate}),
        );
    }
    Ok(json!({"solved":solved,"unknown":cases.len()-solved,"cases":cases}))
}
