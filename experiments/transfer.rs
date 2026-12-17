//! Only the local action tables go into discovery. The controls below
//! examine the measurements, directions and consequences afterwards.
use super::sample;
use crate::{
    execute,
    finite::{reachable, Machine},
    history::History,
    transfer::{discover, Report, System},
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const BUDGET: usize = 1 << 20;

fn checked(tables: &[System]) -> Result<Report> {
    let report = discover(tables, BUDGET)?;
    if !report.finished {
        return Err("incomplete search".into());
    }
    for link in &report.links {
        link.check(tables)?.map_err(|e| format!("{e:?}"))?;
    }
    Ok(report)
}

// Independent graph traversal. A single uniform translation implies
// reachability inclusion for every measured start and target.
fn futures(table: &System, classes: &[usize]) -> Result<Vec<BTreeSet<usize>>> {
    (0..table.len())
        .map(|x| {
            Ok(reachable(table, &[x], None)?
                .states
                .iter()
                .map(|&s| classes[s])
                .collect())
        })
        .collect()
}

// The finite encoding is part of this control. For digits 0..4, a
// product is zero modulo five exactly when one factor was zero.
fn products() -> Result<Value> {
    let digits = [[1, 2, 4], [0, 3, 4]];
    let tables: Vec<System> = digits
        .iter()
        .map(|d| {
            (0..5)
                .map(|x| d.iter().map(|u| x * u % 5).collect())
                .collect()
        })
        .collect();
    let report = checked(&tables)?;
    let mut exact = vec![];
    for d in digits {
        let updates = d.map(|u| json!([format!("{u}/5"), 0]));
        exact.push(execute(
            &json!({"operation":"exclusion","seeds":[1],"target":0,"updates":updates}),
        )?);
    }
    if exact[0]["status"] != "limit"
        || exact[1]["status"] != "hit"
        || report.links.len() != 2
        || report.links.iter().any(|l| {
            l.left_classes != [0, 1, 1, 1, 1]
                || !matches!(
                    l.right_classes.as_slice(),
                    [0, 1, 1, 1, 1] | [1, 0, 0, 0, 0]
                )
                || l.backward.is_some()
        })
    {
        return Err("missed the distinction between approach and attainment".into());
    }
    Ok(json!({"digits":digits,"tables":tables,"discovered":report,"rational_control":exact}))
}

pub(super) fn examples() -> Vec<System> {
    vec![
        (0usize..6)
            .map(|i| vec![i.saturating_sub(2).max(i % 2), i ^ 1])
            .collect(),
        (0usize..9)
            .map(|i| {
                vec![
                    i / 3 * 3 + (i + 1) % 3,
                    i % 3,
                    i.saturating_sub(3).max(i % 3),
                ]
            })
            .collect(),
        (0..5).map(|i| vec![(i + 1) % 5]).collect(),
        vec![vec![1], vec![0]],
        vec![vec![0, 1], vec![0, 1]],
        vec![vec![1, 0], vec![0, 0]],
    ]
}

pub fn transfer() -> Result<Value> {
    let systems = examples();
    let report = checked(&systems)?;
    let both: Vec<_> = report
        .links
        .iter()
        .filter(|l| l.forward.is_some() && l.backward.is_some())
        .collect();
    if report.links.len() != 12
        || both.len() != 2
        || both.iter().any(|l| (l.left, l.right) != (0, 1))
    {
        return Err("unexpected shared measurements".into());
    }
    let full = both
        .iter()
        .find(|l| l.left_classes.contains(&2))
        .ok_or("lost a level")?;
    if full.backward.as_ref().unwrap()[1] != [0, 0] {
        return Err("missed the composite translation".into());
    }
    let mut comparisons = 0;
    for l in &report.links {
        let left = futures(&systems[l.left], &l.left_classes)?;
        let right = futures(&systems[l.right], &l.right_classes)?;
        for (x, a) in left.iter().enumerate() {
            for (y, b) in right.iter().enumerate() {
                if l.left_classes[x] != l.right_classes[y] {
                    continue;
                }
                comparisons += 1;
                if (l.forward.is_some() && !a.is_subset(b))
                    || (l.backward.is_some() && !b.is_subset(a))
                {
                    return Err("reachable class fails to transfer".into());
                }
            }
        }
    }

    // Both starts reach every state. The earlier learner is given a
    // constant output first, then the measurement discovered above.
    let mut machines: Vec<_> = systems[..2]
        .iter()
        .map(|t| Machine {
            start: t.len() - 1,
            next: t.clone(),
            out: vec![0; t.len()],
        })
        .collect();
    for (m, labels) in machines
        .iter_mut()
        .zip([&full.left_classes, &full.right_classes])
    {
        if History::new(m)?.classes().iter().any(|&v| v != Some(0)) {
            return Err("unexpected distinction without outputs".into());
        }
        m.out.clone_from(labels);
        let classes = History::new(m)?.classes();
        for (i, c) in classes.iter().enumerate() {
            if c.is_none() || (0..i).any(|j| (*c == classes[j]) != (labels[i] == labels[j])) {
                return Err("history split the discovered measurement".into());
            }
        }
    }
    let timing = json!({
        "given_outputs":sample(100, || Ok((History::new(&machines[0])?,History::new(&machines[1])?)))?,
        "discover_pair":sample(100, || discover(&systems[..2],BUDGET))?,
        "discover_six":sample(100, || discover(&systems,BUDGET))?,
        "check_link":sample(100, || full.check(&systems))?,
    });
    Ok(
        json!({"systems":systems,"discovered":report,"matched_starts":comparisons,
        "products":products()?,"timing":timing}),
    )
}
