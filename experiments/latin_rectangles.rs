//! Independent cell assignments and inclusion-exclusion controls
//! for equality exclusions in rows and columns.
use crate::{goal::Resources, Result};
use serde_json::{json, Value};

fn model(m: usize, n: usize) -> String {
    let names = (0..m * n).map(|i| format!("z{i}")).collect::<Vec<_>>();
    let mut rows = vec![];
    for i in 0..names.len() {
        for j in i + 1..names.len() {
            if i / n == j / n || i % n == j % n {
                rows.push(format!("z{i}!=z{j}"));
            }
        }
    }
    format!(
        "Space {} in 0..{}; where {}; count",
        names.join(","),
        n - 1,
        rows.join(" & ")
    )
}

// Assign cells directly without fixing any symbols. A prefix ending
// at a row boundary counts once, before trying any of its extensions.
fn visit(n: usize, i: usize, cols: &mut [usize], used: usize, counts: &mut [usize]) {
    let j = i % n;
    if j == 0 {
        counts[i / n] += 1;
        if i == n * n {
            return;
        }
    }
    for k in 0..n {
        let bit = 1 << k;
        if (cols[j] | used) & bit == 0 {
            cols[j] |= bit;
            visit(
                n,
                i + 1,
                cols,
                if j + 1 == n { 0 } else { used | bit },
                counts,
            );
            cols[j] ^= bit;
        }
    }
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let limits = Resources::with_work(10_000_000);
    for n in 3..=5 {
        let mut counts = vec![0; n + 1];
        visit(n, 0, &mut vec![0; n], 0, &mut counts);
        for (m, &count) in counts.iter().enumerate().skip(2) {
            super::check_count(&mut cases, model(m, n), count, limits)?;
        }
    }
    for n in 6..=9 {
        // The second row is a derangement relative to the first.
        let f = (1..=n).product::<usize>();
        let mut d = 0;
        for i in 0..=n {
            let term = f / (1..=i).product::<usize>();
            if i % 2 == 0 {
                d += term;
            } else {
                d -= term;
            }
        }
        super::check_count(&mut cases, model(2, n), f * d, limits)?;
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
