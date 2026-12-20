//! Count labeled functions satisfying composition identities. The
//! independent controls compose functions directly on each argument.
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn model(n: usize, m: usize, tests: impl IntoIterator<Item = ([usize; 4], usize)>) -> String {
    let names = (0..m * n * n).map(|i| format!("z{i}")).collect::<Vec<_>>();
    let mut clauses = names
        .chunks(n)
        .map(|row| format!("{}=1", row.join("+")))
        .collect::<Vec<_>>();
    for ([f, g, h, k], length) in tests {
        for i in 0..length {
            for y in 0..n {
                let side = |a, b| {
                    (0..n)
                        .map(|j| format!("z{}*z{}", (a * n + i) * n + j, (b * n + j) * n + y))
                        .collect::<Vec<_>>()
                        .join("+")
                };
                clauses.push(format!("{}={}", side(f, g), side(h, k)));
            }
        }
    }
    format!(
        "Space {} in 0..1; where {}; count",
        names.join(","),
        clauses.join(" & ")
    )
}

fn check(
    cases: &mut Vec<Value>,
    problem: String,
    expected: usize,
    limits: Resources,
) -> Result<()> {
    let r = discover_with_resources(&problem, limits);
    let mut c = r.certificate.ok_or("conditional count missing")?;
    if c.problem != problem
        || !matches!(&c.answer,Answer::Count{count} if count==&expected.to_string())
        || !c.verify_with_resources(limits)?
    {
        return Err("incorrect conditional count".into());
    }
    let short = Resources {
        work: r.work - 1,
        ..limits
    };
    if c.verify_with_resources(short).is_ok()
        || discover_with_resources(&problem, short)
            .certificate
            .is_some()
    {
        return Err("interrupted proof accepted".into());
    }
    cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work,"limits":limits}));
    c.answer = Answer::Count {
        count: (expected + 1).to_string(),
    };
    if c.verify_with_resources(limits)? {
        return Err("modified count accepted".into());
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3usize..=4 {
        let maps = (0..n.pow(n as u32))
            .map(|mut x| {
                (0..n)
                    .map(|_| {
                        let v = x % n;
                        x /= n;
                        v
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let limits = Resources {
            work: 10_000_000,
            table_bytes: 65536,
            workers: None,
        };
        for rule @ [f, g, h, k] in [[0, 1, 1, 0], [0, 0, 1, 1], [0, 1, 0, 0], [0, 0, 1, 0]] {
            for length in [1, n] {
                let mut expected = 0;
                for u in &maps {
                    for v in &maps {
                        let p = [u, v];
                        if (0..length).all(|i| p[g][p[f][i]] == p[k][p[h][i]]) {
                            expected += 1
                        }
                    }
                }
                check(&mut cases, model(n, 2, [(rule, length)]), expected, limits)?;
            }
        }
    }
    // Of the four endomaps of a two-point set, the identity
    // commutes with every map. The other three commute only with
    // themselves and the identity. Count the all-identity tuple once.
    let m = 17;
    let rules = (0..m).flat_map(|i| (i + 1..m).map(move |j| ([i, j, j, i], 2)));
    check(
        &mut cases,
        model(2, m, rules),
        3 * (1 << m) - 2,
        Resources::with_work(1_000_000_000),
    )?;
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
