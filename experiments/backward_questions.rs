//! Can the prover work back from a target to useful premises and bounds?
use crate::{
    goal::{discover, discover_direct, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1..=12 {
        let n = k * k;
        let circle = format!("Model real x,y; x^2+y^2={n}");
        let product = format!("x*y>={k}; x*y<={k}");
        let range = format!("Model real x,y,z; {product}; z>=-1; z<=2");
        // The circle forces x=k and y=0. In the other families xy=k
        // leaves both factors free. The endpoints of z are independent.
        cases.extend([
            ("tangent", format!("{circle}; x>={k}; find y"), Some(0)),
            (
                "indirect",
                format!("Model real x,y,z; {product}; z=x^2*y^2; find z"),
                Some(n),
            ),
            (
                "transitive",
                format!("Model real x,y,z,v; {product}; z=x^2*y^2; v=3*z+2; maximum v"),
                Some(3 * n + 2),
            ),
            ("lower", format!("{range}; minimum x^2*y^2+z"), Some(n - 1)),
            (
                "upper",
                format!("{range}; maximum 2*x^2*y^2-3*z+1"),
                Some(2 * n + 4),
            ),
            ("variable", format!("{circle}; x>={}; find y", k - 1), None),
            ("empty", format!("{circle}; x>={}; find y", k + 1), None),
            (
                "unattained",
                format!("{}; minimum x^2*y^2+z", range.replace("z>=", "z>")),
                None,
            ),
        ]);
    }
    let mut evidence = vec![];
    let (mut answered, mut direct) = (0, 0);
    for (family, p, expected) in &cases {
        let baseline = discover_direct(p, DEFAULT_BUDGET);
        let d = discover(p, DEFAULT_BUDGET);
        for c in baseline.certificate.iter().chain(&d.certificate) {
            let value = match &c.answer {
                Answer::Determined { value, .. } | Answer::Extremum { value, .. } => value,
                _ => return Err(format!("wrong answer kind for {p}")),
            };
            if c.problem != *p || !expected.is_some_and(|v| v.to_string() == *value) || !c.verify()
            {
                return Err(format!("invalid result for {p}"));
            }
        }
        direct += usize::from(baseline.certificate.is_some());
        if let Some(c) = &d.certificate {
            if !lean::verify_goal(c)? {
                return Err(format!("Lean rejected {p}"));
            }
            answered += 1;
        } else if expected.is_some() {
            return Err(format!("missed {p}"));
        }
        evidence.push(json!({"family":family,"problem":p,"expected":expected,
            "certificate":d.certificate,"work":d.work,"reason":d.reason,
            "search":d.reduction_search,"direct":baseline}));
    }
    Ok(json!({"cases":evidence,"answered":answered,"direct":direct}))
}
