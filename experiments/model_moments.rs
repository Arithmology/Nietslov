//! Recover a symmetric observation without expanding the common denominator.
use crate::{Rational, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for x in [[0i64, 1, 2, 3], [-1, 0, 1, 2], [-2, 1, 2, 4], [1, 1, 2, 3]] {
        let moment = |k| x.iter().map(|a| a.pow(k)).sum::<i64>();
        for t in 3..=8 {
            let expected = x
                .iter()
                .map(|a| Rational::new(1.into(), (a + t).pow(2).into()))
                .sum::<Rational>();
            cases.push((format!("Four real numbers a,b,c,d have sums of first, second, third and fourth powers equal to {}, {}, {} and {} respectively. Find the sum of 1/(t+{t})^2 over the four entries t, counting multiplicity.",moment(1),moment(2),moment(3),moment(4)),json!(expected.to_string())));
        }
    }
    super::inferred_declarations::compare(cases)
}
