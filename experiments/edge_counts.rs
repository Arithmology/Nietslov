//! Count connected selections by two simultaneous statistics. The
//! independent control decodes labelled trees from their Prüfer words.
use crate::{
    goal::{discover, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn histogram(n: usize) -> Vec<Vec<usize>> {
    let mut counts = vec![vec![0; n]; n];
    for mut word in 0..n.pow(n as u32 - 2) {
        let mut degree = vec![1; n];
        let mut sequence = vec![];
        for _ in 2..n {
            let v = word % n;
            word /= n;
            degree[v] += 1;
            sequence.push(v);
        }
        let first = degree[0];
        let mut crossing = 0;
        for v in sequence {
            let u = degree.iter().position(|&x| x == 1).unwrap();
            crossing += (u + v) % 2;
            degree[u] -= 1;
            degree[v] -= 1;
        }
        let sum: usize = degree.iter().enumerate().map(|(i, d)| i * d).sum();
        counts[crossing + sum % 2][first] += 1;
    }
    counts
}

fn check(cases: &mut Vec<Value>, problem: String, expected: usize) -> Result<()> {
    let r = discover(&problem, 2_000_000);
    let mut c = r.certificate.ok_or("tree count missing")?;
    if !matches!(&c.answer, Answer::Count{count} if count==&expected.to_string())
        || c.problem != problem
        || !c.verify()
        || c.verify_with_resources(Resources::with_work(r.work - 1))
            .is_ok()
        || discover(&problem, r.work - 1).certificate.is_some()
    {
        return Err("tree count failed verification".into());
    }
    cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work}));
    c.answer = Answer::Count {
        count: (expected + 1).to_string(),
    };
    if c.verify() {
        return Err("altered tree count accepted".into());
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 5usize..=8 {
        let edges: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        let names = |keep: &dyn Fn(usize, usize) -> bool| {
            edges
                .iter()
                .enumerate()
                .filter(|(_, &(u, v))| keep(u, v))
                .map(|(i, _)| format!("e{i}"))
                .collect::<Vec<_>>()
        };
        let all = names(&|_, _| true);
        let mut facts = vec![format!("{}={}", all.join("+"), n - 1)];
        for mask in 1usize..1 << (n - 1) {
            let cut = names(&|u, v| (mask >> u ^ mask >> v) & 1 == 1);
            facts.push(format!("{}>0", cut.join("+")));
        }
        let odd = names(&|u, v| (u + v) % 2 == 1).join("+");
        let first = names(&|u, _| u == 0).join("+");
        let common = format!(
            "Space {} in 0..1; where {}",
            all.join(","),
            facts.join(" & ")
        );
        for (k, row) in histogram(n).into_iter().enumerate().skip(1) {
            for (j, &expected) in row.iter().enumerate().take(3).skip(1) {
                let problem = format!("{common} & {odd}={k} & {first}={j}; count");
                check(&mut cases, problem, expected)?;
            }
        }
    }
    // Check all colorings of K6 directly. Any larger graph contains K6.
    for n in 6usize..=9 {
        let edges: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        let labels = (0..edges.len())
            .map(|i| format!("x{i}"))
            .collect::<Vec<_>>();
        let mut triangles = vec![];
        let mut facts = vec![];
        for &(u, v) in &edges {
            for w in v + 1..n {
                let indices =
                    [(u, v), (u, w), (v, w)].map(|e| edges.iter().position(|&a| a == e).unwrap());
                let sum = indices.map(|i| labels[i].as_str()).join("+");
                facts.extend([format!("{sum}<3"), format!("{sum}>0")]);
                triangles.push(indices.iter().fold(0u64, |m, &k| m | 1 << k));
            }
        }
        if n == 6
            && (0u64..1 << edges.len()).any(|s| triangles.iter().all(|&m| s & m != 0 && s & m != m))
        {
            return Err("coloring control failed".into());
        }
        let problem = format!(
            "Space {} in 0..1; where {}; count",
            labels.join(","),
            facts.join(" & ")
        );
        check(&mut cases, problem, 0)?;
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
