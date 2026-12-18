//! Hold the mathematics fixed as the request and its representation change.
use crate::{execute, goal, lean, Rational, Result};
use serde_json::{json, Value};

fn check(cases: &mut Vec<Value>, problem: &str, expected: Option<String>) -> Result<()> {
    let d = goal::discover(problem, goal::DEFAULT_BUDGET);
    let response = execute(&json!({"operation":"construct","problem":problem}))?;
    if response["certificate"] != json!(d.certificate)
        || response["interpretation"] != json!(d.interpretation)
        || response["answer"]["value"] != json!(expected)
    {
        return Err(format!("request mismatch for {problem}"));
    }
    match (&d.certificate, &expected) {
        (Some(c), Some(_)) if c.problem == problem && c.verify() && lean::verify_goal(c)? => {}
        (None, None) => {}
        _ => return Err(format!("failed equivalence control for {problem}")),
    }
    if let Some(reading) = &d.interpretation {
        let replay = goal::discover(reading, goal::DEFAULT_BUDGET);
        if replay.certificate.map(|c| c.answer) != d.certificate.as_ref().map(|c| c.answer.clone())
        {
            return Err(format!("interpretation changed the answer for {problem}"));
        }
    }
    cases.push(
        json!({"problem":problem,"expected":expected,"interpretation":d.interpretation,
        "reason":d.reason,"certificate":d.certificate,"work":d.work}),
    );
    Ok(())
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for i in 1..=20 {
        let (a, b) = (1000 + i, 2000 + 2 * i);
        for (op, value) in [
            ("sum", (a + b).to_string()),
            ("product", (a * b).to_string()),
            (
                "average",
                Rational::new((a + b).into(), 2.into()).to_string(),
            ),
        ] {
            check(
                &mut cases,
                &format!("Find the {op} of {a} and {b}."),
                Some(value),
            )?;
            check(
                &mut cases,
                &format!("Find the {op} of 1,{i:03} and 2,{:03}.", 2 * i),
                None,
            )?;
        }
        let square = i * i;
        for (expr, value) in [("x", i), ("x+0", i), ("1*x", i), ("2*x", 2 * i)] {
            check(
                &mut cases,
                &format!("Model positive x; x^2={square}; find {expr}"),
                Some(value.to_string()),
            )?;
        }
        for expr in ["R.perimeter", "4*R.side"] {
            check(
                &mut cases,
                &format!("Theory R:Square; R.area={square}; find {expr}"),
                Some((4 * i).to_string()),
            )?;
        }
        // Direct enumeration of both admissible points, independent of the index.
        let expr = format!("{i}*r*s+{i}");
        let values = [0, 1].map(|r| i * r * (1 - r) + i);
        if values[0] != values[1] {
            return Err("varying control".into());
        }
        for question in [
            format!("Determine {expr} given r+s=1 over nonnegative integers"),
            format!("Space r,s in 0..1; where r+s=1; find {expr}"),
            format!("Model natural r,s; r+s=1; find {expr}"),
            format!("Theory r,s:natural; r+s=1; find {expr}"),
        ] {
            check(&mut cases, &question, Some(values[0].to_string()))?;
        }
    }
    for (problem, expected) in [
        (
            "Two nonnegative integers have a sum of 1. Find their product.",
            Some("0"),
        ),
        ("Find the sum of [1,000].", Some("1")),
        ("Model positive x; x^2=9; find -2*x+1", Some("-5")),
        ("Model positive x; x^2=9; find x/2", Some("3/2")),
        ("Model natural r,s; r+s=1; r>0; s>0; find r*s", None),
        ("Model integer r,s; r+s=1; find r*s", None),
        ("Model nonnegative r,s; r+s=1; find r*s", None),
        ("Model natural r,s; r+s=2; find r*s", None),
        ("Model real x; positive y; x^2=9; find 2*x", None),
    ] {
        check(&mut cases, problem, expected.map(str::to_owned))?;
    }
    let proved = cases
        .iter()
        .filter(|case| !case["certificate"].is_null())
        .count();
    Ok(json!({"proved":proved,"abstained":cases.len()-proved,"cases":cases}))
}
