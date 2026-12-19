//! Independent finite controls. The engine receives no proposed ceiling,
//! table, coordinate order, witness or expected value.
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

const CYCLE:&str="Model natural a,b,c,d,p,q,r,s,t; a>0; b>0; c>0; d>0; a^2+b^2=p^2; b^2+c^2=q^2; c^2+d^2=r^2; d^2+a^2=s^2; a<=t; b<=t; c<=t; d<=t; minimum t";
const SUM: &str = "Model natural u,v,w,t; u>0; v>0; w>0; u^2+2*v^2+3*w^2=t^2; minimum t";
const BITS: &str = "Space a,b,c,d,e,f,g,h,j in 0..1; where a+b!=c+d & a+b!=e+f & c+d!=e+f; count";
const MATRIX: &str = "Space a,b,c,d,e,f,g,h,j in 0..1; maximum det([[a,b,c],[d,e,f],[g,h,j]])";

pub fn study() -> Result<Value> {
    let square = |x: usize, y: usize| (0..=x + y).any(|s| s * s == x * x + y * y);
    let mut cycle = usize::MAX;
    let mut weighted = usize::MAX;
    for a in 1..=8 {
        for b in 1..=8 {
            for c in 1..=8 {
                for d in 1..=8 {
                    if square(a, b) && square(b, c) && square(c, d) && square(d, a) {
                        cycle = cycle.min(a.max(b).max(c).max(d));
                    }
                    if a * a + 2 * b * b + 3 * c * c == d * d {
                        weighted = weighted.min(d);
                    }
                }
            }
        }
    }
    let mut count = 0;
    let mut det = 0;
    for k in 0..512 {
        let [a, b, c, d, e, f, g, h, j] = std::array::from_fn(|i| (k >> i) & 1i32);
        if a + b != c + d && a + b != e + f && c + d != e + f {
            count += 1;
        }
        det = det.max(a * e * j + b * f * g + c * d * h - c * e * g - b * d * j - a * f * h);
    }
    let mut cases = vec![];
    for (problem, control) in [
        (CYCLE, cycle),
        (SUM, weighted),
        (BITS, count),
        (MATRIX, det as usize),
    ] {
        let d = discover(problem, DEFAULT_BUDGET);
        let c = d.certificate.as_ref().ok_or("missing factored result")?;
        let value = match &c.answer {
            Answer::Count { count } => count,
            Answer::Extremum { value, .. } | Answer::Value { value } => value,
            _ => return Err("unexpected result".into()),
        };
        if *value != control.to_string() || !c.verify() {
            return Err("independent control disagrees".into());
        }
        cases.push(json!({"control":control,"result":d}));
    }
    let incomplete = discover(CYCLE, 1);
    if incomplete.certificate.is_some() || incomplete.reason.as_deref() != Some("budget exhausted")
    {
        return Err("incomplete search accepted".into());
    }
    // A product of k decimal axes has exactly 10^k tuples. Deliberate
    // overflow on the first tuple distinguishes admission from rejection
    // without requiring a multi-billion-step experiment.
    let mut budgets = vec![];
    for k in 7..=11 {
        let Some(n) = 10usize.checked_pow(k) else {
            break;
        };
        let names = (0..k)
            .map(|i| format!("x{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let problem = format!("Space {names} in 1..10; y,z in [1]; maximum (100+x0)^32");
        let below = discover(&problem, n - 1);
        let at = discover(&problem, n);
        if below.certificate.is_some()
            || at.certificate.is_some()
            || below.reason.as_deref() != Some("finite product exceeds budget")
            || at.reason.as_deref() != Some("integer evaluation limit")
            || below.work != 0
            || at.work != 1
        {
            return Err(format!("wrong admission threshold at {n}"));
        }
        budgets.push(json!({"problem":problem,"budget":n,"one_less":below,"at_limit":at}));
    }
    Ok(json!({"cases":cases,"incomplete":incomplete,"budgets":budgets}))
}
