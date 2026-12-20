//! How many labeled choices cover every requirement exactly once?
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn question(n: usize, edges: &[(usize, usize)], copies: usize) -> String {
    let names: Vec<_> = (0..edges.len() * copies).map(|i| format!("t{i}")).collect();
    let mut rows = vec![vec![]; n];
    for (&(a, b), group) in edges.iter().zip(names.chunks_exact(copies)) {
        for name in group {
            rows[a].push(name.as_str());
            rows[b].push(name.as_str());
        }
    }
    let facts = rows
        .iter()
        .map(|r| format!("{}=1", r.join("+")))
        .collect::<Vec<_>>()
        .join(" & ");
    format!("Space {} in 0..1; where {facts}; count", names.join(","))
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 6usize..=10 {
        let bipartite: Vec<_> = (0..2)
            .flat_map(|b| {
                (0..k).flat_map(move |i| (0..k).map(move |j| (2 * k * b + i, 2 * k * b + k + j)))
            })
            .collect();
        for copies in [4usize, 5] {
            // Independent controls. Each component pairs its two sides
            // by a bijection. On an even complete graph the first vertex
            // has n-1 mates, then the next has n-3. Odd size is impossible.
            let labels = (copies as u128).pow(k as u32);
            let one = (1..=k as u128).product::<u128>() * labels;
            let mut tests = vec![(question(4 * k, &bipartite, copies), one * one)];
            for n in [2 * k, 2 * k + 1] {
                let edges: Vec<_> = (0..n)
                    .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
                    .collect();
                let expected = if n % 2 == 1 {
                    0
                } else {
                    (1..n as u128).step_by(2).product::<u128>() * labels
                };
                tests.push((question(n, &edges, copies), expected));
            }
            for (problem, expected) in tests {
                let d = discover_with_resources(&problem, Resources::with_work(10_000_000));
                let c = d.certificate.ok_or("incomplete cover")?;
                let expected = expected.to_string();
                if c.problem != problem
                    || !matches!(&c.answer,Answer::Count{count}if count==&expected)
                    || !c.verify()
                {
                    return Err("unverified cover".into());
                }
                let peak = d
                    .resources
                    .ok_or("missing storage report")?
                    .peak_table_bytes;
                let limits = Resources::with_work(d.work);
                for short in [
                    Resources {
                        table_bytes: 0,
                        ..limits
                    },
                    Resources {
                        work: d.work - 1,
                        ..limits
                    },
                ] {
                    if discover_with_resources(&problem, short)
                        .certificate
                        .is_some()
                        || c.verify_with_resources(short).is_ok()
                    {
                        return Err("incomplete cover certified".into());
                    }
                }
                cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":d.work,"peak_table_bytes":peak}));
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
