//! Can untouched words recover a mathematical declaration?
use crate::{
    goal::{self, Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut questions = vec![];
    for n in 3..=8 {
        // The unordered pair is fixed by its sum and product. For fixed
        // sum, the minimum square sum is attained at equal entries.
        // Count p+2q by choosing q. Finally square the reciprocal relation.
        for (text, expected) in [
            (
                format!(
                    "Two positive reals r,s have sum {} and product {}. Determine r²+s².",
                    n + 2,
                    2 * n
                ),
                n * n + 4,
            ),
            (
                format!(
                    "Find the minimum of a^2+b^2 over real a,b subject to a+b={}.",
                    2 * n
                ),
                2 * n * n,
            ),
            (
                format!("How many ordered pairs of nonnegative integers (p,q) satisfy p+2q={n}?"),
                n / 2 + 1,
            ),
            (
                format!("Nonzero real t satisfies t+1/t={n}. Find t²+1/t²."),
                n * n - 2,
            ),
        ] {
            questions.push((text, json!(expected.to_string())));
        }
    }
    compare(questions)
}

pub(super) fn compare(questions: Vec<(String, Value)>) -> Result<Value> {
    let mut cases = Vec::new();
    let mut direct = 0;
    for (text, expected) in questions {
        let input = Manifest::Statement {
            version: 1,
            statement: text.clone(),
        };
        let old = goal::discover(&text, DEFAULT_BUDGET);
        let d = input.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().ok_or("missing statement proof")?;
        let correct = |a: &Answer| match a {
            Answer::Determined { value, .. }
            | Answer::PolynomialIdentity { value, .. }
            | Answer::Integral { value, .. }
            | Answer::Value { value }
            | Answer::Count { count: value }
            | Answer::NormalizedExtremum { value, .. }
            | Answer::GramExtremum { value, .. }
            | Answer::Quadrature { value, .. }
            | Answer::Extremum { value, .. } => expected == value.as_str(),
            Answer::Image { values, .. } if expected.is_array() => json!(values) == expected,
            _ => json!(a) == expected,
        };
        if let Some(previous) = &old.certificate {
            if !correct(&previous.answer) || !previous.verify() {
                return Err("invalid control".into());
            }
            direct += 1;
        }
        if d.inferred.is_none() || !correct(&c.proof.answer) || !c.verify_against(&input, None)? {
            return Err(format!("invalid inferred declaration for {text}"));
        }
        let short = input.discover(0)?;
        if short.certificate().is_some() {
            return Err("unfunded statement proof".into());
        }
        cases.push(
            json!({"statement":text,"expected":expected,"inferred":d.inferred,
                "control":old,"work":d.result.work,"certificate":c}),
        );
    }
    Ok(json!({"direct":direct,"inferred":cases.len(),"cases":cases}))
}
