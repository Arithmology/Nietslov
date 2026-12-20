//! Compare ordered counting, symmetric data and coordinate observations
//! against position enumeration, direct evaluation and attained bounds.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 2i32..=7 {
        let t = n + 1;
        let z = n * n + 1;
        // The two coordinates are 1 and n in either order. The first
        // observations are symmetric and subtraction distinguishes the orders.
        cases.push((format!("Two real numbers a,b have sums of first and second powers equal to {t} and {z} respectively. Find the sum of (u+1)^2 over the two entries u, counting multiplicity."),json!((t*t+4).to_string())));
        cases.push((format!("Two real readings x,y have total {t} and squared norm {z}. Find the product of the squared pairwise differences."),json!(((n-1)*(n-1)).to_string())));
        cases.push((
            format!("Rational u,v satisfy u+v={t} and uv={n}. Find all possible values of u-v."),
            json!([(1 - n).to_string(), (n - 1).to_string()]),
        ));
        let mut count = 0;
        for i in 1..n + 3 {
            for j in 1..n + 3 {
                let k = n + 3 - i - j;
                count += i32::from(k > 0 && i * j * k == 2 * n);
            }
        }
        cases.push((format!("How many ordered triples of positive integers have product {} and sum {}? Repetitions are allowed.",2*n,n+3),json!(count.to_string())));
        // Coordinate axes attain the norm bounds. The plane minimum
        // occurs at the origin since the squared coordinates are nonnegative.
        cases.push((
            format!(
                "Determine the exact maximum of x^2 on the real sphere x^2+y^2+z^2={}.",
                n * n
            ),
            json!((n * n).to_string()),
        ));
        cases.push((format!("Let (r,s,t) and (u,v,w) be orthonormal vectors in real three-space. What is the greatest possible value of {n}r+{n}v?"),json!((2*n).to_string())));
        cases.push((
            format!("What is the global minimum of x^2+y^2+{n} over the real plane?"),
            json!(n.to_string()),
        ));
    }
    super::inferred_declarations::compare(cases)
}
