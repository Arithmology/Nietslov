//! Substitute a whole affine space into the requested observation.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Determine (u+2v)^5 given 3u+6v=15",
        "If 2u+v=9 and u-v=3, what is u^5+v^5?",
        "Find the value of (x+y)^4 when x+y=11",
        "Given r+s+t=13, compute (r+s+t)^4.",
        "Evaluate (3x-2)^6 at x=2",
        "Let f(t)=t^3-2t and g(z)=3z+4. Evaluate f(g(-2))",
        "Let f(t)=t^4-2t. Find f(b+c) given b+c=5",
        "Let f(x)=(2x-5)^2. Solve f(t)=9",
        "Let f(s)=2s-1, g(t)=f(t)^2. Expand g(x+1)",
        "What is (13/7)^2?",
        "If p+q=17, what is (p-q)^4?",
        "Find a^7 when a=3 and a=2",
        "Let f(x)=x+y. Evaluate f(4)",
        "Let f(x)=1. Evaluate f(1/0)",
        "If x+y=4, find x and explain why.",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("unverified observation".into());
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason,"root_search":d.root_search}));
    }

    // On x+m*y=t, the two readings reduce independently to t^k
    // and (t+y)^k. Only the first is constant.
    let mut controls = 0;
    for t in -5i32..=5 {
        for m in [-2, 1, 3] {
            for k in 2..=5 {
                for slope in [m, m + 1] {
                    let q = format!(
                        "Determine (x+({slope})*y)^{k} given 3x+({})*y={}",
                        3 * m,
                        3 * t
                    );
                    let d = discover(&q, DEFAULT_BUDGET);
                    if d.trials.len() != 1 || d.trials[0].parameters != Some(1) {
                        return Err("expected one free parameter".into());
                    }
                    let expected = (slope == m).then(|| t.pow(k).to_string());
                    let actual = match d.certificate {
                        Some(c) if c.verify() => match c.answer {
                            Answer::Determined { value, .. } => Some(value),
                            _ => return Err("unexpected answer type".into()),
                        },
                        None => None,
                        _ => return Err("invalid certificate".into()),
                    };
                    if actual != expected {
                        return Err("observation mismatch".into());
                    }
                    controls += 1;
                }
            }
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
