//! Can a solver change coordinates without losing the input domain?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Let g(z)=(z+2)^2-9. Solve g(g(w))=0 for w",Some("-2:4,10")),
    ("Solve 3u^2=7",Some("0:7/3")),
    ("Real x,y satisfy x+y=6 and xy=7. Determine x^2+y^2.",Some("22")),
    ("Determine r^4 given r^2=11 over the reals",Some("121")),
    ("Model point X; point L=0,0; point R=6,0; nonnegative s; X.y=2; distance(X,L,s); distance(X,R,s); find X.x+X.y",Some("5")),
    ("Model nonnegative r; r^2=8; find r^4",Some("64")),
    ("Count 1/u+1/v=1/4 over positive integers",Some("5")),
    ("Count a+b=8; a/b=3 over positive integers",Some("1")),
    ("Model real p,q; p+q=6; p*q=8; find trace([[p,1],[3,q]]^3)",Some("126")),
    ("Evaluate trace([[1,2],[3,4]]^2)",Some("29")),
    ("Count a*b=12 over nonnegative integers",Some("6")),
    ("Determine x+y given x+y=7",Some("7")),
    ("Determine r^4 given r^2=11",None),
    ("Model integer r; r^2=8; find r^4",None),
    ("Count 1/(a-1)=1/3 over positive integers",None),
    ("Count 1/x+1/y=1/4 over nonnegative integers",None),
    ("Solve (x^2-5)*(x^2+2)=0",None),
    ("Let h(x)=x^2. Solve h(s)=6 for u",None),
    ("Evaluate trace([[1,2,3]]^2)",None),
    ("Real x,y have x+z=1 and y=3. Find x+z.",None),
];

fn value(a: &Answer) -> Result<String> {
    match a {
        Answer::Determined { value, .. }
        | Answer::Value { value }
        | Answer::Count { count: value } => Ok(value.clone()),
        Answer::SquarePreimages {
            center, squares, ..
        } if squares.iter().all(|(_, m)| *m == 1) => Ok(format!(
            "{center}:{}",
            squares
                .iter()
                .map(|(d, _)| d.as_str())
                .collect::<Vec<_>>()
                .join(",")
        )),
        _ => Err("unexpected result type".into()),
    }
}
pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut answered = 0;
    for &(problem, expected) in CASES {
        let d = discover(problem, DEFAULT_BUDGET);
        let got = d
            .certificate
            .as_ref()
            .map(|c| value(&c.answer))
            .transpose()?;
        if got.as_deref() != expected {
            return Err(format!("unexpected result for {problem}: {d:?}"));
        }
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err(format!("failed verification for {problem}"));
            }
            answered += 1;
        }
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"reason":d.reason,"work":d.work}));
    }

    // Present only expanded coefficients. The independent control knows
    // the two distances used to generate the quartic.
    let mut generated = 0;
    for c in -3i32..=3 {
        for a in [2, 3, 5] {
            for b in [6, 7, 10] {
                let s = a + b;
                let q = format!(
                    "Solve x^4+({})*x^3+({})*x^2+({})*x+({})=0",
                    -4 * c,
                    6 * c * c - s,
                    2 * c * s - 4 * c.pow(3),
                    c.pow(4) - s * c * c + a * b
                );
                let d = discover(&q, DEFAULT_BUDGET);
                let cert = d.certificate.ok_or_else(|| format!("missed {q}"))?;
                if !cert.verify() || value(&cert.answer)? != format!("{c}:{a},{b}") {
                    return Err(format!("wrong branches for {q}"));
                }
                generated += 1;
            }
        }
    }
    let timing = sample(5, || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(json!({"cases":cases,"answered":answered,"generated":generated,"search":timing}))
}
