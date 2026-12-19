//! Does each reduction preserve the observation, its domain and attainment?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Determine 1/(a+1)^2+1/(b+1)^2+1/(c+1)^2+1/(d+1)^2 given a+b+c+d=7; a^2+b^2+c^2+d^2=15; a^3+b^3+c^3+d^3=37; a^4+b^4+c^4+d^4=99 over the reals",Some("97/144")),
    ("Determine (x*y)^3+1/(x*y)^3 given x+1/y=2; y+1/x=4 over the reals",Some("198")),
    ("Model real x,y,z; x^2+y^2+z^2=14; x*y+y*z=8; x*z=3; find x^4+y^4+z^4",Some("98")),
    ("Model poly f <=4; f(0)=1; f(1)=2; f(2)=17; f(-1)=2; f(-2)=17; find f(3)",Some("82")),
    ("Model positive a,b,c; a+b+c=9; a*b+a*c+b*c=25; minimum (a*b*c-21)^2+a+b+c",Some("9")),
    ("Solve (t^4-6*t^2+7)*(t^4-8*t^2+13)=0 over the reals",Some("0:3,2|4,3")),
    ("Model real x,y,z; x^2+2*x*y+3*y^2+z^2=13; z=2; minimum x+y+z",Some("-1")),
    ("Count 1/u+1/v+1/w=1 over positive integers",Some("10")),
    ("Count 2*i^2+3*j^2=50 over nonnegative integers",Some("2")),
    ("Model real x,y; nonnegative d; d=4; x^2+y^2=9; (x-d)^2+y^2=9; find y^2",Some("5")),
    ("Model real a,b,c,d,e,f,g,h,k; trace([[a,b,c],[d,e,f],[g,h,k]]^3)=34; trace([[a,b,c],[d,e,f],[g,h,k]])=4; trace([[a,b,c],[d,e,f],[g,h,k]]^2)=14; find trace([[a,b,c],[d,e,f],[g,h,k]]^5)",Some("274")),
    ("Determine 1/(a-1)^2+1/(b-1)^2+1/(c-1)^2+1/(d-1)^2 given a+b+c+d=7; a^2+b^2+c^2+d^2=15; a^3+b^3+c^3+d^3=37; a^4+b^4+c^4+d^4=99 over the reals",None),
    ("Determine u/(u*u) given u^2=u over the reals",None),
    ("Model real x,y,z; x^2+y^2+z^2=14; x*y+y*z=8; x*z=3; find x^3+z^3",None),
    ("Model positive a,b,c; a+b+c=3; a*b+a*c+b*c=-2; minimum (a*b*c+4)^2",None),
    ("Solve (t^4-6*t^2+7)*(t^4+8*t^2+13)=0 over the reals",None),
    ("Model real x,y; x^2+4*x*y+y^2=9; maximum x",None),
    ("Count 1/a+1/b+1/a=1/2 over positive integers",None),
    ("Count i^2+i*j=0 over nonnegative integers",None),
    ("Model real x,y; nonnegative d; d= -4; x^2+y^2=9; (x-d)^2+y^2=9; find y^2",None),
    ("Image x*y+z given 2*x^2+3*y^2+5*z^2=130; 4*x^2+6*y^2+10*z^2+x-y=260; 6*x^2+9*y^2+15*z^2+x-z=394",Some("-4,26")),
    ("Image x*y+y*z+z given x^2+2*y^2+z^2+x*y+y*z=26; x^2+2*y^2+z^2+x*y+y*z+x-y-1=26; x^2+2*y^2+z^2+x*y+y*z+x-z-2=26",Some("5,9")),
    ("Image x^2+y*z given x^3+y^2+z^2=2; x^3+y^2+z^2+x-y+1=2; x^3+y^2+z^2+x-z-1=2",Some("-1,7")),
    ("Determine x*y+z given 2*x^2+3*y^2+5*z^2=130; 2*x^2+3*y^2+5*z^2+x-y=130; 2*x^2+3*y^2+5*z^2+x-z-4=130",None),
];

fn value(a: &Answer) -> Result<String> {
    match a {
        Answer::Value { value }
        | Answer::Determined { value, .. }
        | Answer::Extremum { value, .. }
        | Answer::Count { count: value } => Ok(value.clone()),
        Answer::Image { values, .. } => Ok(values.join(",")),
        Answer::RadicalPairs { center, pairs, .. } => Ok(format!(
            "{center}:{}",
            pairs
                .iter()
                .map(|(a, d)| format!("{a},{d}"))
                .collect::<Vec<_>>()
                .join("|")
        )),
        _ => Err("unexpected answer type".into()),
    }
}

pub fn study() -> Result<Value> {
    check(CASES)
}

pub(super) fn check(inputs: &[(&str, Option<&str>)]) -> Result<Value> {
    let mut cases = Vec::new();
    let mut answered = 0;
    for &(problem, expected) in inputs {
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
    let search = sample(5, || {
        Ok(inputs
            .iter()
            .map(|(p, _)| discover(p, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(json!({"cases":cases,"answered":answered,"search":search}))
}
