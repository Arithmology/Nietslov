//! Compare ordered draws and unordered selections by enumerating the
//! original labeled positions. No inferred expression supplies a control.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 4..=6 {
        let pairs = (1..=n)
            .flat_map(|x| (x + 1..=n).map(move |y| (x, y)))
            .collect::<Vec<_>>();
        let mut count = 0;
        let mut total = 0;
        let mut settled = 0;
        let mut disjoint = 0;
        for &(x, y) in &pairs {
            total += (y - x) * (y - x);
            for z in y + 1..=n {
                if z - y != y - x && (x + y + z) % 2 == 0 {
                    count += 1;
                }
            }
            for &(u, v) in &pairs {
                if x + y == u + v {
                    settled += 1;
                    if ![u, v].contains(&x) && ![u, v].contains(&y) {
                        disjoint += 1;
                    }
                }
            }
        }
        let mean = Ratio::new(total, pairs.len() as i32);
        let probability = Ratio::new(disjoint, settled);
        cases.push((format!("Draw two numbers Q,t in order, uniformly without replacement from 1 through {n}. Given t>Q, find the expected value of (t-Q)^2."),json!(mean.to_string())));
        cases.push((format!("How many three-element subsets of {{1,...,{n}}} have an even sum and contain no three distinct members in arithmetic progression?"),json!(count.to_string())));
        cases.push((format!("Two panels independently choose uniform two-person subsets of {n} people with distinct scores 1 through {n}. The two panels have the same median score. Find the conditional probability that the panels are disjoint."),json!(probability.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
