//! Can the solver move from a question to a verified infinite family by itself?
use super::sample;
use crate::{
    construction::{discover, Problem, DEFAULT_BUDGET},
    grid, lean, wire, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    // Prior capability: all ordered points in the same first observation box.
    let cube = |i| {
        let a = json!(["-", format!("x{i}"), 4]);
        json!(["*", a, ["*", a, a]])
    };
    let f = json!(["-", ["+", cube(0), ["+", cube(1), cube(2)]], 2]);
    let equality = json!(["-", 0, ["*", f, f]]);
    let finite = || {
        grid::index(
            &[8u32.into(), 8u32.into(), 8u32.into()],
            &equality,
            None,
            None,
            false,
        )
    };
    let count = finite()?
        .graph
        .ok_or("incomplete point search")?
        .count()
        .clone();
    let problems = [
        Problem::Sum {
            power: 3,
            terms: 3,
            value: 2,
        },
        Problem::Run {
            power: 3,
            counts: vec![2, 3, 4, 4, 3, 2],
        },
        Problem::Run {
            power: 3,
            counts: vec![1, 2, 3, 4, 4, 3, 2],
        },
    ];
    let mut cases = Vec::new();
    for (i, problem) in problems.iter().enumerate() {
        let result = discover(problem, DEFAULT_BUDGET)?;
        if i == 0 && count != result.rounds[0].observations.into() {
            return Err("observation counts disagree".into());
        }
        let mut report = json!({"problem":problem,"anchors":result.anchors,"rounds":result.rounds,"work":result.work,"status":"unknown"});
        if let Some(c) = result.certificate {
            if c.problem != *problem || !c.verify() || !lean::verify_family(&c)? {
                return Err("failed family verification".into());
            }
            report["status"] = json!("verified");
            report["certificate"] = wire::family_certificate(&c);
        } else if i < 2 {
            return Err("no family for a positive control".into());
        }
        cases.push(report);
    }
    let short = || discover(&problems[0], 81);
    if short()?.certificate.is_some() {
        return Err("point sampling alone produced a family".into());
    }
    Ok(json!({"cases":cases,"ordered_points":wire::number(count),
        "index_ns":sample(5,finite)?,"sample_only_ns":sample(5,short)?,
        "discovery_ns":sample(1,||discover(&problems[0],DEFAULT_BUDGET))?}))
}
