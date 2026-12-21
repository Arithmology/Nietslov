//! Interleave regions and rename every cell. Check small systems by
//! assigning each legal value in turn, fixing just the first row.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn direct(n: usize, pos: usize, units: &[[usize; 3]], used: &mut [u16]) -> usize {
    if pos == n * n {
        return 1;
    }
    let [a, b, c] = units[pos];
    let mut free = ((1 << n) - 1) & !(used[a] | used[b] | used[c]);
    if pos < n {
        free &= 1 << pos
    }
    let mut sum = 0;
    while free != 0 {
        let v = free & free.wrapping_neg();
        free ^= v;
        for i in [a, b, c] {
            used[i] ^= v
        }
        sum += direct(n, pos + 1, units, used);
        for i in [a, b, c] {
            used[i] ^= v
        }
    }
    sum
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (r, c) in [(2usize, 2usize), (2, 3), (3, 2)] {
        let n = r * c;
        let units = (0..n * n)
            .map(|p| {
                let (x, y) = (p / n, p % n);
                [x, n + y, 2 * n + x % c * r + y % r]
            })
            .collect::<Vec<_>>();
        let count = direct(n, 0, &units, &mut vec![0; 3 * n]) * (1..=n).product::<usize>();
        let rows = (0..3 * n)
            .rev()
            .map(|j| {
                let vars = (0..n * n)
                    .filter(|&p| units[p].contains(&j))
                    .map(|p| format!("f({})", 1 + (p * (n + 1) + n / 2) % (n * n)))
                    .collect::<Vec<_>>();
                format!("all_different({})", vars.join(","))
            })
            .collect::<Vec<_>>();
        let input = Manifest::from_value(&json!({"version":1,"given":{"J":format!("1..{}",n*n)},
            "unknowns":{"f":{"type":"function","from":"J","to":format!("1..{n}")}},
            "constraints":rows,"goal":{"count":"all"}}))?;
        let limits = Resources::with_work(20_000_000);
        let r = input.discover_with_resources(limits)?;
        let mut proof = r.certificate().ok_or("region proof missing")?;
        if !matches!(&proof.proof.answer,Answer::Count{count:v} if v==&count.to_string())
            || !proof.verify_against(&input, Some(limits))?
        {
            return Err("region count disagreement".into());
        }
        cases.push(json!({"direct":count,"proof":proof,"work":r.result.work}));
        proof.proof.answer = Answer::Count {
            count: (count + 1).to_string(),
        };
        if proof.verify_against(&input, Some(limits))? {
            return Err("changed count accepted".into());
        }
    }
    Ok(json!({"cases":cases}))
}
