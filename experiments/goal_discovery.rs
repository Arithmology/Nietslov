//! Independent, synthetic controls. The input is always the request alone.
use super::sample;
use crate::{
    goal::{discover, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Evaluate (17-5/2)*(-1/3)",
        "Expand (u+v)^3",
        "Solve m+n=8; m-n=1",
        "Solve v*v+2=v^2+2",
        "Solve t=3; t*t=8",
        "Solve a*b=22; a*b-a=11",
        "Solve p*q=63; p^2*q=441",
        "Determine 5*r+5*s given r+s=19",
        "Determine r^2-s^2 given r-s=0",
        "Determine (r+s)^2 given r+s=13",
        "Determine r-s given r+s=19",
        "Determine x given x=2; x=3",
        "Solve a*b=18",
        "Solve z^2=25",
        "Solve k/k=1",
        "Solve a+b=9 over positive integers",
    ];
    let mut cases = Vec::new();
    let mut counts = [0usize; 3];
    let mut limits = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        // A root index has no lifting rounds. Give it its full first-trial cost.
        let first = if d.root_search.is_some() {
            d.work
        } else {
            d.trials.first().map_or(1, |t| {
                (t.equations * t.coordinates).max(1) + usize::from(t.parameters.is_some())
            })
        };
        limits.push(first);
        let direct = discover(problem, first);
        if direct.certificate.as_ref().map(|c| &c.answer)
            != d.certificate
                .as_ref()
                .filter(|c| c.depth == 0)
                .map(|c| &c.answer)
        {
            return Err("unlifted answer changed".into());
        }
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("invalid claim".into());
            }
            counts[c.depth] += 1;
        }
        cases.push(
            json!({"problem":problem,"first_budget":first,"first_work":direct.work,
            "work":d.work,"certificate":d.certificate,"trials":d.trials,"reason":d.reason}),
        );
    }
    let batch = |full: bool| {
        inputs
            .iter()
            .zip(&limits)
            .map(|(p, &n)| discover(p, if full { DEFAULT_BUDGET } else { n }).work)
            .sum::<usize>()
    };
    Ok(json!({"cases":cases,"first_success_by_depth":counts,
        "initial":sample(10,||Ok(batch(false)))?,"search":sample(10,||Ok(batch(true)))?}))
}
