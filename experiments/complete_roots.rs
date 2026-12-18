//! An integer search can suggest roots. Only an identity accounts for all of them.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Solve 6j^2+j=2",
        "Solve z^3-10z^2+23z=14 over the reals",
        "Solve (4h+3)^2*(3h-5)=0 over the complex numbers",
        "Solve y^4=4*y^2",
        "Factor -6j^2-j+2 over the integers",
        "Factor 3y^4/7-12*y^2/7",
        "Solve (x-13)*(x^2+2)=0",
        "Factor u^2-v^2",
        "Factor t-t",
        "Solve 3u^2=7",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("invalid product or solution set".into());
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"search":d.root_search,"reason":d.reason}));
    }

    // Expand products independently. Only the resulting coefficients reach
    // the solver. Include a repeated and a zero root as well as both signs.
    let mut controls = 0;
    for a in -6i32..=6 {
        for b in a..=6 {
            let q = format!("Solve x^2-({})*x+({})=0", a + b, a * b);
            let d = discover(&q, DEFAULT_BUDGET);
            let c = d.certificate.ok_or("missing generated roots")?;
            let expected = if a == b {
                vec![(a.to_string(), 2)]
            } else {
                vec![(a.to_string(), 1), (b.to_string(), 1)]
            };
            if c.answer
                != (Answer::Roots {
                    variable: "x".into(),
                    roots: expected,
                })
                || !c.verify()
            {
                return Err("generated root mismatch".into());
            }
            controls += 1;
        }
    }
    let batch = || {
        Ok(inputs
            .iter()
            .map(|q| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":controls,"search":sample(5,batch)?}))
}
