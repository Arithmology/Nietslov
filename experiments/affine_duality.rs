//! Extremal second moments on an integer grid with a prescribed mean.
use crate::{
    goal::{discover, Answer, Resources, DEFAULT_BUDGET},
    Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in [12, 16, 20, 24] {
        let vars = (0..n).map(|i| format!("x{i}")).collect::<Vec<_>>();
        let sum = |power| {
            (1..n)
                .map(|i: i32| format!("{}*x{i}", i.pow(power)))
                .collect::<Vec<_>>()
                .join("+")
        };
        for k in [1, n / 2, n - 2] {
            let mean = 2 * k + 1;
            let model = format!(
                "Model nonnegative {}; {}=1; let u={}; 2*u={mean}; ",
                vars.join(","),
                vars.join("+"),
                sum(1)
            );
            // i² lies above the line through k and k+1 on integer sites
            // and below the chord through 0 and n-1. Both mixtures exist.
            for (query, twice) in [
                (format!("minimum {}", sum(2)), k * k + (k + 1) * (k + 1)),
                (format!("maximum {}", sum(2)), mean * (n - 1)),
                ("find 5*u-3".into(), 5 * mean - 6),
            ] {
                let problem = format!("{model}{query}");
                let expected = Rational::new(twice.into(), 2.into()).to_string();
                let result = discover(&problem, DEFAULT_BUDGET);
                let proof = result
                    .certificate
                    .as_ref()
                    .ok_or_else(|| format!("inconclusive grid size {n} for {query}"))?;
                if !matches!(&proof.answer,Answer::Extremum{value,..}|Answer::Determined{value,..} if *value==expected)
                    || proof.problem != problem
                    || !proof.verify_with_resources(Resources::with_work(result.work))?
                {
                    return Err("unverified moment control".into());
                }
                cases.push(json!({"problem":problem,"expected":expected,"result":result}));
            }
        }
    }
    Ok(json!({"budget":DEFAULT_BUDGET,"cases":cases}))
}
