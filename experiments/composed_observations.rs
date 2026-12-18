//! Can exact intermediate observations determine a result when no single
//! assignment is forced? The control is the same API with composition off.
use super::sample;
use crate::{
    goal::{discover, discover_direct, Answer, Certificate, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

fn values(c: &Certificate) -> Result<Vec<String>> {
    if !c.verify() {
        return Err("certificate replay failed".into());
    }
    match &c.answer {
        Answer::Determined { value, .. } => Ok(vec![value.clone()]),
        Answer::Image { values, .. } => Ok(values.clone()),
        _ => Err("unexpected observation".into()),
    }
}

pub fn study() -> Result<Value> {
    let inputs = [
        ("Determine (x+y)^2 given x^2+y^2=65; x*y=28", Some(vec!["121"])),
        ("Determine abs(x+y) given x^2+y^2=65; x*y=28", Some(vec!["11"])),
        ("Determine min(x,y) given x+y=11; x*y=28", Some(vec!["4"])),
        ("Determine (x+y)^4+(z+w)^4 given x^2+y^2=65; x*y=28; z^2+w^2=85; z*w=42", Some(vec!["43202"])),
        ("Determine (x+y)^3*(u+v)^3 given x^2+y^2=5; x*y=2; z^2+w^2=25; z*w=12; u^2+v^2=45; u*v=18; (x+y)*(z+w)=21; (z+w)*(u+v)=63", Some(vec!["19683"])),
        ("Image abs(x) given x^2+y^2=65; x*y=28", Some(vec!["4", "7"])),
        ("Image max(x,y) given x+y=4 over 0..4", Some(vec!["2", "3", "4"])),
        ("Image min(x,y) given x^2=1; y^2=4; x+y=8", Some(vec![])),
        ("Determine abs(x) given x^2+y^2=65; x*y=28", None),
        ("Determine sqrt(x) given x^2=4", None),
        ("Determine abs(x) given x^2=4; z=3; z=7", None),
        ("Determine abs(x) given x*y=1", None),
    ];
    let mut cases = Vec::new();
    let mut direct = 0;
    let mut found = 0;
    for (problem, expected) in &inputs {
        let control = discover_direct(problem, DEFAULT_BUDGET);
        let d = discover(problem, DEFAULT_BUDGET);
        let actual = d.certificate.as_ref().map(values).transpose()?;
        let reference = expected
            .as_ref()
            .map(|vs| vs.iter().map(|v| v.to_string()).collect::<Vec<_>>());
        if actual != reference {
            return Err(format!("control mismatch for {problem}"));
        }
        if let Some(c) = &control.certificate {
            direct += 1;
            if Some(values(c)?) != actual {
                return Err(format!("direct answer changed for {problem}"));
            }
        }
        if let Some(c) = &d.certificate {
            if c.problem != *problem || !lean::verify_goal(c)? {
                return Err(format!("unverified observation {problem}"));
            }
            found += 1;
        }
        cases.push(json!({"problem":problem,"direct":control,"work":d.work,"certificate":d.certificate,"reason":d.reason}));
    }
    // Every ordered solution is a signed permutation of (a,b). Select the
    // requested coordinates by exhaustive enumeration in an independent box.
    let mut generated = 0;
    for a in 1i32..=6 {
        for b in a + 1..=9 {
            let givens = format!("x^2+y^2={}; x*y={}", a * a + b * b, a * b);
            let mut observed = std::collections::BTreeSet::new();
            for x in -b..=b {
                for y in -b..=b {
                    if x * x + y * y == a * a + b * b && x * y == a * b {
                        observed.insert((x.abs(), (x + y).abs(), x.abs().min(y.abs())));
                    }
                }
            }
            for (expr, i) in [("abs(x)", 0), ("abs(x+y)", 1), ("min(abs(x),abs(y))", 2)] {
                let set = observed
                    .iter()
                    .map(|&(x, y, z)| [x, y, z][i])
                    .collect::<std::collections::BTreeSet<_>>();
                let op = if set.len() == 1 { "Determine" } else { "Image" };
                let problem = format!("{op} {expr} given {givens}");
                let c = discover(&problem, DEFAULT_BUDGET)
                    .certificate
                    .ok_or("inconclusive generated observation")?;
                if values(&c)? != set.iter().map(ToString::to_string).collect::<Vec<_>>() {
                    return Err(format!("enumeration disagreed for {problem}"));
                }
                generated += 1;
            }
        }
    }
    let batch = |solve: fn(&str, usize) -> crate::goal::Discovery| {
        sample(1, || {
            Ok(inputs
                .iter()
                .map(|(q, _)| solve(q, DEFAULT_BUDGET).work)
                .sum::<usize>())
        })
    };
    Ok(
        json!({"cases":cases,"direct_found":direct,"found":found,"generated":generated,
        "direct_search":batch(discover_direct)?,"search":batch(discover)?}),
    )
}
