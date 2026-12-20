//! Count labeled cycles with independent, unpruned walks on binary words.
use crate::{goal::Resources, Result};
use serde_json::{json, Value};

fn model(d: usize, k: usize) -> String {
    let n = 1 << d;
    let names = (0..n * d).map(|i| format!("z{i}")).collect::<Vec<_>>();
    let distance = |i: usize, j: usize| {
        (0..d)
            .map(|b| format!("(z{}-z{})^2", i * d + b, j * d + b))
            .collect::<Vec<_>>()
            .join("+")
    };
    let mut rows = (0..n)
        .map(|i| format!("{}=1", distance(i, (i + 1) % n)))
        .collect::<Vec<_>>();
    for i in 0..n {
        for j in i + 2..n {
            if i != 0 || j + 1 != n {
                rows.push(format!("{}>0", distance(i, j)));
            }
        }
    }
    for i in 0..k {
        rows.push(format!("z{i}=0"));
    }
    format!(
        "Space {} in 0..1; where {}; count",
        names.join(","),
        rows.join(" & ")
    )
}

fn walks(d: usize, start: usize, i: usize, seen: &mut [bool], left: usize) -> usize {
    if left == 0 {
        return usize::from((i ^ start).is_power_of_two());
    }
    let mut total = 0;
    for b in 0..d {
        let j = i ^ (1 << b);
        if !seen[j] {
            seen[j] = true;
            total += walks(d, start, j, seen, left - 1);
            seen[j] = false;
        }
    }
    total
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for d in 2..=4 {
        let n = 1 << d;
        let mut seen = vec![false; n];
        let counts = (0..n)
            .map(|i| {
                seen[i] = true;
                let c = walks(d, i, i, &mut seen, n - 1);
                seen[i] = false;
                c
            })
            .collect::<Vec<_>>();
        for k in 0..=d {
            let expected = counts.iter().step_by(1 << k).sum();
            super::check_count(&mut cases, model(d, k), expected, Resources::default())?;
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
