//! Can one unlabelled sequence force hidden states or distinct actions?
use super::sample;
use crate::{
    induction::{extremes, forks, Model, Space},
    Nat, Result,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

// Independent finite control. Generate unrestricted partitions first
// and reject pairs by checking the defining implications directly.
fn partitions(n: usize) -> Vec<Vec<usize>> {
    let mut list = vec![vec![]];
    for _ in 0..n {
        let mut next = Vec::new();
        for row in list {
            let fresh = row.iter().max().map_or(0, |m| m + 1);
            for j in 0..=fresh {
                let mut p = row.clone();
                p.push(j);
                next.push(p);
            }
        }
        list = next;
    }
    list
}

fn compatible(r: &[usize], s: &[usize], a: &[usize]) -> bool {
    (0..r.len()).all(|i| {
        (0..i).all(|j| {
            s[i] != s[j] || (r[i] == r[j] && (i == a.len() || a[i] != a[j] || s[i + 1] == s[j + 1]))
        })
    })
}

fn canonical(names: &[usize]) -> Vec<usize> {
    let mut labels = Vec::new();
    names
        .iter()
        .map(|x| {
            if let Some(i) = labels.iter().position(|y| y == x) {
                i
            } else {
                labels.push(*x);
                labels.len() - 1
            }
        })
        .collect()
}

fn width(p: &[usize]) -> usize {
    p.iter().max().map_or(0, |m| m + 1)
}

fn discover(record: &[usize]) -> Result<Space> {
    Space::discover(record, 262144)?.ok_or_else(|| "unexpected budget exhaustion".into())
}

pub fn induction() -> Result<Value> {
    let mut records = 0;
    let mut checked = 0;
    for n in 1..=6 {
        let states = partitions(n);
        let actions = partitions(n - 1);
        for r in &states {
            records += 1;
            let mut expected = HashSet::new();
            for s in &states {
                for a in &actions {
                    if compatible(r, s, a) {
                        expected.insert((s.clone(), a.clone()));
                    }
                }
            }
            let space = discover(r)?;
            let ends = extremes(r)?;
            let sizes = |m: &Model| (width(&m.states), width(&m.actions));
            let small = expected
                .iter()
                .map(|(s, a)| (width(s), width(a)))
                .min()
                .unwrap();
            let few = expected
                .iter()
                .map(|(s, a)| (width(a), width(s)))
                .min()
                .unwrap();
            if sizes(&ends[0]) != small
                || sizes(ends.last().unwrap()) != (few.1, few.0)
                || ends
                    .iter()
                    .any(|m| !expected.contains(&(canonical(&m.states), canonical(&m.actions))))
            {
                return Err(format!("wrong extremes for {r:?}"));
            }
            for ((s, a), count) in space.counts() {
                let count = usize::try_from(count).map_err(|_| "unexpected model count")?;
                for i in 0..count {
                    let model = space.model(s, a, &i.into()).ok_or("missing address")?;
                    if width(&model.states) != s
                        || width(&model.actions) != a
                        || model.check(r)?.is_err()
                        || !expected.remove(&(canonical(&model.states), canonical(&model.actions)))
                    {
                        return Err(format!("invalid or duplicate explanation for {r:?}"));
                    }
                    checked += 1;
                }
            }
            if !expected.is_empty() {
                return Err(format!("missed explanation for {r:?}"));
            }
        }
    }

    // Previous interface: supply Sweep with every deterministic
    // assignment before seeing the record. A pair of different readings
    // rules out every row that gives the two positions the same state.
    let record = [0, 1, 0, 2, 0, 3];
    let n = record.len();
    let pairs: Vec<_> = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
    let actions = partitions(n - 1);
    let mut table = vec![];
    for s in partitions(n) {
        for a in &actions {
            if compatible(&[0; 6], &s, a) {
                let mut row = vec![width(&s), width(a)];
                row.extend(pairs.iter().map(|&(i, j)| usize::from(s[i] == s[j])));
                table.push(row);
            }
        }
    }
    let supplied = crate::sweep::Sweep::new(vec![table])?;
    let explicit = || {
        let mut sweep = supplied.clone();
        for (i, &(l, r)) in pairs.iter().enumerate() {
            if record[l] != record[r] {
                sweep.observe(i + 2, &[0])?;
            }
        }
        let mut counts = BTreeMap::new();
        for s in 1..=n {
            let mut rows = sweep.clone();
            if rows.observe(0, &[s]).is_err() {
                continue;
            }
            for k in 1..n {
                let mut cell = rows.clone();
                if cell.observe(1, &[k]).is_ok() {
                    counts.insert((s, k), cell.remaining());
                }
            }
        }
        Ok(counts)
    };
    let space = discover(&record)?;
    let actual = space
        .counts()
        .map(|(k, n)| (k, n.clone()))
        .collect::<BTreeMap<_, _>>();
    if explicit()? != actual {
        return Err("different size counts".into());
    }
    let frontier: Vec<_> = space
        .frontier()
        .iter()
        .map(|m| [width(&m.states), width(&m.actions)])
        .collect();

    // Every source occurs only once, so every action partition works.
    // Check the entire count against the Bell triangle, plus the last
    // address in each nonempty group, far beyond machine integers.
    let unique: Vec<_> = (0..41).collect();
    let large = discover(&unique)?;
    let mut row = vec![Nat::from(1u8)];
    for _ in 1..unique.len() {
        let mut next = vec![row.last().unwrap().clone()];
        for (i, x) in row.iter().enumerate() {
            next.push(&next[i] + x);
        }
        row = next;
    }
    let mut total = Nat::default();
    for ((s, k), count) in large.counts() {
        let m = large
            .model(s, k, &(count - 1u8))
            .ok_or("missing large address")?;
        if m.check(&unique)?.is_err() || width(&m.actions) != k {
            return Err("invalid large witness".into());
        }
        total += count;
    }
    if total != row[0] {
        return Err("Bell count mismatch".into());
    }
    let conflict = Model {
        states: vec![0, 1, 0, 2],
        actions: vec![0, 0, 0],
    };
    if conflict.check(&[0, 1, 0, 2])?.is_ok() {
        return Err("accepted incompatible merges".into());
    }
    Ok(json!({
        "records":records, "models_checked":checked, "distinct_readings":unique.len(),
        "distinct_models":total.to_string(), "record":record, "forks":forks(&record), "frontier":frontier,
        "supplied_models":supplied.remaining().to_string(),
        "sweep":sample(50,explicit)?, "induced":sample(50,||discover(&record))?
    }))
}
