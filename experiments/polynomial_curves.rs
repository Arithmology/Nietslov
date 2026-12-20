//! Compare directional derivatives, simple eigenvalues and orbit periods.
use crate::{goal::DEFAULT_BUDGET, manifest::Manifest, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let mut quadratic = vec![];
    for k in 1i64..=6 {
        let v = |x: i64| json!(x.to_string());
        let m = k * k;
        // A reflection exchanges a and k-a. For the cubic curve the
        // repeated point has parameters ±k, velocities (±2k,2k²).
        cases.push((format!("For the function g(w)={k}-w, take a real orbit of exact period two. Write a,b for its two consecutive points. Find a+b."),v(k)));
        cases.push((format!("The plane curve p(w)=(w^2, w^3-{m}w) meets itself at two distinct real parameters a,b. Find the square of the determinant of its two velocity vectors p'(a), p'(b)."),v(64*m*m*m)));
        // A circle of radius 5k with perpendicular tangents.
        cases.push((format!("A conic H(s,t)=a*s^2+b*s*t+c*t^2+d*s+e*t-{}=0 passes through [({},0), ({},{}), ({},0), (0,{}), (0,{})]. Its tangents at the first and last points meet at (u,v). Determine u+2v.",25*m,5*k,3*k,4*k,-5*k,-5*k,5*k),v(15*k)));
        // The lower eigenvalue is (5-sqrt(1+4k²t²))/2.
        cases.push((format!("Consider the eigenvalue branch P(t) through 2 of the symmetric matrix [[2,{k}t],[{k}t,3]]. Write P(t)=sum c_i t^i near 0. Compute c_4+c_2+c_0."),v(m*m-m+2)));
        // A distinct two-cycle of w²-k has sum -1 and product 1-k.
        // Keep inconclusive searches separate from successful proofs.
        let statement=format!("For the function g(w)=w^2-{k}, take a real orbit of exact period two. Write a,b for its two consecutive points. Find the maximum of (a-b)^2.");
        let input = Manifest::Statement {
            version: 1,
            statement: statement.clone(),
        };
        let r = input.discover(DEFAULT_BUDGET)?;
        let expected = v(4 * k - 3);
        if r.inferred.is_none() {
            return Err("missing orbit declaration".into());
        }
        let proof = r.certificate();
        if let Some(c) = &proof {
            if json!(c.proof.answer)["value"] != expected || !c.verify_against(&input, None)? {
                return Err("invalid orbit bound".into());
            }
        }
        quadratic.push(json!({"statement":statement,"expected":expected,"certificate":proof,"reason":r.result.reason,"work":r.result.work}));
    }
    let mut report = super::inferred_declarations::compare(cases)?;
    report["quadratic"] = json!(quadratic);
    Ok(report)
}
