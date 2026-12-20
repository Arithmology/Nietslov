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
    let work = 20_000_000;
    let limits = || Some(crate::goal::Resources::with_work(work));
    let mut report =
        super::declarations::compare(include_str!("declarations/integer-simplices.jsonl"))?;
    for (row, answer) in report["cases"]
        .as_array()
        .unwrap()
        .iter()
        .zip((1..=6).flat_map(count))
    {
        if row["expected"]
            .as_str()
            .and_then(|s| s.parse::<usize>().ok())
            != Some(answer)
        {
            return Err("independent count mismatch".into());
        }
    }
    let m = Manifest::from_value(
        &json!({"version":1,"unknowns":{"a":"positive_integer","b":"positive_integer","c":"positive_integer","d":"positive_integer","e":"positive_integer","f":"positive_integer","h":"positive_integer","j":"positive_integer","k":"positive_integer","l":"positive_integer","v":"positive_integer","t":"natural"},"constraints":["(a+b+d)*(a+b-d)*(a+d-b)*(b+d-a)=16*h^2","(a+c+e)*(a+c-e)*(a+e-c)*(c+e-a)=16*j^2","(b+c+f)*(b+c-f)*(b+f-c)*(c+f-b)=16*k^2","(d+e+f)*(d+e-f)*(d+f-e)*(e+f-d)=16*l^2","8*a^2*b^2*c^2+2*(a^2+b^2-d^2)*(a^2+c^2-e^2)*(b^2+c^2-f^2)-2*a^2*(b^2+c^2-f^2)^2-2*b^2*(a^2+c^2-e^2)^2-2*c^2*(a^2+b^2-d^2)^2=288*v^2","a<=t","b<=t","c<=t","d<=t","e<=t","f<=t"],"goal":{"minimum":"t"}}),
    )?;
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
