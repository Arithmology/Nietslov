//! Can identical streams require different joint observations?
use super::q;
use crate::{
    relation::{Decoder, Key::*, Row, Tables},
    Result,
};
use num_traits::ToPrimitive;
use serde_json::{json, Value};

fn sensors(shared: bool) -> Tables {
    let source = if shared { "source" } else { "second" };
    vec![
        (0..3)
            .map(|i| {
                Row::from([
                    (Hidden("source".into()), q(i)),
                    (Site(1), q(i32::from(i == 0))),
                ])
            })
            .collect(),
        (0..3)
            .map(|i| {
                Row::from([
                    (Hidden(source.into()), q(i)),
                    (Site(2), q(i32::from(i == 2))),
                ])
            })
            .collect(),
    ]
}
fn independent(count: usize) -> Result<usize> {
    let mut laws = sensors(true);
    for i in 0..count {
        laws.insert(
            i + 1,
            (0..2)
                .map(|v| Row::from([(Hidden(format!("bit{i}")), q(v))]))
                .collect(),
        );
    }
    let mut d = Decoder::new(4, laws)?;
    let id = d.observe(&[1, 1, 1, 0].map(q))?.ok_or("missing conflict")?;
    if d.conflicts()[id].terms != [(1, q(1)), (2, q(1))] {
        return Err("independent bits changed the conflict".into());
    }
    Ok(1 << count)
}
pub fn joints() -> Result<Value> {
    let mut report = json!({});
    for (name, tables) in [
        ("linear", vec![]),
        ("shared", sensors(true)),
        ("separate", sensors(false)),
    ] {
        let mut d = Decoder::new(4, tables)?;
        for (x, y) in [(0, 0), (0, 1), (1, 0)] {
            for z in 0..=1 {
                if d.observe(&[1, x, y, z].map(q))?.is_some() {
                    return Err("rejected a valid reading".into());
                }
            }
        }
        let ports = d.ports().to_vec();
        let mut rejected = 0;
        for z in 0..=1 {
            if d.observe(&[1, 1, 1, z].map(q))?.is_some() {
                rejected += 1;
            }
        }
        if ports.len() != 4
            || d.ports() != ports
            || rejected != if name == "shared" { 2 } else { 0 }
        {
            return Err("unexpected rank or rejection".into());
        }
        report[name] = json!({"rank":ports.len(),"rejected":rejected,"joints":d.conflicts().len()});
        if rejected > 0 {
            let [joint] = d.conflicts() else {
                return Err("expected one joint".into());
            };
            for bits in 0..8 {
                let (x, y, z) = (bits >> 2, (bits >> 1) & 1, bits & 1);
                let legal = (0..3).any(|i| x == i32::from(i == 0) && y == i32::from(i == 2));
                if joint.matches(&[1, x, y, z].map(q)) == legal {
                    return Err("joint disagrees with source".into());
                }
            }
            report[name]["terms"] = json!(joint
                .terms
                .iter()
                .map(|(i, x)| (i, x.to_integer().to_i32()))
                .collect::<Vec<_>>());
        }
    }
    report["independent_assignments"] = json!(independent(16)?);
    Ok(report)
}
