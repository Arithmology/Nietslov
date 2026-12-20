//! Small boxes, integer powers and payments checked by enumeration.
use crate::Result;
use serde_json::{json, Value};

fn coprime(a: i32, b: i32) -> bool {
    (2..=a.min(b)).all(|k| a % k != 0 || b % k != 0)
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 2i32..=8 {
        let q = |x: i32| json!(x.to_string());
        let next = (2..).map(|t| t * t - 1).find(|&x| x > n).unwrap();
        cases.push((
            format!("Find the least integer n>{n} for which n+1 is a perfect square."),
            q(next),
        ));
        let radius = (-n..=n)
            .flat_map(|x| (-n..=n).map(move |y| (x, y)))
            .map(|(x, y)| (-n..=n).filter(|z| x * x + y * y + z * z == n * n).count())
            .sum::<usize>();
        cases.push((format!("How many ordered integer triples lie on the radius-{n} sphere centered at the origin in three dimensions, with signs distinguished?"),json!(radius.to_string())));
        // x+y <= n gives a triangle. In the second box fixing x leaves
        // y determined and x+1 possibilities for the last two entries.
        let triangle = (n + 1) * (n + 2) / 2;
        cases.push((format!("How many ordered triples (x,y,z) of integers from 0 to {n} inclusive satisfy x+y=z?"),q(triangle)));
        cases.push((format!("Count the ordered integer quadruples (x,y,z,w) in [0,{n}]^4 satisfying x+y={n}, z+w=x."),q(triangle)));
        let mut matrices = 0;
        for a in 0..=n {
            for b in 0..=n {
                for c in 0..=n {
                    for d in 0..=n {
                        let det = a * d - b * c;
                        if det > 0
                            && a + d >= 3
                            && a * a + b * b + c * c + d * d <= 18
                            && coprime(a + d, det)
                        {
                            matrices += 1
                        }
                    }
                }
            }
        }
        cases.push((format!("Consider the 2 by 2 integer matrices [[p,q],[r,s]] with entries from 0 through {n} inclusive. Among those with positive determinant, trace at least 3, and sum of squares of all four entries at most 18, how many have coprime trace and absolute determinant?"),q(matrices)));
        let paid = 12 * n;
        let mut ways = 0;
        for length in 0..=paid / 4 {
            for b in 0..=length {
                for d in 0..=length {
                    if 4 * length + b + d == paid {
                        ways += 1
                    }
                }
            }
        }
        cases.push((format!("Pay exactly {paid} units in coins of denominations 1,2,3,4. The combined number of 1 and 2 coins must equal the combined number of 3 and 4 coins. How many different denomination counts are possible?"),q(ways)));
    }
    for (power, k) in [("squares", 2), ("cubes", 3)] {
        let mut ways = std::collections::BTreeMap::new();
        for a in 1i32..=20 {
            for b in a..=20 {
                *ways.entry(a.pow(k) + b.pow(k)).or_insert(0) += 1;
            }
        }
        let (least, _) = ways
            .into_iter()
            .find(|&(x, count)| count >= 2 && x < 21i32.pow(k))
            .ok_or("incomplete search")?;
        cases.push((format!("What is the least integer representable as a sum of two positive integer {power} in at least two distinct ways? Interchanging the summands gives the same way."),json!(least.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
