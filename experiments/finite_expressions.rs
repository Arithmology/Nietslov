//! Can exact scalar operations run on the quotient of a finite space?
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES: &[(&str, Option<&str>)] = &[
    (
        "Space draw a,b from [1,1,3,7]; expectation abs(a-b)",
        Some("10/3"),
    ),
    (
        "Space x,y in 0..3; where mod(x+y,3)=1; expectation max(x,y)",
        Some("2"),
    ),
    (
        "Space pick a,b,c from 1..8; where abs(a-b)>2 & abs(b-c)>2; count",
        Some("4"),
    ),
    ("Space x,y in 1..3; expectation median(x,y)", Some("2")),
    ("Space x,y in 1..3; probability gcd(x,y)=1", Some("7/9")),
    ("Space x in 1..3; sum 1/x", Some("11/6")),
    ("Space x in 1..4; where x>1; maximum floor(x/2)", Some("2")),
    ("Space x in [0,4,9]; sum sqrt(x)", Some("5")),
    ("Space x in 0..3; where x>0; sum 1/x", None),
    ("Space x in 0..2; where x>=0 | mod(2,x)=1; count", None),
    ("Space x in -2..2; sum mod(x,2)", None),
    ("Space x in 1..3; sum sqrt(x)", None),
    ("Space x in 0..2; where abs(x)>4; minimum x", None),
    ("Space x in 1..3; where abs(x-2)=1; find x", None),
    ("Space x in 1..4; sum x^2", Some("30")),
    ("Space a,b in 1..3; where a<b; probability b=3", Some("2/3")),
    ("Space x,y in 0..2; sum choose(x+y,2)", Some("15")),
    ("Space x,y in 0..2; sum range(x,y)", Some("8")), 
    ("Space a,b,c,d,e in 0..7; where a<b & b<c & c<d & d<e & mod(a+b+c+d+e,2)=1; sum a+2*b+3*c+4*d+5*e",Some("1908")),
    ("Space a,b in 0..5; where a>b & mod(a-b,2)=1; count",None),
];

fn check(problem: &str, expected: Option<&str>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    match (&d.certificate, expected) {
        (None, None) => (),
        (Some(c), Some(want))
            if c.problem == problem
                && matches!(&c.answer,Answer::Value{value}|Answer::Count{count:value} if value==want)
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
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"trials":d.trials,"work":d.work,"reason":d.reason}));
    }

    // Visit every original pair, without merging repeated operands.
    let mut generated = 0;
    for n in 2_i32..=8 {
        for d in 2..=6 {
            for r in 0..d {
                let mut total = 0;
                for x in 0..=n {
                    for y in 0..=n {
                        if (x + y) % d == r {
                            total += (x - y).abs();
                        }
                    }
                }
                let q = format!("Space x,y in 0..{n}; where mod(x+y,{d})={r}; sum abs(x-y)");
                check(&q, Some(&total.to_string()), false)?;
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
