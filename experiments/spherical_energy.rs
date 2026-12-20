//! Independent regular simplices, signed axes and orthogonal simplex pairs.
use crate::{
    goal::{discover, Answer, Resources},
    Rational as Q, Result,
};
use serde_json::{json, Value};

fn question(n: usize, d: usize, r: usize, k: usize) -> String {
    let label = |i, j| format!("a{i}v{j}");
    let coords = (0..n)
        .flat_map(|i| (0..d).map(move |j| label(i, j)))
        .collect::<Vec<_>>()
        .join(",");
    let sum = |f: &dyn Fn(usize) -> String| (0..d).map(f).collect::<Vec<_>>().join("+");
    let mut vars = vec![];
    let mut facts = vec![];
    for i in 0..n {
        facts.push(format!("{r}={}", sum(&|j| format!("{}^2", label(i, j)))));
        for h in 0..i {
            let u = format!("t{h}x{i}");
            let length = sum(&|j| format!("({}-{})^2", label(h, j), label(i, j)));
            facts.push(format!("({length})*{u}^2=1"));
            vars.push(u);
        }
    }
    let target = vars
        .iter()
        .map(|u| format!("{u}^{k}"))
        .collect::<Vec<_>>()
        .join("+");
    format!(
        "Model positive {}; real {coords}; {}; minimum {target}",
        vars.join(","),
        facts.join("; ")
    )
}
pub fn study() -> Result<Value> {
    let budget = 20_000_000;
    let mut trials = vec![];
    for d in 2..=5 {
        for k in [2, 4] {
            // The centered coordinate vectors have common squared distance
            // 2r(d+1)/d. The signed axes have d antipodal pairs.
            let r = d + 1;
            let inverse = |a: usize, b: usize| Q::new(a.into(), b.into()).pow((k / 2) as i32);
            let scaled = |x: usize, v: Q| Q::from_integer(x.into()) * v;
            let simplex = scaled(d * (d + 1) / 2, inverse(d, 2 * r * (d + 1)));
            let axes = scaled(d, inverse(1, 4 * r)) + scaled(2 * d * (d - 1), inverse(1, 2 * r));
            trials.push((question(d + 1, d, r, k), simplex.to_string()));
            trials.push((question(2 * d, d, r, k), axes.to_string()));
        }
    }
    // With squared radius three, each equilateral triangle has side three.
    // Every cross-block pair is at distance sqrt(6).
    trials.push((question(5, 3, 3, 1), "1+1/sqrt(12)+6/sqrt(6)".into()));
    trials.push((question(6, 4, 3, 1), "2+9/sqrt(6)".into()));
    let mut cases = Vec::new();
    for (problem, expected) in trials {
        let r = discover(&problem, budget);
        let c = r
            .certificate
            .as_ref()
            .ok_or_else(|| format!("no certificate for {problem}"))?;
        if !matches!(&c.answer,Answer::GramExtremum{value,..} if *value==expected)
            || c.problem != problem
            || !c.verify_with_resources(Resources::with_work(r.work))?
        {
            return Err(format!("invalid energy certificate for {problem}"));
        }
        cases.push(json!({"problem":problem,"expected":expected,"result":r}));
    }
    Ok(json!({"budget":budget,"cases":cases}))
}
