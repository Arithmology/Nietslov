//! An arithmetic progression has known first and second moments.
//! Compare causal, periodic and simultaneous descriptions independently.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for a in 2i64..=8 {
        let q = |x, y| json!(Ratio::new(x, y).to_string());
        // Seven terms starting at a and increasing by two have mean
        // and median a+6, with a centered sum of squares of 112.
        let setup = format!(
            "An integer sequence starts at index 1 with {a}. For j=2 through 7, set v(j)=v(j-1)+2."
        );
        cases.push((
            format!("{setup} Find the mean of all seven terms."),
            q(a + 6, 1),
        ));
        cases.push((
            format!("{setup} Compute the sample variance of the 7 entries with denominator 6."),
            q(112, 6),
        ));
        cases.push((format!("{setup} What is the sum of squares of all 7 terms minus 7 times the square of their median?"),q(112,1)));
        cases.push((format!("A real sequence u_1,...,u_5 satisfies u_(j+1)-2u_j+u_(j-1)=0 for j=2,...,4. The boundary conditions are u_1={a} and u_5={}. Find the sum of all 5 terms.",a+8),q(5*(a+4),1)));
        // A complete rotation of the residues has mean (a-1)/2.
        cases.push((format!("An integer sequence starts with s_1=0. For k=2,...,{a} let s_k be the least nonnegative remainder of s_(k-1)+1 upon division by {a}. Find the mean of all {a} entries."),q(a-1,2)));
    }
    super::inferred_declarations::compare(cases)
}
