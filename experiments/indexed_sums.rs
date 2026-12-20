//! Compare indexed extrema with exact independent controls across sizes.
use crate::{goal::DEFAULT_BUDGET, manifest::Manifest, Rational, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut limits = Vec::new();
    let fraction = |a: i64, b: i64| json!(Rational::new(a.into(), b.into()).to_string());
    for k in 1i64..=6 {
        let n = k + 5;
        let l = n - 1;
        let m = (n / 2) * (n - n / 2);
        // Extremal support is a single edge of a triangle-free cycle.
        // For fixed pair energy the sharp fourth moment is attained by
        // two levels with multiplicities floor(n/2) and ceil(n/2).
        for (s,x) in [
            (format!("{n} nonnegative reals y_0,...,y_{l} sum to 1. With indices modulo {n}, determine the maximum of the sum over i=0,...,{l} of y_i times y_(i+1)."),fraction(1,4)),
            (format!("{n} real numbers z_0,...,z_{l} satisfy sum_{{i<j}}(z_i-z_j)^2={}. Find the minimum of sum_{{i<j}}(z_i-z_j)^4.",m*k),fraction(m*k*k,1))
        ]{
            if n<=8{cases.push((s,x));continue;}
            let input=Manifest::Statement{version:1,statement:s.clone()};
            let r=input.discover(DEFAULT_BUDGET)?;
            let proof=r.certificate();
            if r.inferred.is_none(){return Err("indexed sum was not recovered".into());}
            if let Some(c)=&proof{
                if json!(c.proof.answer)["value"]!=x || !c.verify_against(&input,None)?{return Err("incorrect sum bound".into());}
            }
            limits.push(json!({"statement":s,"expected":x,"certificate":proof,"reason":r.result.reason,"work":r.result.work}));
        }
        // Shapiro's inequality in this range, a regular hexagon and
        // the permanent of the constant matrix with row mass k.
        cases.push((format!("For {n} positive reals w_0,...,w_{l}, determine the minimum of sum_{{i=0}}^{{{l}}} w_i/(w_(i+1)+w_(i+2)), with indices modulo {n}."),fraction(n,2)));
        cases.push((format!("From {n} labeled sites on the unit sphere in two-dimensional Euclidean space, where the sites may be chosen freely and inactive sites may coincide, how many can be active if every two active sites have distance at least one?"),fraction(6,1)));
        cases.push((format!("Among nonnegative real 3 by 3 matrices T in which every row and column sums to {k}, determine the minimum of the permanent of T."),fraction(2*k*k*k,9)));
    }
    let mut report = super::inferred_declarations::compare(cases)?;
    report["larger_sums"] = json!(limits);
    Ok(report)
}
