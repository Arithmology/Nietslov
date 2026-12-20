//! Count polynomially constrained bracelets, with repeated labels allowed.
use crate::{
    goal::{discover_with_resources as solve, Answer, Resources},
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn action() -> Vec<[usize; 4]> {
    (0..4)
        .flat_map(|i| [1, 3].map(|s| std::array::from_fn(|j| (i + s * j) % 4)))
        .collect()
}

fn question(n: i64, r: i64, power: u32) -> String {
    let code = |p: [usize; 4]| {
        p.into_iter().fold("0".to_string(), |s, i| {
            format!("({s}*{n}+{})", ['h', 'j', 'k', 'l'][i])
        })
    };
    let order = action()
        .into_iter()
        .skip(1)
        .map(|p| format!("ord<={}", code(p)))
        .collect::<Vec<_>>()
        .join(" & ");
    let mut defs = String::new();
    for (name, v) in "ABCD".chars().zip("hjkl".chars()) {
        defs.push_str(&format!("let {name}={v}^{power}; "));
    }
    format!("Space h,j,k,l in 1..{n}; {defs}let s=A+C; let t=B+D; let g=A*C*(t-s)+B*D*(s-t)+{}*(A*C+B*D)-{r}*s*t+{}*(s+t)-{}; let ord={}; where {}*(A+B)>(A-B)^2+{} & g>0 & max(h,j,k,l)={n} & {order}; count",2*r,r*r,2*r.pow(3),code([0,1,2,3]),2*r,r*r)
}

// Test the two original inequalities directly on every tuple. Deduplicate
// their images as arrays, without a radix encoding or any interval cut.
fn control(n: i64, r: i64, power: u32) -> (usize, usize) {
    let mut orbits = BTreeSet::new();
    for mut id in 0..n.pow(4) {
        let v: [i64; 4] = std::array::from_fn(|_| {
            let x = id % n + 1;
            id /= n;
            x
        });
        if !v.contains(&n) {
            continue;
        }
        let [a, b, c, d] = v.map(|x| x.pow(power));
        if (a + b - r).pow(2) >= 4 * a * b {
            continue;
        }
        let u = a + c;
        let w = b + d;
        if (a * c - b * d) * (w - u) + r * (2 * (a * c + b * d) - u * w) + r * r * (u + w - 2 * r)
            <= 0
        {
            continue;
        }
        let mut key = v;
        for mut image in [v, [v[3], v[2], v[1], v[0]]] {
            for _ in 0..4 {
                image.rotate_left(1);
                key = key.min(image);
            }
        }
        orbits.insert(key);
    }
    let ties = orbits
        .iter()
        .filter(|v| v.iter().filter(|&&a| a == n).count() > 1)
        .count();
    (orbits.len(), ties)
}

pub fn study() -> Result<Value> {
    let limits = Resources::with_work(4096);
    let mut cases = Vec::new();
    for (n, r, k) in [
        (10, 1, 1),
        (12, 4, 2),
        (13, 7, 1),
        (14, 24, 2),
        (15, 89, 1),
        (16, 7, 2),
    ] {
        let problem = question(n, r, k);
        let result = solve(&problem, limits);
        let (expected, ties) = control(n, r, k);
        let proof = result.certificate.as_ref().ok_or("missing orbit count")?;
        if !matches!(&proof.answer,Answer::Count{count} if count==&expected.to_string())
            || !proof.verify_with_resources(limits)?
        {
            return Err("orbit count disagrees with enumeration".into());
        }
        let short = solve(&problem, Resources::with_work(result.work - 1));
        let small = solve(
            &problem,
            Resources {
                table_bytes: 0,
                ..limits
            },
        );
        if short.certificate.is_some()
            || (expected > 0
                && (small.certificate.is_some()
                    || small.reason.as_deref() != Some("table budget exhausted")))
            || (expected == 0
                && small.certificate.as_ref().map(|c| &c.answer) != Some(&proof.answer))
        {
            return Err("incomplete scan certified".into());
        }
        cases.push(json!({"problem":problem,"control":expected,"tied_maximum":ties,"result":result,"short":short,"small":small}));
    }
    Ok(json!({"limits":limits,"cases":cases}))
}
