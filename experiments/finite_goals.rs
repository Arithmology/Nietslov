//! Counts, full fibers and observables on independently generated integer systems.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    grid, lean, Nat, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let requests = [
        "Determine r*s given r+s=1",
        "Determine r*s given r+s=1 over nonnegative integers",
        "Determine r*s given r+s=3 over nonnegative integers",
        "Solve 5h+7k=70 over nonnegative integers",
        "Count 5h+7k=70 over nonnegative integers",
        "Count 5h-7k=70 over nonnegative integers",
        "Count 5h-7k=70 over 0..15",
        "Solve u^2+v^2=25 over 0..7",
        "Count u+v=5; u*v=6 over nonnegative integers",
        "Determine v given u+v=0; u=1 over 0..4",
        "Count 3*a+b=21; c=2*a+1; d=c-b over 0..16",
        "Count 2*x+y=8; z=x+y; 2*w+v=12 over 0..10",
        "Count x+y=4; y-z=8; w=x+y over 0..12",
        "Count x^2+y^2+2*z^2=53 over 0..26",
        "Count 2*x^2-y*x+z=0 over 0..26",
    ];
    let mut cases = Vec::new();
    for problem in requests {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("invalid finite result".into());
            }
        }
        cases.push(
            json!({"problem":problem,"certificate":d.certificate,"work":d.work,
            "reason":d.reason,"trials":d.trials}),
        );
    }
    // Independent counts for a chain, two components and an empty box.
    for (case, expected) in cases[10..].iter().zip(["4", "30", "0"]) {
        if case["certificate"]["answer"]["count"] != expected {
            return Err("wrong count after eliminating determined coordinates".into());
        }
    }
    // Exhaust both boxes independently, including a double root.
    let mut totals = [0usize; 2];
    for x in 0..=26 {
        for y in 0..=26 {
            for z in 0..=26 {
                totals[0] += usize::from(x * x + y * y + 2 * z * z == 53);
                totals[1] += usize::from(2 * x * x + z == y * x);
            }
        }
    }
    for (case, expected) in cases[13..].iter().zip(totals) {
        if case["certificate"]["answer"]["count"] != expected.to_string().as_str() {
            return Err("quadratic sections disagree with full enumeration".into());
        }
    }
    // Same exact counting task for all three paths. The old interface
    // needs both a bounding box and a hand-supplied polynomial test.
    let mut controls = vec![];
    for b in [14u32, 70, 350] {
        let q = format!("Count 5h+7k={b} over nonnegative integers");
        let infer = || match discover(&q, DEFAULT_BUDGET).certificate.map(|c| c.answer) {
            Some(Answer::Count { count }) => Ok(count),
            _ => Err("missing count".to_string()),
        };
        let bounds = [Nat::from(b / 5), Nat::from(b / 7)];
        let f = json!(["-", ["+", ["*", 5, "x0"], ["*", 7, "x1"]], b]);
        let expr = json!(["-", 0, ["*", f, f]]);
        let supplied = || {
            Ok(
                grid::index(&bounds, &expr, None, Some(DEFAULT_BUDGET), false)?
                    .graph
                    .ok_or("incomplete graph")?
                    .count()
                    .to_string(),
            )
        };
        let exhaustive = (0..=b / 5)
            .flat_map(|x| (0..=b / 7).map(move |y| (x, y)))
            .filter(|&(x, y)| 5 * x + 7 * y == b)
            .count()
            .to_string();
        if infer()? != exhaustive || supplied()? != exhaustive {
            return Err("count mismatch".into());
        }
        controls.push(json!({"problem":q,"count":exhaustive,
            "supplied":sample(5,supplied)?,"automatic":sample(5,infer)?}));
    }
    Ok(json!({"cases":cases,"controls":controls}))
}
