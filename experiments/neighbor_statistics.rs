//! Count labeled assignments directly. These controls never inspect the
//! declarations inferred by the reader or provide a search constraint.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 1..=4 {
        let mut count = 0;
        let mut total = 0;
        for mask in 0u32..1 << (2 * n) {
            let sites = mask.count_ones();
            let top = mask >> n;
            let bottom = mask & ((1 << n) - 1);
            if top & bottom == 0 && top & (top >> 1) == 0 && bottom & (bottom >> 1) == 0 {
                count += 1;
                total += sites;
            }
        }
        let expected = Ratio::new(total, count);
        cases.push((format!("Choose a subset of a 2 by {n} array of sites uniformly among all subsets containing no horizontal or vertical nearest neighbors. Include the empty set and use open boundaries. What is the expected number of chosen sites?"),json!(expected.to_string())));
    }
    for n in 3i32..=5 {
        let mut count = 0;
        let mut same = 0;
        for k in 0..n.pow(4) {
            let [a, b, c, d] = [0, 1, 2, 3].map(|i| (k / n.pow(i)) % n);
            if a != b && b != c && c != d && d != a && (a + b + c + d) % 2 == 0 {
                count += 1;
                same += i32::from(a == c || b == d);
            }
        }
        let expected = Ratio::new(same, count);
        let labels = (0..n).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
        cases.push((format!("Choose uniformly among proper colorings with colors {labels} of a labeled quadrilateral with edges PA,RA,RE,PE. Given that the sum of the four color labels is even, what is the probability that P and R have the same color or A and E have the same color, including both?"),json!(expected.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
