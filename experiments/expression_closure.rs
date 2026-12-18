//! Same scalar in four mathematical contexts, plus open expressions.
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const OPERATIONS: &[(&str, &str)] = &[
    ("2*(8-1)", "14"),
    ("2^5", "32"),
    ("22/4", "11/2"),
    ("14%", "7/50"),
    ("sum(9,3,6)", "18"),
    ("product(3,5,4)", "60"),
    ("sumsq(2,5)", "29"),
    ("mean(2,7,9)", "6"),
    ("pvar(4,8,12)", "32/3"),
    ("svar(4,8,12)", "16"),
    ("dot([4,3],[2,5])", "23"),
    ("det([[4,3],[2,5]])", "14"),
    ("trace([[4,3],[2,5]])", "9"),
    ("min(4,3,7)", "3"),
    ("max(4,3,7)", "7"),
    ("range(4,3,7)", "4"),
    ("median(4,3,7)", "4"),
    ("abs(-9)", "9"),
    ("sqrt(9/16)", "3/4"),
    ("floor(9/2)", "4"),
    ("ceil(9/2)", "5"),
    ("factorial(4)", "24"),
    ("choose(6,4)", "15"),
    ("gcd(12,9)", "3"),
    ("lcm(12,9)", "36"),
    ("mod(12,9)", "3"),
];

const MIXED: &[(&str, &str)] = &[
    (
        "Model real x; seq real a 4=x|a(i-1)+3; a(4)=17; find mean(a)",
        "25/2",
    ),
    ("Model real u; seq real s 3=u,u+2,u+4; find pvar(s)", "8/3"),
    (
        "Model real r; seq real t 4=3,r|t(i-1)+t(i-2); t(4)=13; find sum(t)",
        "29",
    ),
    (
        "Model real z; seq real d 3=5,z,8; mean(d)=7; find product(d)",
        "320",
    ),
    (
        "Model seq natural a 5=5,9,1,7,2; find median(a)+range(a)",
        "13",
    ),
    (
        "Model poly p 1; p(1)=3; p(2)=7; find det([[p(3),1],[2,4]])",
        "42",
    ),
    ("Space m,n in 1..3; probability det([[m,1],[n,1]])=0", "1/3"),
    (
        "Theory R:Rectangle; R.width=median(4,5,6); R.area=choose(7,3); find R.height",
        "7",
    ),
    ("Space x,y in 1..3; expectation pvar(x,y)", "1/3"),
    ("Theory x:real; x=3; find dot([x,4],[x,5])", "29"),
    (
        "Model real a,b; seq real t 3=a,b,4; a+b=10; find avg(t)",
        "14/3",
    ),
    ("Model seq integer v 5=2|v(i-1)+1; find gcd(v(3),v(5))", "2"),
];

fn check(problem: &str, expected: &str) -> Result<Value> {
    let d = discover(problem, DEFAULT_BUDGET);
    let cert = d
        .certificate
        .ok_or_else(|| format!("{problem}: {:?}", d.reason))?;
    let value = match &cert.answer {
        Answer::Value { value } | Answer::Determined { value, .. } => value,
        _ => return Err(format!("wrong answer kind for {problem}")),
    };
    if value != expected || cert.problem != problem || !cert.verify() || !lean::verify_goal(&cert)?
    {
        return Err(format!("failed control for {problem}"));
    }
    Ok(json!({"problem":problem,"certificate":cert,"work":d.work}))
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for template in [
        "Evaluate @",
        "Model let y=@; find y",
        "Theory y:real; y=@; find y",
        "Space d in 0..1; expectation @+d-d",
    ] {
        for (expr, expected) in OPERATIONS {
            cases.push(check(&template.replace('@', expr), expected)?);
        }
    }
    for (q, v) in MIXED {
        cases.push(check(q, v)?);
    }
    Ok(json!({"cases":cases,"operations":OPERATIONS.len(),"mixed":MIXED.len()}))
}
