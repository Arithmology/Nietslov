//! When is a rational observation attainable only at irrational inputs?
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES: &[(&str, Option<&str>)] = &[
    ("Model real x; x^2=7; find x^4", Some("49")),
    ("Model real a,b; a+b=7; a*b=11; find a^4+b^4", Some("487")),
    (
        "Model real p,q; 3*p-q=5; q^2=6; find (p-5/3)^2",
        Some("2/3"),
    ),
    ("Model real x,y,z; x+y=4; y-z=2; z^2=3; find x*y", Some("1")),
    ("Model real t; 2*t^2-3*t=1; find (4*t-3)^2", Some("17")),
    ("Model real x; x^2+2=0; find x^4", None),
    ("Model integer x; x^2=7; find x^4", None),
    ("Determine x^4 given x^2=7", None),
    ("Model real x; x^2=7; find x", None),
    ("Model real x; x^2=7; x^2=6; find x^4", None),
    ("Model real x; x^2=9; find x^4", Some("81")),
    ("Model real x,y; x+y=7; x*y=6; find x^2+y^2", Some("37")),
    ("Model real t; t^2=5; t< -4; find t^2", None),
    ("Model real x; 8*x^2=1; find x^4", Some("1/64")),
    (
        "Model real a,b; a+b=7; a*b=11; find a^8+b^8",
        Some("207887"),
    ),
    ("Model real x,y; x-2*y=5; x*y=1; find x^2+4*y^2", Some("29")),
];

fn check(problem: &str, expected: Option<&str>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    match (&d.certificate, expected) {
        (None, None) => (),
        (Some(c), Some(want))
            if c.problem == problem
                && matches!(&c.answer,Answer::Determined{value,..} if value==want)
                && c.verify()
                && (!prove || lean::verify_goal(c)?) => {}
        _ => return Err(format!("control failed for {problem}: {d:?}")),
    }
    Ok(d)
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let mut answered = 0;
    for &(problem, expected) in CASES {
        let d = check(problem, expected, true)?;
        answered += usize::from(d.certificate.is_some());
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"work":d.work,"reason":d.reason}));
    }

    // Conjugate inputs a ± sqrt(d) yield integral even powers of the
    // difference. Use this identity only to grade the returned value.
    let mut generated = 0;
    for a in 1..=5 {
        for d in [2, 3, 5, 6, 7, 10] {
            for k in 1..=3 {
                let q = format!(
                    "Model real x,y; x+y={}; x*y={}; find (x-y)^{}",
                    2 * a,
                    a * a - d,
                    2 * k
                );
                check(&q, Some(&(4_i32 * d).pow(k).to_string()), false)?;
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
