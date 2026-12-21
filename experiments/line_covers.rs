//! Check covering lower bounds by independent enumeration of subsets.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn subsets(n: usize, k: usize, at: usize, visit: &[u64], need: u64) -> bool {
    if need == 0 {
        return true;
    }
    k > 0 && (at..n).any(|i| subsets(n, k - 1, i + 1, visit, need & !visit[i]))
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (h, w) in [(4usize, 5usize), (6, 4), (5, 5), (5, 6), (6, 6), (6, 7)] {
        let n = h * w;
        let mut rows = vec![];
        let mut visit = vec![];
        for i in 0..n {
            let mut mask = 0;
            let mut vars = vec![];
            for j in 0..n {
                let (x, y) = (i / w, i % w);
                let (a, b) = (j / w, j % w);
                if x == a || y == b || x + y == a + b || x + b == a + y {
                    vars.push(format!("s({})", j + 1));
                    mask |= 1u64 << j;
                }
            }
            visit.push(mask);
            rows.push(format!("{}>0", vars.join("+")));
        }
        let v = (1..=n)
            .find(|&k| subsets(n, k, 0, &visit, (1u64 << n) - 1))
            .unwrap();
        let input = Manifest::from_value(&json!({"version":1,"given":{"J":format!("1..{n}")},
            "unknowns":{"s":{"type":"function","from":"J","to":"0..1"}},
            "constraints":rows,"goal":{"minimum":"sum(i in J: s(i))"}}))?;
        let limits = Resources::with_work(20_000_000);
        let r = input.discover_with_resources(limits)?;
        let mut proof = r.certificate().ok_or("cover proof missing")?;
        if !matches!(&proof.proof.answer,Answer::Value{value} if value==&v.to_string())
            || !proof.verify_against(&input, Some(limits))?
        {
            return Err("cover bound disagreement".into());
        }
        cases.push(json!({"direct":v,"proof":proof,"work":r.result.work}));
        proof.proof.answer = Answer::Value {
            value: (v - 1).to_string(),
        };
        if proof.verify_against(&input, Some(limits))? {
            return Err("changed minimum accepted".into());
        }
    }
    Ok(json!({"cases":cases}))
}
