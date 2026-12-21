//! An order statistics check by direct permutation enumeration.
use crate::{goal::Answer, manifest::Manifest, Rational, Result};
use serde_json::{json, Value};

fn enumerate(remaining: u32, order: &mut Vec<u32>, bounds: [usize; 2], total: &mut [u64; 2]) {
    if remaining == 0 {
        total[0] += 1;
        // Test subsequences themselves, independently of any tableau.
        for mask in 1usize..1 << order.len() {
            let mut last = None;
            let (mut up, mut down) = (true, true);
            for (i, &x) in order.iter().enumerate() {
                if mask >> i & 1 != 0 {
                    if let Some(y) = last {
                        up &= y < x;
                        down &= y > x;
                    }
                    last = Some(x);
                }
            }
            let len = mask.count_ones() as usize;
            if (up && len > bounds[0]) || (down && len > bounds[1]) {
                return;
            }
        }
        total[1] += 1;
    } else {
        let mut choices = remaining;
        while choices != 0 {
            let x = choices.trailing_zeros();
            choices &= choices - 1;
            order.push(x);
            enumerate(remaining ^ (1 << x), order, bounds, total);
            order.pop();
        }
    }
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 4..=7 {
        for [w, h] in [[2, 2], [3, 2], [2, 4]] {
            let mut total = [0; 2];
            enumerate((1 << n) - 1, &mut vec![], [w, h], &mut total);
            let direct = Rational::new(total[1].into(), total[0].into()).to_string();
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
              "domain":{"permutations":n},"probability":{"all":[{"longest_increasing_at_most":w},{"longest_decreasing_at_most":h}]}
            }}}))?;
            let reply = input.discover(100_000)?;
            let mut proof = reply.certificate().ok_or("missing probability")?;
            if !matches!(&proof.proof.answer,Answer::Value{value} if value==&direct)
                || !proof.verify_against(&input, None)?
            {
                return Err("permutation enumeration disagrees".into());
            }
            cases.push(json!({"proof":proof,"direct":direct,"work":reply.result.work}));
            proof.proof.answer = Answer::Value { value: "-1".into() };
            if proof.verify_against(&input, None)? {
                return Err("altered mass accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
