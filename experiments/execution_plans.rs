//! Hold the mathematics fixed across work limits and representations.
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    linear,
    sweep::{Objective, Sweep},
    Nat, Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let limits = Resources::default();
    let mut cases = vec![];
    // Each pair contributes at most one, attained simultaneously at all ones.
    // In the count each equal pair has four independent choices.
    let axes = (0..16)
        .map(|i| format!("x{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let sum = (0..16)
        .step_by(2)
        .map(|i| format!("x{i}*x{}", i + 1))
        .collect::<Vec<_>>()
        .join("+");
    let problem = format!("Space {axes} in 0..1; maximum {sum}");
    for (q, expected) in [
        (problem.clone(), 8),
        (problem.replace("; maximum", "; where x0>=0; maximum"), 8),
        (problem.replace("maximum", "maximizer"), 8),
        (
            "Space a,b,c,d,e,f,g,h in 1..4; where a=b & c=d & e=f & g=h; count".into(),
            4usize.pow(4),
        ),
    ] {
        let d = discover_with_resources(&q, limits);
        let c = d.certificate.as_ref().ok_or("missing finite result")?;
        let value = match &c.answer {
            Answer::Count { count } => count,
            Answer::Extremum { value, example, .. }
                if example.len() == 16 && example.values().all(|v| v == "1") =>
            {
                value
            }
            Answer::Value { value } => value,
            _ => return Err("unexpected finite result".into()),
        };
        if *value != expected.to_string() || !c.verify_with_resources(limits)? {
            return Err("finite control failed".into());
        }
        let timing = super::sample(20, || Ok(discover_with_resources(&q, limits)))?;
        cases.push(json!({"result":d,"timing":timing}));
    }
    // A separate labeled enumeration and a Cayley–Menger determinant
    // count the vertex orbits without relying on the interval scan.
    let n = 13i64;
    let expected = super::integer_simplices::count(n)[1];
    let problem = crate::api::specification("construct")?["orbit_replay_example"]["problem"]
        .as_str()
        .ok_or("missing orbit example")?;
    let product = (n as usize).pow(6);
    let mut scans = vec![];
    for work in [limits.work, product - 1, product] {
        let budget = Resources {
            work,
            workers: std::num::NonZeroUsize::new(1),
            ..limits
        };
        let d = discover_with_resources(problem, budget);
        let c = d.certificate.as_ref().ok_or("orbit result missing")?;
        if !matches!(&c.answer,Answer::Count{count} if *count==expected.to_string())
            || !c.verify()
            || !c.verify_with_resources(budget)?
        {
            return Err("orbit replay failed".into());
        }
        scans.push(json!({"certificate":c,"work":d.work,"resources":d.resources,"timing":super::sample(1,||Ok(discover_with_resources(problem, budget)))?}));
    }
    // Every block is 2I + J, hence invertible. Full rank forces identity weights.
    let n = 256;
    let q = |x: i32| Rational::from_integer(x.into());
    let rows = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    q(if i == j {
                        3
                    } else if i / 8 == j / 8 {
                        1
                    } else {
                        0
                    })
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    let model = linear::factor(&rows, &[])?;
    if model.ports != (0..n).collect::<Vec<_>>()
        || model.weights.iter().enumerate().any(|(i, row)| {
            row.iter()
                .enumerate()
                .any(|(j, x)| *x != q(i32::from(i == j)))
        })
    {
        return Err("incorrect reconstruction".into());
    }
    let factor = super::sample(1, || linear::factor(&rows, &[]))?;
    // Each probe bisects the same 64 hypotheses. Fixed factors agree.
    let mut tables = vec![vec![vec![0; 128]]; 63];
    tables.push(
        (0..64)
            .map(|x| (0..128).map(|p| (x >> (p % 6)) & 1).collect())
            .collect(),
    );
    let sweep = Sweep::new(tables)?;
    let best = sweep.next_probe(Objective::Worst).ok_or("no probe")?;
    if best.probe != 0 || best.worst != Nat::from(32u32) || best.sum_squares != Nat::from(2048u32) {
        return Err("incorrect probe".into());
    }
    let probe = super::sample(50, || Ok(sweep.next_probe(Objective::Worst)))?;
    Ok(
        json!({"cases":cases,"orbits":scans,"independent_count":expected,"factor":factor,"probe":probe}),
    )
}
