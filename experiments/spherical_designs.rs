//! On a sphere, the sum of squared pair distances is bounded by the
//! squared radius times the square of the number of points. Jensen
//! gives the inverse-power bound and equality forces equal distances.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (n, norm2) in [(13, 3), (15, 5), (18, 1)] {
        for k in 1..=3 {
            let input = Manifest::from_value(&json!({"version":1,"given":{"J":format!("1..{n}")},
              "unknowns":{"w":{"type":"vectors","count":n,"dimension":n-1}},
              "constraints":[{"forall":{"a":"J"},"require":format!("dot(w(a),w(a))={norm2}")},
               {"forall":{"b":"J","a":"J"},"where":"b>a","require":"0<distance2(w(a),w(b))"}],
              "goal":{"minimum":format!("sum(a in J,b in J where b>a: 1/distance2(w(b),w(a))^{k})")}
            }))?;
            let budget = Resources::with_work(1_000_000);
            let result = input.discover_with_resources(budget)?;
            let mut proof = result.certificate().ok_or("no simplex proof")?;
            let pairs = n * (n - 1) / 2;
            let expected = Rational::new(pairs.into(), 1.into())
                * Rational::new(pairs.into(), (n * n * norm2).into()).pow(k);
            let Answer::GramExtremum { value, gram } = &proof.proof.answer else {
                return Err("no Gram witness".into());
            };
            let cosine = Rational::new((-1).into(), (n - 1).into()).to_string();
            if value != &expected.to_string()
                || gram.len() != n as usize
                || gram.iter().enumerate().any(|(i, row)| {
                    row.len() != gram.len()
                        || row
                            .iter()
                            .enumerate()
                            .any(|(j, x)| x != if i == j { "1" } else { &cosine })
                })
                || !proof.verify_against(&input, Some(budget))?
            {
                return Err("simplex bound mismatch".into());
            }
            cases.push(
                json!({"proof":proof,"direct":expected.to_string(),"work":result.result.work}),
            );
            if let Answer::GramExtremum { gram, .. } = &mut proof.proof.answer {
                gram[0][1] = "0".into();
            }
            if proof.verify_against(&input, Some(budget))? {
                return Err("changed Gram entry accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
