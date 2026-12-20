//! Compare Euclidean declarations with sharp independent constructions.
use crate::{Rational, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for d in 2u32..=6 {
        let n = d + 1;
        let m = n * d / 2;
        let fact = (1u64..=u64::from(d)).product::<u64>();
        // Side lengths two for the diameter bound, unit circumradius
        // for the other simplex controls. Normalize the reciprocal length
        // as a rational divided by a square root.
        let separation = Rational::new((2 * n).into(), d.into());
        let volume = Rational::new(n.pow(n).into(), (u64::from(d.pow(d)) * fact * fact).into());
        let num = separation.numer();
        let den = separation.denom();
        let energy = format!("{}/sqrt({})", den * m, num * den);
        cases.extend([
            (format!("{n} labeled points in {d} dimensions may coincide. No two are more than 2 units apart. Determine the maximum sum of squared distances over the {m} unordered pairs."), json!((4*m).to_string())),
            (format!("{n} distinct points on the unit sphere in {d} dimensions. Find the maximum of the smallest squared distance over all unordered pairs."),json!(separation.to_string())),
            (format!("{n} points on the unit sphere in {d} dimensions. Find the greatest squared {d}-dimensional volume of their convex hull."),json!(volume.to_string())),
            (format!("{n} distinct points on the unit sphere in {d} dimensions. Find the minimum sum of reciprocal distances over all unordered pairs."),json!(energy)),
            // An orthonormal basis, and two copies of that basis.
            (format!("{d} unit vectors in {d} dimensions sum to a vector of squared norm {d}. Determine the largest determinant of their Gram matrix."),json!("1")),
            (format!("{} real unit vectors in {d} dimensions. Minimize the sum of squared inner products over all ordered pairs, including the diagonal.",2*d),json!((4*d).to_string())),
            // The parallelogram law and Cauchy give 8, attained at a perpendicular b.
            (format!("Let a,b,c,d be unit vectors in {d} dimensions. Maximize the square of (a+b)·c+(a-b)·d."),json!("8")),
        ]);
    }
    super::inferred_declarations::compare(cases)
}
