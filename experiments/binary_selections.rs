//! How large can a selection be when capacity bounds compete with
//! coverage requirements? Use a structural control and full enumeration.
use crate::{
    goal::{discover, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn check(cases: &mut Vec<Value>, names: &[String], tests: &[String], expected: u32) -> Result<()> {
    let problem = format!(
        "Space {} in 0..1; where {}; maximum {}",
        names.join(","),
        tests.join(" & "),
        names.join("+")
    );
    let r = discover(&problem, 1_000_000);
    let mut c = r.certificate.ok_or("selection missing")?;
    if c.problem != problem
        || !matches!(&c.answer,Answer::Value{value} if value==&expected.to_string())
        || !c.verify()
        || c.verify_with_resources(Resources::with_work(r.work - 1))
            .is_ok()
        || discover(&problem, r.work - 1).certificate.is_some()
    {
        return Err("selection failed verification".into());
    }
    cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work}));
    c.answer = Answer::Value {
        value: (expected + 1).to_string(),
    };
    if c.verify() {
        return Err("altered selection accepted".into());
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    // Pairwise intersecting edges either share a vertex or form a
    // triangle. Removing one requirement allows the entire star there.
    for n in 6..=13 {
        let edges: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| [u, v]))
            .collect();
        let names = (0..edges.len())
            .map(|i| format!("e{i}"))
            .collect::<Vec<_>>();
        let mut tests = vec![];
        for (i, p) in edges.iter().enumerate() {
            for (j, q) in edges.iter().enumerate().skip(i + 1) {
                if p.iter().all(|v| !q.contains(v)) {
                    tests.push(format!("e{i}+e{j}<=1"));
                }
            }
        }
        for v in 0..n {
            let away = edges
                .iter()
                .enumerate()
                .filter(|(_, e)| !e.contains(&v))
                .map(|(i, _)| names[i].as_str())
                .collect::<Vec<_>>()
                .join("+");
            tests.push(format!("{away}>=1"));
        }
        check(&mut cases, &names, &tests, 3)?;
        tests.pop();
        check(&mut cases, &names, &tests, n - 1)?;
    }
    for (a, b) in [(3, 5), (4, 4), (4, 5), (5, 4)] {
        let names = (0..a * b).map(|i| format!("x{i}")).collect::<Vec<_>>();
        let mut tests = vec![];
        for i in 0..a {
            for j in i + 1..a {
                let products = (0..b)
                    .map(|k| format!("x{}*x{}", i * b + k, j * b + k))
                    .collect::<Vec<_>>()
                    .join("+");
                tests.push(format!("{products}<=1"));
            }
        }
        // Check every binary table directly, using row intersections.
        let mut best = [0; 4];
        for x in 0u32..1 << (a * b) {
            let row = |i: usize| (x >> (i * b)) & ((1 << b) - 1);
            if (0..a).any(|i| (i + 1..a).any(|j| (row(i) & row(j)).count_ones() > 1)) {
                continue;
            }
            best[0] = best[0].max(x.count_ones());
            for (j, m) in best[1..].iter_mut().enumerate() {
                if (row(0) ^ row(1)) & (1 << j) != 0 {
                    *m = (*m).max(x.count_ones())
                }
            }
        }
        check(&mut cases, &names, &tests, best[0])?;
        for (j, &expected) in best[1..].iter().enumerate() {
            let pair = format!("x{j}+x{}", j + b);
            tests.extend([format!("{pair}>=1"), format!("{pair}<=1")]);
            check(&mut cases, &names, &tests, expected)?;
            tests.truncate(tests.len() - 2);
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
