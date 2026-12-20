//! Independent cardinality controls for weighted selections at different radii.
use crate::{
    goal::{discover, Answer, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

fn model(d: usize, n: usize, r: usize, c: usize) -> String {
    let names = (0..(d + 1) * n)
        .map(|i| format!("z{i}"))
        .collect::<Vec<_>>();
    let b = &names[d * n..];
    let mut rows = names[..d * n]
        .chunks(d)
        .map(|point| {
            let norm = point
                .iter()
                .map(|x| format!("{x}^2"))
                .collect::<Vec<_>>()
                .join("+");
            format!("{norm}={r}")
        })
        .collect::<Vec<_>>();
    rows.extend(b.iter().map(|x| format!("{x}^2={x}")));
    for i in 0..n {
        for j in i + 1..n {
            let dist = (0..d)
                .map(|k| format!("(z{}-z{})^2", i * d + k, j * d + k))
                .collect::<Vec<_>>()
                .join("+");
            let factor = if c == 1 {
                String::new()
            } else {
                format!("*{c}")
            };
            rows.push(format!("{dist}>={}*{}{factor}", b[i], b[j]));
        }
    }
    let goal = b
        .iter()
        .enumerate()
        .map(|(i, x)| format!("{}*{x}", i + 1))
        .collect::<Vec<_>>()
        .join("+");
    format!(
        "Model real {}; {}; maximum {goal}",
        names.join(","),
        rows.join("; ")
    )
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (d, n, r, c, k) in [
        // Contact bounds in two, three and four dimensions.
        (2, 8, 2, 2, 6),
        (3, 14, 3, 3, 12),
        (4, 25, 5, 5, 24),
        // All sites, then three orthoplexes.
        (5, 12, 4, 4, 12),
        (3, 8, 1, 2, 6),
        (4, 11, 1, 2, 8),
        (5, 12, 3, 6, 10),
        // Negative inner products, antipodes, and beyond the diameter.
        (6, 15, 2, 5, 5),
        (4, 10, 3, 7, 5),
        (3, 5, 1, 3, 3),
        (4, 7, 1, 4, 2),
        (4, 7, 1, 5, 1),
    ] {
        let problem = model(d, n, r, c);
        let expected = (n - k + 1..=n).sum::<usize>();
        let r = discover(&problem, DEFAULT_BUDGET);
        let mut certificate = r.certificate.ok_or("missing selection")?;
        if certificate.problem != problem
            || !matches!(&certificate.answer,Answer::Extremum{value,..}if *value==expected.to_string())
            || !certificate.verify_with_resources(Resources::default())?
        {
            return Err("incorrect weighted selection".into());
        }
        let short = Resources::with_work(r.work - 1);
        if certificate.verify_with_resources(short).is_ok()
            || discover(&problem, r.work - 1).certificate.is_some()
        {
            return Err("accepted interrupted selection".into());
        }
        cases.push(
            json!({"problem":problem,"expected":expected,"certificate":certificate,"work":r.work}),
        );
        if let Answer::Extremum { value, .. } = &mut certificate.answer {
            *value = (expected + 1).to_string();
        }
        if certificate
            .verify_with_resources(Resources::default())
            .unwrap_or(false)
        {
            return Err("accepted altered selection".into());
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
