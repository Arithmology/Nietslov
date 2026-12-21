//! An independent control for decompositions on sparse graphs.
//! List legal parts by testing every subset and take exact covers.
use crate::{
    goal::{Answer, Resources},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn covers(left: usize, parts: &[usize]) -> usize {
    if left == 0 {
        return 1;
    }
    let pivot = left & left.wrapping_neg();
    parts
        .iter()
        .filter(|&&p| p & pivot != 0 && p & left == p)
        .map(|p| covers(left ^ p, parts))
        .sum()
}
pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (n, gaps) in [
        (4, vec![1]),
        (4, vec![1, 2]),
        (5, vec![1, 2]),
        (6, vec![1, 2]),
        (6, vec![1, 3]),
        (6, vec![2]),
    ] {
        let edges = (1..=n)
            .flat_map(|x| (1..x).map(move |y| [x, y]))
            .filter(|&[x, y]| gaps.contains(&(x - y).min(n + y - x)))
            .collect::<Vec<_>>();
        let all = (1usize << edges.len()) - 1;
        for triangles in [true, false] {
            let parts = (1..=all)
                .filter(|mask| {
                    let mut deg = vec![0; n + 1];
                    for (j, &[x, y]) in edges.iter().enumerate() {
                        if mask & (1 << j) != 0 {
                            deg[x] += 1;
                            deg[y] += 1;
                        }
                    }
                    if triangles {
                        deg.iter().filter(|&&d| d == 2).count() == 3 && mask.count_ones() == 3
                    } else {
                        deg[1..].iter().all(|&d| d == 1)
                    }
                })
                .collect::<Vec<_>>();
            let count = covers(all, &parts);
            let shape = if triangles {
                json!({"clique":3})
            } else {
                json!({"degree":1})
            };
            let input = Manifest::from_value(&json!({"version":1,"goal":{"measure":{
                "domain":{"partitions":{"vertices":n,"edges":edges}},"constraints":[{"every_part":shape}]
            }}}))?;
            let limits = Resources::with_work(1_000_000);
            let r = input.discover_with_resources(limits)?;
            let mut proof = r.certificate().ok_or("missing decomposition")?;
            if !matches!(&proof.proof.answer,Answer::Count{count:v} if v==&count.to_string())
                || !proof.verify_against(&input, Some(limits))?
            {
                return Err("disagreement with exhaustive cover".into());
            }
            cases.push(json!({"direct":count,"proof":proof,"work":r.result.work}));
            proof.proof.answer = Answer::Count {
                count: (count + 1).to_string(),
            };
            if proof.verify_against(&input, Some(limits))? {
                return Err("altered count accepted".into());
            }
        }
    }
    Ok(json!({"cases":cases}))
}
