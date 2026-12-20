//! Compare against independently known column lengths. Nothing about
//! the matrix shape or the candidate subspace is passed to discovery.
use crate::{
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for m in 2..=5usize {
        let n = m + 1;
        // The columns are orthogonal with lengths 5m, 5(m−1), ..., 5, 0.
        let mut t = vec![vec![0i64; n]; m];
        for (i, row) in t.iter_mut().enumerate() {
            row[i] = 5 * (m - i) as i64
        }
        for pair in t.chunks_exact_mut(2) {
            for j in 0..n {
                let (x, y) = (pair[0][j] / 5, pair[1][j] / 5);
                pair[0][j] = 3 * x - 4 * y;
                pair[1][j] = 4 * x + 3 * y;
            }
        }
        for k in 1..m {
            let name = |i, h| format!("v{i}x{h}");
            let mut vars = vec![];
            for i in 0..m + n {
                for h in 0..k {
                    vars.push(name(i, h))
                }
            }
            let mut terms = vec![];
            for (i, row) in t.iter().enumerate() {
                for (j, b) in row.iter().enumerate().rev() {
                    let dot = (0..k)
                        .map(|h| format!("{}*{}", name(m + j, h), name(i, h)))
                        .collect::<Vec<_>>()
                        .join("+");
                    terms.push(format!("({dot}-({b}))^2"))
                }
            }
            let problem = format!("Model real {}; minimum {}", vars.join(","), terms.join("+"));
            let expected = (1..=m - k)
                .map(|i| (5 * i).pow(2))
                .sum::<usize>()
                .to_string();
            let result = discover(&problem, DEFAULT_BUDGET);
            let mut c = result.certificate.ok_or("no rank bound")?;
            if c.problem != problem
                || !matches!(&c.answer,Answer::Extremum{identity:Some(BoundIdentity::RankFit{..}),value,..} if value==&expected)
                || c.verify_with_resources(Resources::with_work(result.work))
                    .is_err()
            {
                return Err("unverified rank bound".into());
            }
            cases.push(
                json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work}),
            );
            if let Answer::Extremum { value, example, .. } = &mut c.answer {
                for q in example.values_mut() {
                    *q = "0".into()
                }
                *value = t.iter().flatten().map(|q| q * q).sum::<i64>().to_string()
            }
            if c.verify() {
                return Err("accepted a suboptimal fit".into());
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
