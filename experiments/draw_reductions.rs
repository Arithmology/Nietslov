//! Can the kernel check a reduction before the remaining count is known?
use crate::{goal::draw_reduction, Result};
use serde_json::{json, Value};

pub(super) fn square(n: usize) -> String {
    let point = |i| format!("x{}{}", i / n, i % n);
    let variables = (0..n * n).map(point).collect::<Vec<_>>().join(",");
    let sum = |step, start| {
        (0..n)
            .map(|i| point(start + i * step))
            .collect::<Vec<_>>()
            .join("+")
    };
    let other = (1..n)
        .map(|i| sum(1, i * n))
        .chain((0..n).map(|i| sum(n, i)))
        .chain([sum(n + 1, 0), sum(n - 1, n - 1)])
        .map(|s| format!("{s}=w"))
        .collect::<Vec<_>>()
        .join(" & ");
    format!(
        "Space draw {variables} from 1..{}; let w={}; where {other}; count",
        n * n,
        sum(1, 0)
    )
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (problem, expected) in [
        ("Space draw a,b,c,d,e,f,g,h,j from [-1,-1,-1,0,0,0,1,1,1]; let t=a+b+c; where t=d+e+f & t=g+h+j; count".to_string(), (0,28,6)),
        (square(3), (15,8,8)),
        (square(4), (34,86,32)),
        (square(5), (65,1394,32)),
    ] {
        let r = draw_reduction(&problem)?;
        if (r.total, r.candidates, r.multiplicity) != expected || !r.verify()? {
            return Err(format!("unexpected draw reduction for {problem}"));
        }
        cases.push(json!({"reduction":r, "reduction_verified":true}));
    }
    Ok(json!({"cases":cases}))
}
