//! Ask repeated questions on one family. Compare against all old addresses
//! and check counts and endpoints independently from x + y = 63.
use crate::{grid, Int, Nat, Result};
use serde_json::{json, Value};
use std::hint::black_box;

pub fn study() -> Result<Value> {
    let sum = json!(["-", ["+", "x0", "x1"], 63]);
    let g = grid::index(
        &vec![Nat::from(63u32); 3],
        &json!(["-", 0, ["*", sum, sum]]),
        None,
        None,
        false,
    )?
    .graph
    .ok_or("incomplete graph")?;
    if *g.count() != Nat::from(4096u32) {
        return Err("unexpected family".into());
    }
    let mut cases = vec![];
    let mut queries = vec![];
    for z in [0, 1, 7, 17, 31, 42, 63, 64] {
        for [a, b, c] in [[1, 1, 0], [1, -1, 2], [-2, 3, -1]] {
            let fixed = [None, None, Some(Nat::from(z as u32))];
            let weights = [a, b, c].map(Int::from);
            let f = g.project(&fixed, &weights)?;
            let mut scanned = vec![];
            for i in 0..4096u32 {
                let p = g.point(&i.into())?;
                if Some(&p[2]) == fixed[2].as_ref() {
                    scanned.push(
                        weights
                            .iter()
                            .zip(p)
                            .map(|(w, x)| w * Int::from(x))
                            .sum::<Int>(),
                    );
                }
            }
            if f.count != Nat::from(scanned.len()) || scanned.len() != if z == 64 { 0 } else { 64 }
            {
                return Err("wrong completion count".into());
            }
            let ends = [63 * a + c * z, 63 * b + c * z];
            for (end, old, expected) in [
                (&f.minimum, scanned.iter().min(), ends.iter().min()),
                (&f.maximum, scanned.iter().max(), ends.iter().max()),
            ] {
                if end.as_ref().map(|e| &e.value) != old
                    || old.cloned() != expected.filter(|_| z < 64).copied().map(Int::from)
                {
                    return Err("wrong projection".into());
                }
                if let Some(e) = end {
                    if g.address(&e.point)?.is_none()
                        || Some(&e.point[2]) != fixed[2].as_ref()
                        || e.value
                            != weights
                                .iter()
                                .zip(&e.point)
                                .map(|(w, x)| w * Int::from(x.clone()))
                                .sum::<Int>()
                    {
                        return Err("bad witness".into());
                    }
                }
            }
            cases.push(json!({"z":z,"weights":[a,b,c],"count":scanned.len(),"minimum":scanned.iter().min().map(ToString::to_string),"maximum":scanned.iter().max().map(ToString::to_string)}));
            queries.push((fixed, weights));
        }
    }
    let prepared = super::sample(10, || {
        for (fixed, weights) in &queries {
            black_box(g.project(fixed, weights)?);
        }
        Ok(())
    })?;
    // Give the predecessor one scan for the whole batch and cache each point.
    let scan = super::sample(1, || {
        let points = (0..4096u32)
            .map(|i| g.point(&i.into()))
            .collect::<Result<Vec<_>>>()?;
        for (fixed, weights) in &queries {
            let values = points
                .iter()
                .filter(|p| Some(&p[2]) == fixed[2].as_ref())
                .map(|p| {
                    weights
                        .iter()
                        .zip(p)
                        .map(|(w, x)| w * Int::from(x.clone()))
                        .sum::<Int>()
                })
                .collect::<Vec<_>>();
            black_box((values.len(), values.iter().min(), values.iter().max()));
        }
        Ok(())
    })?;
    Ok(
        json!({"cases":cases,"members":4096,"nodes":g.nodes().len(),"prepared":prepared,"scan":scan}),
    )
}
