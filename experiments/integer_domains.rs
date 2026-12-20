//! Infer finite integer supports. Compare with direct enumeration.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3..=8 {
        let mut count = 0;
        let mut low = i32::MAX;
        let mut total = 0;
        let mut odd = 0;
        for a in -3..=n {
            for b in -3..=n {
                if (a + b) % 2 != 0 {
                    total += a.max(b);
                    odd += 1;
                }
                for c in -3..=n {
                    if a < b && b <= c && a + c != b {
                        count += 1;
                    }
                    if a + b >= c {
                        low = low.min(a - 2 * b + c);
                    }
                }
            }
        }
        cases.push((
            format!("Count the ordered integer triples -3<=a<b<=c<={n} satisfying a+c!=b."),
            json!(count.to_string()),
        ));
        cases.push((format!("Integers p,q,r each between -3 and {n} inclusive satisfy p+q>=r. Find the least possible value of p-2q+r."),json!(low.to_string())));
        cases.push((format!("Draw two integers uniformly with replacement from -3 through {n}. Given that their sum is odd, what is the expected maximum?"),json!(Ratio::new(total,odd).to_string())));
    }
    super::inferred_declarations::compare(cases)
}
