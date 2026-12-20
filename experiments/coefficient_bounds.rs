//! Can a convolution determine a sharp bound on one column of coefficients?
use crate::{
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

fn multiply(slopes: &[usize]) -> Vec<usize> {
    let mut p = vec![1];
    for b in slopes {
        p.push(0);
        for j in (1..p.len()).rev() {
            p[j] += p[j - 1] * b
        }
    }
    p
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for d in [4usize, 5, 6, 8] {
        let slopes: Vec<_> = (0..d).map(|i| 1 + i % 3).collect();
        let norm = multiply(&slopes.iter().map(|b| b * b).collect::<Vec<_>>());
        // Direct expansion of a complex product supplies a feasible
        // lower bound. Only the engine supplies the matching inequality.
        let lower = multiply(&slopes);
        let name = |a: usize, j: usize| format!("c{a}t{j}");
        let mut names = vec![];
        for j in 0..=d {
            for a in 0..3 {
                names.push(name(a, j))
            }
        }
        let mut facts = vec![format!("Model real {}", names.join(","))];
        for t in (0..=2 * d).rev() {
            let mut terms = vec![];
            for j in t.saturating_sub(d)..=t.min(d) {
                for a in 0..3 {
                    terms.push(format!("{}*{}", name(a, j), name(a, t - j)))
                }
            }
            let rhs = if t % 2 == 0 { norm[t / 2] } else { 0 };
            facts.push(format!("{}={rhs}", terms.join("+")));
        }
        for j in [1, d / 2, d - 1] {
            let target: Vec<_> = (0..3).map(|a| format!("{}^2", name(a, j))).collect();
            let problem = format!("{}; maximum {}", facts.join("; "), target.join("+"));
            let expected = lower[j].pow(2).to_string();
            let result = discover(&problem, DEFAULT_BUDGET);
            let mut c = result.certificate.ok_or("no coefficient bound")?;
            if c.problem != problem
                || !matches!(&c.answer,Answer::Extremum{identity:Some(BoundIdentity::Hankel),value,..} if value==&expected)
                || c.verify_with_resources(Resources::with_work(result.work))
                    .is_err()
            {
                return Err("unverified coefficient bound".into());
            }
            cases.push(
                json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work}),
            );
            if let Answer::Extremum { weights, .. } = &mut c.answer {
                weights.clear();
            }
            if c.verify() {
                return Err("accepted a missing upper bound".into());
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
