//! Compare a proved bound with an assignment that actually attains it.
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES: &[(&str, Option<&str>)] = &[
    (
        "Model positive p,q; p*q=42; p^2+q^2=85; find 3*p+3*q-70",
        Some("-31"),
    ),
    (
        "Model real x,y; (x-y)^2=16; x>=3; y<=4; x+y=10; find x-y",
        Some("4"),
    ),
    (
        "Model real x,y; (x+y)^2=49; x>=-4; y> -3; find x+y",
        Some("7"),
    ),
    ("Model real x,y; (x+y)^2=49; x>=-4; y>=-3; find x+y", None),
    (
        "Model real u,v; u>=0; v>=0; 2*u+v<=17; u+3*v<=21; maximum 4*u+3*v",
        Some("39"),
    ),
    (
        "Model real a,b; a+b=10; a*b<=16; minimum 3*a^2+3*b^2+1",
        Some("205"),
    ),
    (
        "Model real a,b; a+b=10; a*b<=40; minimum a^2+b^2",
        Some("50"),
    ),
    ("Model real x,y; x>3; y>1; minimum x+y", None),
    ("Model real x; x>=5; x<=-1; maximum x", None),
    ("Model real x; x>=-2; minimum x/3+7", Some("19/3")),
    ("Model real x; x=5; maximum x^2", Some("25")),
    ("Model integer x; x<=5/2; maximum x", Some("2")),
    ("Model real x; x>=1; maximum x", None),
    (
        "Model positive a,b,c; a*b=12; b*c=15; a*c=20; find a+b+c",
        Some("12"),
    ),
    ("Model real x,y; x>=1; y>=2; maximum 3-x-2*y", Some("-2")),
    (
        "Model real x,y; x>=1; y>=2; x+y<10; minimum 2*x+3*y",
        Some("8"),
    ),
    ("Model real x; x>1; minimum x-x", Some("0")),
    (
        "Model real x,y; x+y=9; x*y>=14; maximum x^2+y^2",
        Some("53"),
    ),
    ("Model real x,y; x+y=9; x*y>14; maximum x^2+y^2", None),
    ("Model real x,y; x>=2; y>=2; x+y<=11; x!=9; maximum x", None),
    ("Model real a,b; a+b=11; a>=3; b>2; find a+b", Some("11")),
    ("Model real x; x^2=9; x>0; find x", Some("3")),
];

fn check(problem: &str, expected: Option<&str>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    match (&d.certificate, expected) {
        (None, None) => (),
        (Some(c), Some(want))
            if c.problem == problem
                && matches!(&c.answer,Answer::Extremum{value,..}|Answer::Determined{value,..} if value==want)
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

    // These triangles have integral vertices. A linear objective attains
    // both endpoints on the integer lattice, even with a whole optimal edge.
    let mut generated = 0;
    for extent in [1, 4, 9] {
        for a in -2..=2 {
            for b in -2..=2 {
                let values =
                    (0..=extent).flat_map(|x| (0..=extent - x).map(move |y| a * x + b * y));
                for (request, v) in [("minimum", values.clone().min()), ("maximum", values.max())] {
                    let q =
                        format!("Model nonnegative x,y; x+y<={extent}; {request} ({a})*x+({b})*y");
                    check(&q, Some(&v.unwrap().to_string()), false)?;
                    generated += 1;
                }
            }
        }
    }
    let timing = sample(10, || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(json!({"cases":cases,"answered":answered,"generated":generated,"search":timing}))
}
