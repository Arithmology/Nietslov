//! Can the prover eliminate differently scaled ratios after a permutation?
use crate::{
    goal::{discover_with_resources, Answer, Resources, DEFAULT_BUDGET},
    Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let limits = Resources::with_work(DEFAULT_BUDGET);
    let mut cases = vec![];
    let mut answered = 0;
    for n in 3..=26 {
        for d in std::collections::BTreeSet::from([1, 2, n - 1]) {
            let mut vars = vec![];
            let mut rows = vec![];
            let mut objective = vec!["7".to_string()];
            for i in 0..n {
                let t = format!("t{}", n - i);
                let x = format!("x{i}");
                let a = 1 + i % 4;
                let b = 1 + i % 3;
                let sum = (1..=d)
                    .rev()
                    .map(|j| format!("x{}", (i + j) % n))
                    .collect::<Vec<_>>()
                    .join("+");
                rows.push(format!("{}*{x}={}*({sum})*{t}", 3 * b, a * b));
                vars.extend([t.clone(), x]);
                objective.push(format!("{a}*{t}"));
            }
            rows.reverse();
            vars.rotate_left(n);
            let p = format!(
                "Model positive {}; {}; minimum {}",
                vars.join(","),
                rows.join("; "),
                objective.join("+")
            );
            let r = discover_with_resources(&p, limits);
            // Equal coordinates give an independent exact feasible value.
            // For the excluded lengths this is not a lower bound.
            let equal = Rational::new((7 * d + 3 * n).into(), d.into()).to_string();
            let sharp = d != 2 || n <= 12 || n % 2 == 1 && n <= 23;
            if let Some(c) = &r.certificate {
                if !sharp
                    || c.problem != p
                    || !matches!(&c.answer, Answer::Extremum {value,..} if value == &equal)
                    || !c.verify_with_resources(limits)?
                {
                    return Err("invalid ratio optimum".into());
                }
                let short = discover_with_resources(&p, Resources::with_work(r.work - 1));
                if short.certificate.is_some() {
                    return Err("interrupted elimination certified an optimum".into());
                }
                answered += 1;
            } else if sharp {
                return Err("missed ratio bound".into());
            }
            cases.push(json!({"problem":p,"degree":d,"size":n,"equal":equal,
                "sharp":sharp,"certificate":r.certificate,"work":r.work,"reason":r.reason}));
        }
    }
    Ok(json!({"answered":answered,"cases":cases}))
}
