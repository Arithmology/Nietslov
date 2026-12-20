//! Compare bounded Vieta descent with direct enumeration of every tuple.
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 3..=7 {
        let v: Vec<_> = (0..n).map(|i| format!("a{i}")).collect();
        let sum = v
            .iter()
            .map(|x| format!("{x}^2"))
            .collect::<Vec<_>>()
            .join("+");
        for k in 1..=n + 1 {
            let mut expected = [0; 3];
            for x in 1..=69 {
                for mut bits in 0..4u64.pow(n - 1) {
                    let mut a = vec![x];
                    for _ in 1..n {
                        a.push(1 + bits % 4);
                        bits /= 4;
                    }
                    if a.iter().map(|v| v * v).sum::<u64>()
                        == u64::from(k) * a.iter().product::<u64>()
                    {
                        expected[0] += 1;
                        expected[1] += usize::from(x > a[1]);
                        expected[2] += usize::from(a[1] != a[2]);
                    }
                }
            }
            let prefix = format!(
                "Space a0 in 1..69; {} in 1..4; where {sum}={k}*{}",
                v[1..].join(","),
                v.join("*")
            );
            for (extra, control) in ["", " & a0>a1", " & a1!=a2"].into_iter().zip(expected) {
                let problem = format!("{prefix}{extra}; count");
                let r = discover(&problem, DEFAULT_BUDGET);
                let c = r.certificate.as_ref().ok_or("missing count")?;
                if !matches!(&c.answer,Answer::Count{count} if count==&control.to_string())
                    || c.problem != problem
                    || !c.verify()
                    || discover(&problem, r.work - 1).certificate.is_some()
                {
                    return Err("unverified descent".into());
                }
                cases.push(
                    json!({"problem":problem,"expected":control,"certificate":c,"work":r.work}),
                );
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
