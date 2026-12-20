//! Enumerate triangular matrices independently of the maximal-element
//! recurrence. Count their linear extensions to restore arbitrary labels.
use crate::{goal::Resources, Result};
use serde_json::{json, Value};

fn model(n: usize, total: bool) -> String {
    let names = (0..n * (n - 1))
        .map(|i| format!("z{i}"))
        .collect::<Vec<_>>();
    let arc = |i: usize, j: usize| &names[i * (n - 1) + j - usize::from(j > i)];
    let mut rows = vec![];
    for i in 0..n {
        for j in i + 1..n {
            rows.push(format!(
                "{}+{}{}1",
                arc(i, j),
                arc(j, i),
                if total { "=" } else { "<=" }
            ));
        }
    }
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            for k in 0..n {
                if k != i && k != j {
                    rows.push(format!("{}*{}<={}", arc(i, j), arc(j, k), arc(i, k)));
                }
            }
        }
    }
    format!(
        "Space {} in 0..1; where {}; count",
        names.join(","),
        rows.join(" & ")
    )
}

fn independent(n: usize) -> (usize, usize) {
    let f = (1..=n).product::<usize>();
    let mut counts = vec![0; f + 1];
    let mut below = vec![0usize; n];
    let mut paths = vec![0usize; 1 << n];
    'trial: for mut bits in 0..1usize << (n * (n - 1) / 2) {
        for j in 0..n {
            let row = bits & ((1 << j) - 1);
            bits >>= j;
            for (i, &prior) in below[..j].iter().enumerate() {
                if row >> i & 1 != 0 && prior & !row != 0 {
                    continue 'trial;
                }
            }
            below[j] = row;
        }
        paths.fill(0);
        paths[0] = 1;
        for mask in 0..paths.len() {
            let ways = paths[mask];
            if ways > 0 {
                for (i, &need) in below.iter().enumerate() {
                    if mask >> i & 1 == 0 && need & !mask == 0 {
                        paths[mask | (1 << i)] += ways;
                    }
                }
            }
        }
        counts[paths[paths.len() - 1]] += 1;
    }
    // A labeled relation occurs once per compatible permutation.
    // The total orders are exactly those with one such permutation.
    let all = counts
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, &c)| f * c / i)
        .sum();
    (all, f * counts[1])
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3..=7 {
        let (partial, total) = independent(n);
        for (exact, expected) in [(false, partial), (true, total)] {
            super::check_count(&mut cases, model(n, exact), expected, Resources::default())?;
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
