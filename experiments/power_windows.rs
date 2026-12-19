//! Independent small boxes. No target bound, residue or witness goes to discovery.
use crate::{
    goal::{discover_with_resources as solve, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

// Exhaust every positive triple in the control box. The positive weights
// imply that any smaller target has all three coordinates in this box.
fn control([a, b, c]: [u64; 3], k: u32) -> Option<usize> {
    let powers: Vec<_> = (0..=256u64).map(|i| (i as u128).pow(k)).collect();
    let mut best = None;
    for &x in &powers[1..] {
        let ax = a as u128 * x;
        if ax >= powers[256] {
            break;
        }
        for &y in &powers[1..] {
            let pair = ax + b as u128 * y;
            if pair >= powers[256] {
                break;
            }
            for &z in &powers[1..] {
                let sum = pair + c as u128 * z;
                if sum > powers[256] {
                    break;
                }
                if let Ok(t) = powers.binary_search(&sum) {
                    best = Some(best.map_or(t, |v: usize| v.min(t)));
                }
            }
        }
    }
    best
}

pub fn study() -> Result<Value> {
    let limits = Resources {
        table_bytes: 65536,
        ..Resources::with_work(350000)
    };
    let mut cases = vec![];
    for (k, [a, b, c]) in [
        (4, [11, 16, 16]),
        (4, [1, 26, 26]),
        (4, [16, 26, 31]),
        (4, [1, 6, 36]),
        (4, [1, 11, 16]),
        (4, [11, 1, 1]),
        (4, [6, 6, 1]),
        (6, [1, 26846, 1]),
        (8, [898366, 1, 1]),
        (4, [6, 11, 16]),
    ] {
        let problem = format!(
            "Model natural x,y,z,t; x>0; y>0; z>0; {a}*x^{k}+{b}*y^{k}+{c}*z^{k}=t^{k}; minimum t"
        );
        let result = solve(&problem, limits);
        let expected = control([a, b, c], k).ok_or("no independent minimum")?;
        let proof = result.certificate.as_ref().ok_or("missing minimum")?;
        if !matches!(&proof.answer,Answer::Extremum{value,..} if value==&expected.to_string())
            || !proof.verify_with_resources(limits)?
        {
            return Err("weighted minimum disagrees with enumeration".into());
        }
        let short = solve(
            &problem,
            Resources {
                work: result.work - 1,
                ..limits
            },
        );
        let small = solve(
            &problem,
            Resources {
                table_bytes: 0,
                ..limits
            },
        );
        for (r, why) in [
            (&short, "budget exhausted"),
            (&small, "table budget exhausted"),
        ] {
            if r.certificate.is_some()
                || r.reason.as_deref() != Some(why)
                || r.resources
                    .as_ref()
                    .and_then(|u| u.excluded_through.as_ref())
                    .is_some_and(|s| s.parse::<usize>().map_or(true, |v| v >= expected))
            {
                return Err("incomplete box used as an exclusion".into());
            }
        }
        cases.push(json!({"problem":problem,"control":expected,"result":result,"short":short,"small":small}));
    }
    Ok(json!({"limits":limits,"cases":cases}))
}
