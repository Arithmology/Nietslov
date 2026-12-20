//! Generate simple coordinate and signal families with independent values.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut endpoints = Vec::new();
    for k in 1i64..=6 {
        let y = k * k;
        let v = |x: i64| json!(x.to_string());
        // Orthogonal k-scaled coordinate vectors. The four outputs are
        // 2k,-k,k,3k. For a second pair use (k,0),(1,2).
        cases.push((format!("Two real data vectors S=(a,b) and T=(c,d) have coordinate totals {k} and {k}, squared norms {y} and {y} and dot product 0. Concatenate the two entries of 2S-T with the two entries of S+3T. Find the sample variance of these four numbers, using denominator 3."),json!(Ratio::new(35*y,12).to_string())));
        cases.push((format!("A 2 by 2 real matrix has columns U=(x,0), V=(y,z). Their squared lengths are {y},5 respectively, and the squared lengths of U-V are {}. Find the square of the determinant of this matrix.",y-2*k+5),v(4*y)));
        // Loadings are (k,0), (1,2), (1,3), (2,4).
        cases.push((format!("Four measurements have planar real factor loadings A=(a,0), B=(b,c), C=(d,e), D=(f,g) with a,c positive. Their cross covariances are the corresponding dot products. The signal variance of A is {y}. In order AB, AC, AD, BC, BD, CD the cross covariances are {k},{k},{},7,10,14. Find the signal variance of B+{k}C-D, meaning its squared loading norm.",2*k),v((k-1).pow(2)+(3*k-2).pow(2))));
        // The two squared coordinates have sum k^2+1 and product k^2.
        let image = if k == 1 {
            json!(["1"])
        } else {
            json!(["1", y.to_string()])
        };
        cases.push((format!("A real signal (r,s) has aperiodic autocorrelations {},{k} at lags 0,1 respectively. Find the complete set of possible values of r^2.",y+1),image));
        // Equal differences minimize energy. In the second path all
        // interior entries are fixed at k by the three equations.
        cases.push((format!("Three real displacements x,y,z lie between endpoints 0 and {}. Here only the endpoints are fixed, with no bounds on the three interior displacements. The successive springs have stiffnesses {k},{k},{k},{k} and energy equal to stiffness times the squared displacement difference. Impose x+y+z={}. Find the least total energy.",4*k,6*k),v(4*k*y)));
        cases.push((format!("A position sequence is (0,a,b,c,0), with real interior entries. The sum of the three interior positions is {}, their first moment a+2b+3c is {}, and b={k}. Find the smallest possible maximum absolute second difference over the three consecutive triples.",3*k,6*k),v(k)));
        // For the last lag only the two endpoint coefficients contribute.
        // Equal squared magnitudes k/2 at those endpoints attain the bound.
        let statement=format!("For a real coefficient polynomial Q(t)=b_0+b_1t+...+b_3t^3 with sum of squared coefficients {k}, maximize the square of the coefficient of t^3 in the Laurent product Q(t)Q(1/t).");
        let m = Manifest::Statement {
            version: 1,
            statement: statement.clone(),
        };
        let low = m.discover(DEFAULT_BUDGET)?;
        let high = m.discover(10_000_000)?;
        let expected = Ratio::new(y, 4).to_string();
        let c = high.certificate().ok_or("missing endpoint proof")?;
        for cert in low.certificate().iter().chain([&c]) {
            let actual = match &cert.proof.answer {
                Answer::NormalizedExtremum { value, .. } | Answer::Extremum { value, .. } => value,
                _ => return Err("unexpected endpoint answer".into()),
            };
            if actual != &expected || !cert.verify_against(&m, None)? {
                return Err("invalid endpoint bound".into());
            }
        }
        endpoints.push(
            json!({"statement":statement,"expected":expected,"default":low.result,"certificate":c}),
        );
    }
    let mut result = super::inferred_declarations::compare(cases)?;
    result["endpoints"] = json!(endpoints);
    Ok(result)
}
