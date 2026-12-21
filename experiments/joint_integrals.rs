//! Enumerate bridges directly. Neither determinant nor reflection is
//! used by the control.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Rational, Result,
};
use serde_json::{json, Value};

fn literal(t: usize, starts: &[i32], wall: bool) -> Rational {
    let mut ends = 0u32;
    let mut hits = 0u32;
    for bits in 0..1usize << (t * starts.len()) {
        let mut x = starts.to_vec();
        let mut ok = true;
        for s in 0..t {
            for (i, p) in x.iter_mut().enumerate() {
                *p += if bits >> (i * t + s) & 1 == 1 { 1 } else { -1 };
            }
            ok &= (!wall || x[0] > 0) && x.windows(2).all(|p| p[0] < p[1]);
        }
        if x == starts {
            ends += 1;
            hits += u32::from(ok);
        }
    }
    Rational::new(hits.into(), ends.into())
}
pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for (t, start) in [(2, vec![1, 3, 7]), (4, vec![2, 6, 8]), (6, vec![1, 5])] {
        for wall in [false, true] {
            let mut event = vec!["strictly_increasing"];
            if wall {
                event.push("positive");
            }
            let input = Manifest::from_value(&json!({"version":1,"goal":{"integral":{
              "domain":{"walks":{"start":start,"end":start,"steps":t,"increments":[-1,1]}},
              "probability":{"every_time":event}
            }}}))?;
            let expected = literal(t, &start, wall);
            let budget = Resources::default();
            let reply = input.discover_with_resources(budget)?;
            let mut proof = reply.certificate().ok_or("missing joint probability")?;
            if !matches!(&proof.proof.answer,Answer::Value{value} if value==&expected.to_string())
                || !proof.verify_against(&input, Some(budget))?
            {
                return Err("bridge enumeration disagrees".into());
            }
            cases.push(
                json!({"proof":proof,"direct":expected.to_string(),"work":reply.result.work}),
            );
            proof.proof.answer = Answer::Value {
                value: (expected + Rational::from_integer(1.into())).to_string(),
            };
            if proof.verify_against(&input, Some(budget))? {
                return Err("invalid mass accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
