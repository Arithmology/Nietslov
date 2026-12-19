//! Can a basis found without a target also settle polynomial observations?
use crate::{
    goal::{discover, discover_direct, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1..=12 {
        for d in [0, 1, -1] {
            let sum = 2 * k + d;
            let model = format!("Model real x,y; x+y={sum}; x>={k}; y>={k}");
            let basis = match d {
                0 => Some(json!([
                    [["1", "0"], k.to_string()],
                    [["0", "1"], k.to_string()]
                ])),
                1 => Some(json!([[["1", "1"], sum.to_string()]])),
                _ => None,
            };
            cases.push((format!("{model}; observables"), basis));
            for (expr, value) in [
                ("x*y", k * k),
                ("(x-y)^2", 0),
                ("x^2+y^2", 2 * k * k),
                ("x^3+y^3", 2 * k * k * k),
                ("x", k),
                ("x+y", sum),
            ] {
                let fixed = d == 0 || (d == 1 && expr == "x+y");
                cases.push((
                    format!("{model}; find {expr}"),
                    fixed.then(|| json!(value.to_string())),
                ));
            }
        }
        let model = format!("Model real a,b,c; a+b+c={}; a>={k}; b+c>={}", 3 * k, 2 * k);
        // a*b+c = 2k + (k-1)b is fixed only at k=1.
        for (expr, value) in [
            ("a*(b+c)", Some(2 * k * k)),
            ("a*b+c", (k == 1).then_some(2)),
            ("b*c", None),
            ("b+c", Some(2 * k)),
            ("a^2+(b+c)^2", Some(5 * k * k)),
        ] {
            cases.push((
                format!("{model}; find {expr}"),
                value.map(|v| json!(v.to_string())),
            ));
        }
    }
    let mut evidence = vec![];
    let mut answered = 0;
    let mut direct = 0;
    for (problem, expected) in &cases {
        let d = discover(problem, DEFAULT_BUDGET);
        let got = match d.certificate.as_ref().map(|c| &c.answer) {
            Some(Answer::Determined { value, .. }) => Some(json!(value)),
            Some(Answer::Observables { basis, .. }) => Some(json!(basis)),
            None => None,
            _ => return Err(format!("unexpected answer for {problem}")),
        };
        if &got != expected {
            return Err(format!("unexpected result for {problem}: {d:?}"));
        }
        if let Some(c) = &d.certificate {
            if c.problem != *problem || !c.verify() || !lean::verify_goal(c)? {
                return Err(format!("failed verification for {problem}"));
            }
            answered += 1;
        }
        let baseline = if problem.contains("; find ") {
            let control = discover_direct(problem, DEFAULT_BUDGET);
            if let Some(c) = &control.certificate {
                if !matches!(&c.answer,Answer::Determined {value,..} if Some(json!(value))==*expected)
                    || !c.verify()
                {
                    return Err(format!("control differs for {problem}"));
                }
                direct += 1;
            }
            Some(control)
        } else {
            None
        };
        evidence.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"reason":d.reason,"work":d.work,"direct":baseline}));
    }
    let search = super::sample(5, || {
        Ok(cases
            .iter()
            .map(|(p, _)| discover(p, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(json!({"cases":evidence,"answered":answered,"direct_targets":direct,"search":search}))
}
