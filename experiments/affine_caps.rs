//! Recover independent affine spaces from the incidence of triples.
use crate::{
    goal::{discover, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn lines(n: usize) -> Vec<[usize; 3]> {
    let mut lines = vec![];
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                if (0..n.ilog(3)).all(|d| {
                    let p = 3usize.pow(d);
                    (a / p + b / p + c / p) % 3 == 0
                }) {
                    lines.push([a, b, c]);
                }
            }
        }
    }
    lines
}

fn control(n: usize, lines: &[[usize; 3]]) -> usize {
    // Independent direct scan on the smaller components. A new
    // vertex can only complete a triple with two earlier vertices.
    fn scan(end: &[Vec<u32>], mut next: usize, s: u32, best: &mut usize) {
        *best = (*best).max(s.count_ones() as usize);
        while next < end.len() && s.count_ones() as usize + end.len() - next > *best {
            if end[next].iter().all(|&m| s & m != m) {
                scan(end, next + 1, s | 1 << next, best)
            }
            next += 1;
        }
    }
    // External control for dimension four, see the study notes.
    if n == 81 {
        return 20;
    }
    let mut end = vec![vec![]; n];
    for &[a, b, c] in lines {
        end[c].push(1 << a | 1 << b)
    }
    let mut best = 0;
    scan(&end, 0, 0, &mut best);
    best
}

pub fn study() -> Result<Value> {
    let shapes: &[&[usize]] = &[
        &[3; 5],
        &[9, 3, 3],
        &[9, 9],
        &[27],
        &[27, 9],
        &[27, 27],
        &[27, 27, 9],
        &[27; 3],
        &[81],
    ];
    let mut cases = vec![];
    let inputs = [3, 9, 27, 81].map(|n| {
        let rows = lines(n);
        (n, control(n, &rows), rows)
    });
    for &parts in shapes {
        let mut tests = vec![];
        let (mut offset, mut expected) = (0, 0);
        for size in parts {
            let (_, bound, rows) = inputs.iter().find(|t| t.0 == *size).unwrap();
            expected += bound;
            for &[a, b, c] in rows {
                tests.push(format!(
                    "v{}+v{}+v{}<=2",
                    offset + a,
                    offset + b,
                    offset + c
                ));
            }
            offset += size;
        }
        for &free in if parts == [81] { &[0][..] } else { &[0, 2][..] } {
            let names = (0..offset + free)
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>();
            let problem = format!(
                "Space {} in 0..1; where {}; maximum {}",
                names.join(","),
                tests.join(" & "),
                names.join("+")
            );
            let r = discover(&problem, 1_000_000_000);
            let mut cert = r.certificate.ok_or("affine selection missing")?;
            let value = expected + free;
            let limits = Resources::with_work(r.work);
            if cert.problem != problem
                || !matches!(&cert.answer, Answer::Value{value:v} if *v==value.to_string())
                || !cert.verify_with_resources(limits)?
                || discover(&problem, 1).certificate.is_some()
            {
                return Err("invalid affine maximum".into());
            }
            cases
                .push(json!({"problem":problem,"expected":value,"certificate":cert,"work":r.work}));
            cert.answer = Answer::Value {
                value: (value + 1).to_string(),
            };
            if cert.verify_with_resources(Resources::with_work(r.work))? {
                return Err("modified maximum passed".into());
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
