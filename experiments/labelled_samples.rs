//! Count positions independently, observing the marks only after selection.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 2..=6 {
        let labels = [2, n, 1, 2, 1, n + 1];
        let mut total = 0;
        let mut selected = 0;
        for i in 0..labels.len() {
            for j in 0..i {
                for k in 0..j {
                    let mut row = [labels[i], labels[j], labels[k]];
                    row.sort_unstable();
                    let [p, q, r] = row;
                    if (p + q + r) % 3 == 1 && p < r {
                        total += (r - p) * q;
                        selected += 1;
                    }
                }
            }
        }
        let marks = labels.map(|x| x.to_string()).join(",");
        cases.push((format!("Six tickets have labels {marks}. Draw a uniform three-ticket subset and sort its labels p<=q<=r. Given that their sum is 1 modulo 3 and p<r, find the expected value of (r-p)q."),json!(Ratio::new(total,selected).to_string())));
        for how in ["with", "without"] {
            let mut observed = 0;
            let mut both = 0;
            for x in 0..n + 2 {
                for y in 0..n + 2 {
                    if how == "without" && x == y {
                        continue;
                    }
                    if x < n || y < n {
                        observed += 1;
                        both += i32::from(x >= n || y >= n);
                    }
                }
            }
            cases.push((format!("An urn has {n} black and two yellow balls. Two balls were drawn uniformly {how} replacement. Given that at least one is black, what is the probability that at least one is yellow?"), json!(Ratio::new(both,observed).to_string())));
        }
    }
    super::inferred_declarations::compare(cases)
}
