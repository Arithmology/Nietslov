//! Can a system with cancellation still determine a finite integer domain?
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

/// The range comes from the integer search, which has native replay only.
const SQUARE: &str = "Count x^2+x*y=11 over nonnegative integers";

const CASES: &[(&str, Option<usize>)] = &[
    ("Count x*y=24 over nonnegative integers", Some(8)),
    ("Count x*y+2*x=3*y+9 over nonnegative integers", Some(1)),
    ("Count (x-3)*(y-4)= -6 over nonnegative integers", Some(6)),
    ("Count 2*x*y+5*x-3*y=11 over nonnegative integers", Some(1)),
    ("Count 5*u-3*u*v-2*v=11 over nonnegative integers", Some(0)),
    ("Count u*v=12; v*w=8 over nonnegative integers", Some(3)),
    ("Count 3*u*v=5 over nonnegative integers", Some(0)),
    ("Count u*v=0 over nonnegative integers", None),
    ("Count u*v+u+v= -1 over nonnegative integers", Some(0)),
    ("Count u*v+w=1 over nonnegative integers", None),
    (SQUARE, Some(1)),
    ("Count x*y+x*z=10 over nonnegative integers", None),
    ("Count 3*x+2*y=30 over nonnegative integers", Some(6)),
    ("Count x+y=8; x*y=12 over nonnegative integers", Some(2)),
    ("Count (x+1)*(y+1)=18 over nonnegative integers", Some(6)),
    (
        "Count (2*x+1)*(3*y+4)=45 over nonnegative integers",
        Some(0),
    ),
    ("Count x*u=13; u+w=5 over nonnegative integers", Some(1)),
];

fn check(problem: &str, expected: Option<usize>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    match (&d.certificate, expected) {
        (None, None) => (),
        (Some(c), Some(want))
            if c.problem == problem
                && matches!(&c.answer,Answer::Count{count} if *count==want.to_string())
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
        let native_only = problem == SQUARE;
        let d = check(problem, expected, !native_only)?;
        answered += usize::from(d.certificate.is_some());
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"native_only":native_only,"trials":d.trials,"work":d.work,"reason":d.reason}));
    }

    // Every nonzero integer factor of k is in [-|k|, |k|].
    // Enumerate signed divisors of k, independently of the integer index.
    let mut generated = 0;
    for a in -2..=2 {
        for b in -2..=2 {
            for k in [-7_i32, -4, -1, 1, 4, 7] {
                let count = (-k.abs()..=k.abs())
                    .filter(|&t| t != 0 && k % t == 0 && t >= a && k / t >= b)
                    .count();
                let q = format!(
                    "Count x*y+({a})*y+({b})*x={} over nonnegative integers",
                    k - a * b
                );
                check(&q, Some(count), false)?;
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
