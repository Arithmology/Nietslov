//! Can two attained extrema settle an observation left open by direct search?
use crate::{
    goal::{discover_direct, DEFAULT_BUDGET},
    Result,
};
use serde_json::Value;

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1..=12 {
        let v = k.to_string();
        let sum = 2 * k;
        for (body, expected) in [
            (format!("x+y={sum}; x>={k}; y>={k}"), Some(v.clone())),
            (format!("x>={k}; x<={k}; y=4"), Some(v.clone())),
            (format!("x^2+y^2={}; x>={k}", k * k), Some(v)),
            (format!("x+y={}; x>={k}; y>={k}", sum + 2), None),
            (format!("x+y={}; x>={k}; y>={k}", sum - 1), None),
        ] {
            cases.push((format!("Model real x,y; {body}; find x"), expected));
        }
    }
    let inputs = cases
        .iter()
        .map(|(p, v)| (p.as_str(), v.as_deref()))
        .collect::<Vec<_>>();
    let mut report = super::certified_reductions::check(&inputs)?;
    let mut direct = Vec::new();
    for &(p, _) in &inputs {
        let d = discover_direct(p, DEFAULT_BUDGET);
        if d.certificate.is_some() {
            return Err(format!("direct control changed for {p}"));
        }
        direct.push(d.work);
    }
    report["direct_work"] = serde_json::json!(direct);
    report["direct_search"] = super::sample(5, || {
        Ok(inputs
            .iter()
            .map(|(p, _)| discover_direct(p, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(report)
}
