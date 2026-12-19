//! Can the prover discover and justify the questions between a model and its target?
use crate::{
    goal::{discover, discover_direct, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1..=12i32 {
        let n = k * k + (k + 1).pow(2);
        let product = k * (k + 1);
        let sum = 2 * k + 1;
        let cubes = k.pow(3) + (k + 1).pow(3);
        let mut add = |family, control, conditions: String, target, answer| {
            cases.push((
                family,
                control,
                format!("Model real x,y; {conditions}; find {target}"),
                answer,
            ));
        };
        for (control, d) in [("fixed", 0), ("variable", 1), ("empty", -1)] {
            let fixed = d == 0;
            let sign = match d {
                0 => 0,
                1 => -sum,
                _ => sum + 1,
            };
            let lower = match d {
                0 => k,
                1 => 0,
                _ => k + 1,
            };
            add(
                "sum",
                control,
                format!("x^2+y^2={n}; x*y={product}; x+y>={sign}"),
                "x^3+y^3",
                fixed.then_some(cubes),
            );
            add(
                "tangent",
                control,
                format!("x^2+y^2={}; x>={lower}", k * k),
                "x+y",
                fixed.then_some(k),
            );
            add(
                "product",
                control,
                format!("x*y>={k}; x*y<={}", k + d),
                "x^2*y^2",
                fixed.then_some(k * k),
            );
        }
        add(
            "sign",
            "fixed",
            format!("x^2+y^2={n}; x*y={product}; x>0"),
            "x^3+y^3",
            Some(cubes),
        );
        add(
            "scaled",
            "fixed",
            format!("x^2+4*y^2={n}; x*y={}; x>0", product / 2),
            "x^3+8*y^3",
            Some(cubes),
        );
        add(
            "chain",
            "fixed",
            format!("x*y>={k}; x*y<={k}; x+y>={}; x+y<={}", k + 1, k + 1),
            "x^3+y^3",
            Some(1 + k.pow(3)),
        );
    }
    let mut evidence = vec![];
    let (mut answered, mut counterexamples, mut direct) = (0, 0, 0);
    for (family, control, p, expected) in &cases {
        let d = discover(p, DEFAULT_BUDGET);
        let baseline = discover_direct(p, DEFAULT_BUDGET);
        let check = |c: &crate::goal::Certificate| {
            c.problem == *p
                && c.verify()
                && matches!(&c.answer,Answer::Determined{value,..} if Some(value.clone())==expected.map(|v|v.to_string()))
        };
        if let Some(c) = &baseline.certificate {
            if !check(c) {
                return Err(format!("invalid direct result for {p}"));
            }
            direct += 1;
        }
        if let Some(c) = &d.certificate {
            if !check(c) || !lean::verify_goal(c)? {
                return Err(format!("invalid answer for {p}"));
            }
            answered += 1;
        } else if expected.is_some() {
            return Err(format!("missed {p}"));
        }
        let pair = d
            .reduction_search
            .as_ref()
            .and_then(|r| r.counterexample.as_ref());
        if pair.is_some() != (*control == "variable") {
            return Err(format!("unexpected variation evidence for {p}"));
        }
        counterexamples += usize::from(pair.is_some());
        evidence.push(json!({"family":family,"control":control,"problem":p,"expected":expected,"certificate":d.certificate,"work":d.work,"reason":d.reason,"search":d.reduction_search,"direct":baseline}));
    }
    let measure = |solve: fn(&str, usize) -> crate::goal::Discovery| {
        super::sample(1, || {
            Ok(cases
                .iter()
                .map(|(_, _, p, _)| solve(p, DEFAULT_BUDGET).work)
                .sum::<usize>())
        })
    };
    Ok(
        json!({"cases":evidence,"answered":answered,"counterexamples":counterexamples,"direct":direct,"direct_time":measure(discover_direct)?,"search_time":measure(discover)?}),
    )
}
