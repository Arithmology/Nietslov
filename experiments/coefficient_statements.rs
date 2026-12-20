//! Geometric, exponential, harmonic and triangular systems have simple
//! independent coefficients. Compare the power series compiler to those.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 1..=7 {
        let q = |a: i64, b: i64| json!(Ratio::new(a, b).to_string());
        let fact = (1..=n).product();
        cases.push((format!("Let F be the formal power series with F(0)=0 satisfying F=t(2+F). Find the coefficient of t^{n} in F."),q(2,1)));
        cases.push((
            format!("Let G solve G'=3G with G(0)=1. Find the coefficient of x^{n} in G."),
            q(3i64.pow(n as u32), fact),
        ));
        // sin(x) + cos(x)
        cases.push((format!("Let H solve H''+H=0 with H(0)=1 and H'(0)=1. Compute the coefficient of t^{n} in H."),q(if n%4<2{1}else{-1},fact)));
        // X = exp(x), Y = 1-X.
        cases.push((format!("The local analytic solution of X'=X, Y'=-X has X(0)=1 and Y(0)=0. Find the coefficient of x^{n} in X+2Y."),q(-1,fact)));
        // The coefficient of x^n in (1-x)^(-2) counts n+1 ordered pairs.
        cases.push((
            format!(
                "Let W solve W'=1/(1-x)^2 with W(0)=1. Compute the coefficient of x^{n} in W^2."
            ),
            q(n + 1, 1),
        ));
    }
    super::inferred_declarations::compare(cases)
}
