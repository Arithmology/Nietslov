//! Do transformed observations still answer the original question?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Determine 1/u+1/v given u+v=9; u*v=14 over the reals",Some("9/14")),
    ("Determine (u^5-1/u^5)/(u-1/u) given u+1/u=4 over the reals",Some("209")),
    ("Model real x,y; 4*x^2+9*y^2=36; minimum 4*x",Some("-12")),
    ("Model real p,q,r; 2*p*q+2*q*r+2*r*p=18; p+q+r=6; minimum p*q*r",Some("0")),
    ("Let f(x)=x^2-3. Solve f(f(f(u)))=0 for u",Some("0:3,3,3")),
    ("Solve abs(t^2-6)=abs(t) over the reals",Some("1/2:25/4,-1/2:25/4")),
    ("Evaluate det([[1,2],[4,2]]^2-[[3,0],[0,3]])",Some("-18")),
    ("Model real a,b,c,d,e,f,g,h,k; det([[a,b,c],[d,e,f],[g,h,k]])=-6; trace([[a,b,c],[d,e,f],[g,h,k]]^2)=14; trace([[a,b,c],[d,e,f],[g,h,k]])=4; find trace([[a,b,c],[d,e,f],[g,h,k]]^7)",Some("2314")),
    ("Space pick u,v,w from 1..8; where u!=1 & v!=1 & w!=1 & u!=4 & v!=4 & w!=4 & u!=7 & v!=7 & w!=7; count",Some("10")),
    ("Evaluate det([[1]]^2)",Some("1")),
    ("Model real a,b; 2*a+b=7; find 4*a+2*b",Some("14")),
    ("Solve t^2=4",Some("-2:1,2:1")),
    ("Determine u/u given u^2=u over the reals",None),
    ("Determine u/(u-1) given u=1 over the reals",None),
    ("Determine 1/u given u^2=4 over the reals",None),
    ("Model real x,y; x^2-y^2=25; maximum x",None),
    ("Model positive p,q,r; 2*p*q+2*q*r+2*r*p=18; p+q+r=6; minimum p*q*r",None),
    ("Let f(x)=x^2-1. Solve f(f(f(u)))=0 for u",None),
    ("Solve abs(t^2+7)=abs(t) over the reals",None),
    ("Evaluate det([[1]]^2+[[1,0],[0,1]])",None),
    ("Model real a,b,c,d,e,f,g,h,k; det([[a,b,c],[d,e,f],[g,h,k]])=-6; trace([[a,b,c],[d,e,f],[g,h,k]]^2)=14; trace([[a,b,c],[d,e,f],[g,h,a]])=4; find trace([[a,b,c],[d,e,f],[g,h,k]]^7)",None),
];

fn value(a: &Answer) -> Result<String> {
    Ok(match a {
        Answer::Determined { value, .. }
        | Answer::Extremum { value, .. }
        | Answer::Value { value }
        | Answer::Count { count: value } => value.clone(),
        Answer::NestedPreimages {
            center, offsets, ..
        } => format!("{center}:{}", offsets.join(",")),
        Answer::QuadraticBranches { branches, .. } => branches
            .iter()
            .map(|(c, d)| format!("{c}:{d}"))
            .collect::<Vec<_>>()
            .join(","),
        Answer::Roots { roots, .. } => roots
            .iter()
            .map(|(x, n)| format!("{x}:{n}"))
            .collect::<Vec<_>>()
            .join(","),
        _ => return Err("unexpected answer".into()),
    })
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
                return Err(format!("verification failed for {problem}"));
            }
            answered += 1;
        }
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"reason":d.reason,"work":d.work}));
    }

    // Only invariants reach the solver. Diagonal matrices give a separate
    // control including repeated, negative and zero eigenvalues.
    let mut generated = 0;
    for (a, b, c) in [(-2i64, 3, 5), (0, 1, -1), (2, 2, 2), (4, 1, -3)] {
        let matrix = "[[r,s,t],[p,q,v],[x,y,z]]";
        for k in 3..=12 {
            let problem=format!("Model real r,s,t,p,q,v,x,y,z; trace({matrix})={}; trace({matrix}^2)={}; det({matrix})={}; find trace({matrix}^{k})",a+b+c,a*a+b*b+c*c,a*b*c);
            // With three equal eigenvalues the third and the fourth power
            // need up to 24,545 units of work.
            let d = discover(&problem, 2 * DEFAULT_BUDGET);
            let cert = d.certificate.ok_or_else(|| format!("missed {problem}"))?;
            if !cert.verify()
                || value(&cert.answer)? != (a.pow(k) + b.pow(k) + c.pow(k)).to_string()
            {
                return Err(format!("wrong trace for {problem}"));
            }
            generated += 1;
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
