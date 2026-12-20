//! Compare typed declarations and explicit coordinate
//! requests. Exhaustive enumeration is a control only.
use crate::{
    goal::{self, Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3..=8usize {
        for gap in 1..=2 {
            let declaration = json!({"version":1,"given":{"N":n,"gap":gap,"I":"1..N"},
                "unknowns":{"b":{"type":"function","from":"I","to":"0..1"}},
                "constraints":[{"forall":{"j":"I"},"where":"j+gap<=N","require":"b(j)+b(j+gap)<=1"}],
                "goal":{"count":"b"}});
            let m = Manifest::from_value(&declaration)?;
            let d = m.discover(DEFAULT_BUDGET)?;
            let vars = (0..n)
                .map(|i| format!("x{i}"))
                .collect::<Vec<_>>()
                .join(",");
            let tests = (gap..n)
                .map(|i| format!("x{}+x{i}<=1", i - gap))
                .collect::<Vec<_>>()
                .join(" & ");
            let explicit = format!("Space {vars} in 0..1; where {tests}; count");
            let previous = goal::discover(&explicit, DEFAULT_BUDGET);
            let expected = (0..1usize << n)
                .filter(|x| x & (x >> gap) == 0)
                .count()
                .to_string();
            let correct = |c: &goal::Certificate| matches!(&c.answer,Answer::Count{count} if count==&expected);
            let mut invalid = declaration.clone();
            invalid["statement"] = json!("extra premise");
            if Manifest::from_value(&invalid).is_ok() {
                return Err("undeclared input accepted".into());
            }
            let proof = d.certificate().ok_or("missing manifest proof")?;
            let control = previous.certificate.ok_or("missing coordinate proof")?;
            if !correct(&proof.proof)
                || !proof.verify_against(&m, None)?
                || !correct(&control)
                || !control.verify()
            {
                return Err("counts disagree or replay failed".into());
            }
            let short = m.discover(d.result.work - 1)?;
            if short.certificate().is_some() {
                return Err("interrupted search certified".into());
            }
            cases.push(
                json!({"manifest":declaration,"expected":expected,"explicit":explicit,
                "certificate":proof,"coordinate_work":previous.work,
                "work":d.result.work,"interrupted":short.result.reason}),
            );
        }
    }
    Ok(json!({"declared":cases.len(),"explicit":cases.len(),"cases":cases}))
}
