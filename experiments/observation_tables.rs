//! Change scales and translations of observations. All expected values
//! come from explicit polynomials or from residuals orthogonal to the fit.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for a in 1i64..=7 {
        let q = |x, y| json!(Ratio::new(x, y).to_string());
        // A line through the endpoints' mean height at the midpoint
        // cannot get within less than a/2 of all three observations.
        cases.push((format!("Over all real polynomials of degree at most one, minimize the largest absolute vertical error on the three points (0,0), (1,{a}), (2,0)."), q(a,2)));
        // At the best fit the residuals are ±a/2 with alternating
        // signs. Their weighted sum and first moment both vanish.
        cases.push((format!("Fit a real linear y=b*x+c to the points (0,{a}), (1,{a}), (2,{}) using weights 1,2,1 respectively. Find the minimum weighted sum of squared vertical errors.",3*a),q(a*a,1)));
        // Half of the column sum determines p. Extrapolate one step.
        cases.push((format!("Polynomials p and q have degree at most one. For t=0,1 in order, p(t)+q(t) has values {a},{} and p(t)-q(t) has values {},{a}. Find p(2).",3*a,-a),q(4*a,1)));
        // The second iterate is a quartic. Five samples determine it.
        let f = |x: i64| x * x + a;
        let obs = (-2..=2)
            .map(|t| f(f(t)).to_string())
            .collect::<Vec<_>>()
            .join(",");
        cases.push((format!("A real quadratic h(z)=r+s*z+w*z^2 with w nonzero has second iterate h(h(z)) taking the values {obs} at z=-2,-1,0,1,2 respectively. Find h(h(3))."),q(f(f(3)),1)));
    }
    super::inferred_declarations::compare(cases)
}
