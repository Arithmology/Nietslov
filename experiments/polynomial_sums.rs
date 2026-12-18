//! A uniform claim, independently checked against direct finite addition.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Int, Rational as Q, Result,
};
use serde_json::{json, Value};

fn numeric(question: &str) -> Result<String> {
    match discover(question, DEFAULT_BUDGET)
        .certificate
        .map(|c| c.answer)
    {
        Some(Answer::Sum { value: Some(v), .. }) => Ok(v),
        _ => Err("missing numerical sum".into()),
    }
}

pub fn study() -> Result<Value> {
    let inputs = [
        "Sum 3j^2-5j+7 for j=4..n",
        "Sum 3j^2-5j+7 for j=4..1000000000",
        "Evaluate $\\sum_{i=1}^{9} i^2$.",
        "Sum (u+2)^4/7 for u=0..m",
        "Let f(t)=t^3-2t. Sum f(k) for k=2..17",
        "Sum 6 for x=4..2",
        "Sum i-i for i=0..n",
        "Sum 1/2 for k=1..n",
        "Find $\\sum_{j=2}^n (2j+1)$.",
        "Sum k^5 for k=1..1000000000000",
        "Sum 1/j for j=1..n",
        "Sum x*y for x=0..12",
        "Sum x for x=2..x",
        "Sum x^17 for x=1..8",
        "Evaluate $\\sum_{j=1}^n j+2$.",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("unverified summation".into());
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    let mut generated = 0;
    for a in -3i64..=3 {
        for start in [0, 1, 4, 11] {
            for end in [0, 1, 3, 4, 7, 11, 25] {
                let q = format!("Sum ({a}*j^3-2j+5)/7 for j={start}..{end}");
                let total: i64 = (start..=end).map(|j: i64| a * j.pow(3) - 2 * j + 5).sum();
                if numeric(&q)? != Q::new(Int::from(total), 7.into()).to_string() {
                    return Err("finite addition disagreed".into());
                }
                generated += 1;
            }
        }
    }

    let mut controls = vec![];
    for end in [10i64, 1000, 1000000] {
        let q = format!("Sum 3j^2-5j+7 for j=4..{end}");
        let direct = || {
            Ok((4..=end)
                .map(|j| {
                    let x = std::hint::black_box(j);
                    3 * x * x - 5 * x + 7
                })
                .sum::<i64>()
                .to_string())
        };
        let value = numeric(&q)?;
        if direct()? != value {
            return Err("scaling control disagreed".into());
        }
        controls.push(json!({"problem":q,"value":value,"direct":sample(5,direct)?,"discovered":sample(10,||numeric(&q))?}));
    }
    Ok(json!({"cases":cases,"generated":generated,"controls":controls}))
}
