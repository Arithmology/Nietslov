//! Can the prover certify the full range endpoints without visiting every matrix?
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    // External control only, OEIS A003432. Order n sign matrices correspond
    // to binary matrices of order n−1 after adding a border.
    let binary = [1i64, 1, 1, 2, 3, 5, 9, 32, 56, 144, 320, 1458];
    let limits = Resources::with_work(500_000_000);
    let mut cases = vec![];
    for n in 4..=11 {
        let vars = (0..n * n).map(|i| format!("a{i}")).collect::<Vec<_>>();
        let names = vars.join(",");
        let matrix = vars
            .chunks(n)
            .map(|r| format!("[{}]", r.join(",")))
            .collect::<Vec<_>>()
            .join(",");
        for (domain, op, expected) in [
            ("0..1", "maximum", binary[n]),
            ("[-1,1]", "minimum", -(binary[n - 1] << (n - 1))),
        ] {
            let p = format!("Space {names} in {domain}; {op} det([{matrix}])");
            let d = discover_with_resources(&p, limits);
            let c = d.certificate.as_ref().ok_or("missing determinant")?;
            if c.problem != p
                || !matches!(&c.answer,Answer::Extremum{value,..} if value==&expected.to_string())
                || !c.verify_with_resources(limits)?
            {
                return Err("determinant control mismatch".into());
            }
            let short = discover_with_resources(&p, Resources::with_work(d.work - 1));
            if short.certificate.is_some() {
                return Err("interrupted search certified an optimum".into());
            }
            cases.push(
                json!({"problem":p,"order":n,"expected":expected,"certificate":c,"work":d.work,
                "resources":d.resources,"interrupted":short.reason,"partial":short.partial}),
            );
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
