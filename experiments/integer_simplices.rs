//! Small diameters by exhaustive labeled enumeration and a separate
//! Cayley–Menger determinant. Compare vertex orbits with the engine.
use crate::{manifest::Manifest, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn determinant(m: &[Vec<i64>]) -> i64 {
    if m.len() == 1 {
        return m[0][0];
    }
    m[0].iter()
        .enumerate()
        .filter(|(_, v)| **v != 0)
        .map(|(i, v)| {
            let mut minor = m[1..].to_vec();
            for row in &mut minor {
                row.remove(i);
            }
            v * if i % 2 == 0 { 1 } else { -1 } * determinant(&minor)
        })
        .sum()
}

pub(super) fn count(n: i64) -> [usize; 2] {
    let mut total = 0;
    let mut classes = BTreeSet::new();
    for mut k in 0..n.pow(6) {
        let e: [i64; 6] = std::array::from_fn(|_| {
            let x = k % n + 1;
            k /= n;
            x
        });
        if !e.contains(&n) {
            continue;
        }
        let [a, b, c, d, e, f] = e;
        let w = [[0, a, b, c], [a, 0, d, e], [b, d, 0, f], [c, e, f, 0]];
        if (0..4).any(|i| {
            (0..4)
                .any(|j| (0..4).any(|k| i != j && i != k && j != k && w[i][j] >= w[i][k] + w[k][j]))
        }) {
            continue;
        }
        let mut m = vec![vec![1; 5]; 5];
        m[0][0] = 0;
        for i in 0..4 {
            for j in 0..4 {
                m[i + 1][j + 1] = w[i][j].pow(2);
            }
        }
        if determinant(&m) <= 0 {
            continue;
        }
        total += 1;
        let mut least = [n; 6];
        for i in 0..4 {
            for j in (0..4).filter(|x| *x != i) {
                for k in (0..4).filter(|x| *x != i && *x != j) {
                    let l = 6 - i - j - k;
                    least = least.min([w[i][j], w[i][k], w[i][l], w[j][k], w[j][l], w[k][l]]);
                }
            }
        }
        classes.insert(least);
    }
    [total, classes.len()]
}
pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut extended = vec![];
    let work = 20_000_000;
    let limits = || Some(crate::goal::Resources::with_work(work));
    for n in 1..=6 {
        for (labels, answer) in ["labeled", "unlabeled"].into_iter().zip(count(n)) {
            let statement=format!("Count the congruence classes of nondegenerate Euclidean tetrahedra with positive integer edge lengths and longest edge exactly {n}. Vertices are {labels} and mirror images are identified. There are no area or volume integrality conditions.");
            let expected = json!(answer.to_string());
            if n <= 4 {
                cases.push((statement, expected));
                continue;
            }
            let m = Manifest::Statement {
                version: 1,
                statement,
            };
            let short = m.discover(crate::goal::DEFAULT_BUDGET)?;
            let r = m.discover(work)?;
            let c = r.certificate().ok_or("missing count proof")?;
            for proof in short.certificate().iter().chain([&c]) {
                if json!(proof.proof.answer)["count"] != expected
                    || !proof.verify_against(&m, limits())?
                {
                    return Err("invalid simplex count".into());
                }
            }
            extended.push(json!({"expected":expected,"certificate":c,"work":r.result.work,"default_reason":short.result.reason}));
        }
    }
    let mut report = super::inferred_declarations::compare(cases)?;
    report["extended"] = json!(extended);
    // The certificate excludes every earlier box. Check the returned
    // geometry separately without using it to seed the search.
    let m=Manifest::Statement{version:1,statement:"Among Euclidean tetrahedra with positive integer edge lengths, face areas and volume, find the minimum diameter.".into()};
    let result = m.discover(work)?;
    let c = result.certificate().ok_or("missing diameter proof")?;
    if !c.verify_against(&m, limits())? || m.discover(0)?.certificate().is_some() {
        return Err("diameter replay".into());
    }
    let answer = json!(c.proof.answer);
    let read = |id: &str| {
        answer["example"][id]
            .as_str()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|&v| v > 0)
            .ok_or("expected positive integer length")
    };
    let [a, b, c1, d, e, f] = [
        read("a")?,
        read("b")?,
        read("c")?,
        read("d")?,
        read("e")?,
        read("f")?,
    ];
    for (x, y, z, area) in [
        (a, b, d, "h"),
        (a, c1, e, "j"),
        (b, c1, f, "k"),
        (d, e, f, "l"),
    ] {
        if 4 * x * x * y * y - (x * x + y * y - z * z).pow(2) != 16 * read(area)?.pow(2) {
            return Err("incorrect area".into());
        }
    }
    let mut mat = vec![vec![0, 1, 1, 1, 1]];
    for row in [[0, a, b, c1], [a, 0, d, e], [b, d, 0, f], [c1, e, f, 0]] {
        let mut v = vec![1];
        v.extend(row.map(|x| x * x));
        mat.push(v);
    }
    if determinant(&mat) != 288 * read("v")?.pow(2)
        || answer["value"] != json!([a, b, c1, d, e, f].iter().max().unwrap().to_string())
    {
        return Err("incorrect diameter or volume".into());
    }
    report["diameter"] = json!({"certificate":c,"work":result.result.work});
    Ok(report)
}
