//! The observation is constant on an affine space. Existence also requires
//! satisfying every domain condition. Check these two obligations separately.
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES: &[(&str, Option<&str>)] = &[
    (
        "Model positive p,q; p+q=107; p>30; q>30; find p^2+2*p*q+q^2",
        Some("11449"),
    ),
    (
        "Model real x,y; 3*x+2*y=41; 5<x; x<7; find 6*x+4*y",
        Some("82"),
    ),
    (
        "Model real a,b,c; mean(a,b,c)=18; a>9; b>a; c>b; find a+b+c",
        Some("54"),
    ),
    (
        "Model real x,y,z; x+y=5; y+z=8; x>2; z<6; find z-x",
        Some("3"),
    ),
    ("Model real x,y; x+y=25; x>=12; y>=13; find x+y", Some("25")),
    (
        "Model real a,b; a+b=5; b>2; b<2.1; find (a+b)^2",
        Some("25"),
    ),
    (
        "Model natural a,b,c; a+b=51; b+c=58; a>=10; c>=39; find c-a",
        Some("7"),
    ),
    (
        "Model real a,b,c,d; a+b=12; c+d=20; 3<b; b<7; d>6; d<15; find (a+b)*(c+d)",
        Some("240"),
    ),
    (
        "Model positive a,b,c; a+c=32; b+c=55; a>b/4; a<18; find b-a",
        Some("23"),
    ),
    ("Model nonnegative x,y; x+y=9; find 2*x+2*y", Some("18")),
    ("Model real x,y; x+y=25; x>12; y>=13; find x+y", None),
    ("Model real x,y; x+y=4; x>2; y>2; find x+y", None),
    ("Model real x,y; x+y=30; x>4; y>4; find x-y", None),
    ("Model integer x,y; x+y=9; x>3; x<4; find x+y", None),
    (
        "Model real x,y; x+y=25; x>=12; y>=13; x!=12; find x+y",
        None,
    ),
    ("Model positive a,b; a+b=10; a*b=27; find a+b", None),
];

fn check(problem: &str, expected: Option<&str>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    match (&d.certificate, expected) {
        (None, None) => (),
        (Some(c), Some(want))
            if c.problem == problem
                && matches!(&c.answer, Answer::Determined{value,..} if value == want)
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
        cases.push(
            json!({"problem":problem,"expected":expected,"certificate":d.certificate,
            "reason":d.reason,"work":d.work}),
        );
    }

    // Three lower bounds cut a triangle out of a plane. Its excess above
    // their sum determines existence. At zero excess all faces must be closed.
    let mut generated = 0;
    let mut feasible = 0;
    for k in [3, 10, 91, 1000] {
        for mask in 0..8 {
            let op = |bit: i32| if mask & bit == 0 { ">=" } else { ">" };
            for excess in -1..=1 {
                let s = 3 * k + 7 + excess;
                let q = format!(
                    "Model real x,y,z; x+y+z={s}; x{}{k}; y{}{}; z{}{}; find 2*x+2*y+2*z",
                    op(1),
                    op(2),
                    k + 2,
                    op(4),
                    k + 5
                );
                let exists = excess > 0 || (excess == 0 && mask == 0);
                let reference = exists.then(|| (2 * s).to_string());
                check(&q, reference.as_deref(), false)?;
                feasible += usize::from(exists);
                generated += 1;
            }
        }
    }
    let timing = sample(10, || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(
        json!({"cases":cases,"answered":answered,"generated":generated,"feasible":feasible,"search":timing}),
    )
}
