//! Enumerate labeled words independently by appending the first bit for a cycle.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 4..=6 {
        for circle in [false, true] {
            let mut count = 0;
            let mut changes = 0;
            for x in 0..1 << n {
                let mut bits = (0..n).map(|p| x >> p & 1).collect::<Vec<_>>();
                if circle {
                    bits.push(bits[0]);
                }
                if bits.windows(2).any(|p| p == [0, 0]) {
                    continue;
                }
                count += 1;
                changes += bits.windows(2).filter(|p| p[0] != p[1]).count();
            }
            let (shape, draw) = if circle {
                (
                    "labeled circular ",
                    format!("Place {n} independent fair bits at labeled positions around a circle"),
                )
            } else {
                ("", format!("{n} independent fair bits"))
            };
            cases.push((
                format!("How many {shape}binary strings of length {n} have no consecutive zeros?"),
                json!(count.to_string()),
            ));
            cases.push((format!("{draw}. Condition on no consecutive zeros. Find the expected number of changes between adjacent positions."),json!(Ratio::new(changes,count).to_string())));
        }
    }
    super::inferred_declarations::compare(cases)
}
