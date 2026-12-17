//! Complete transcripts. Only the apparatus knows the target. Choosing
//! a better question never changes the closure learner's stopping rule.
use crate::{
    closure::{Explorer, Probe},
    finite::{self, Machine},
    sweep::{successor_sweep, Objective, Sweep},
    Result,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
enum Policy {
    Current,
    Singletons,
    FollowUp,
    Sweep(Objective),
}

use Policy::{Current, FollowUp, Singletons, Sweep as Rank};
const POLICIES: &[Policy] = &[
    Current,
    Singletons,
    Rank(Objective::Worst),
    Rank(Objective::Mean),
];

struct Run<T> {
    model: T,
    probes: usize,
    // More observations needed for the general closure certificate once
    // every member of the narrower hypothesis family agrees.
    extra: usize,
}

fn compare<T>(
    cases: usize,
    policies: &[Policy],
    run: impl Fn(usize, Policy) -> Result<Run<T>>,
    verify: impl Fn(usize, &T) -> Result<()>,
) -> Result<Value> {
    let mut report = json!({"cases":cases});
    let mut baseline = Vec::new();
    for &policy in policies {
        let name = match policy {
            Current => "baseline",
            Singletons => "singleton_first",
            FollowUp => "worst_then_singletons",
            Rank(Objective::Worst) => "worst",
            Rank(Objective::Mean) => "mean",
        };
        let mut counts = Vec::new();
        let mut extra = 0;
        for i in 0..cases {
            let trial = run(i, policy)?;
            verify(i, &trial.model)?;
            counts.push(trial.probes);
            extra += trial.extra;
        }
        if baseline.is_empty() {
            baseline.clone_from(&counts);
        }
        let mut samples = Vec::new();
        for _ in 0..3 {
            let start = Instant::now();
            for i in 0..cases {
                black_box(run(i, policy)?);
            }
            samples.push(start.elapsed().as_nanos() as u64);
        }
        let mut sorted = samples.clone();
        sorted.sort_unstable();
        let mut histogram = BTreeMap::new();
        for &n in &counts {
            *histogram.entry(n).or_insert(0usize) += 1;
        }
        report[name] = json!({
            "probes":counts.iter().sum::<usize>(), "maximum":counts.iter().max(),
            "histogram":histogram, "certification_probes":extra,
            "better":counts.iter().zip(&baseline).filter(|(a,b)|a<b).count(),
            "worse":counts.iter().zip(&baseline).filter(|(a,b)|a>b).count(),
            "unchanged":counts.iter().zip(&baseline).filter(|(a,b)|a==b).count(),
            "samples_ns":samples, "median_ns":sorted[1],
        });
        if cases <= 64 {
            report[name]["by_case"] = json!(counts);
        }
    }
    Ok(report)
}

struct Learned {
    model: Explorer,
    resolved: Option<Vec<usize>>,
}

fn learn(
    sites: usize,
    truth: &[usize],
    policy: Policy,
    table: Option<&Sweep>,
) -> Result<Run<Learned>> {
    let mut model = Explorer::new(sites)?;
    let mut objective = match policy {
        Rank(o) => Some(o),
        FollowUp => Some(Objective::Worst),
        _ => None,
    };
    let mut sweep = objective.and(table).cloned();
    let mut history = Vec::new();
    let mut resolved = None;
    let mut extra = 0;
    loop {
        let mut choice = None;
        if let Some(o) = objective {
            let split = match &sweep {
                Some(s) => s.next_probe(o),
                None => {
                    let outcome = successor_sweep(sites, &history, None, o)?;
                    resolved = outcome.resolved;
                    outcome.split
                }
            };
            choice = split.map(|s| s.probe);
            if choice.is_none() {
                objective = None;
            }
        }
        if choice.is_none() && matches!(policy, Singletons | FollowUp) {
            for i in 0..sites {
                let b = model.bounds(1 << i)?;
                if b.lower != b.upper {
                    choice = Some(1 << i);
                    break;
                }
            }
        }
        let seed = match choice {
            Some(s) => s,
            None => match model.next_probe(4096) {
                Probe::Complete => break,
                Probe::Ask(s) => s as usize,
                Probe::Exhausted => return Err("closure search exhausted".into()),
            },
        };
        if history.len() >= truth.len() {
            return Err("learner failed to finish".into());
        }
        let response = truth[seed];
        model.observe(seed as u64, response as u64)?;
        if let Some(s) = &mut sweep {
            s.observe(seed, &[response])?;
        }
        history.push((seed, response));
        extra += usize::from(resolved.is_some());
    }
    Ok(Run {
        model: Learned { model, resolved },
        probes: history.len(),
        extra,
    })
}

fn study(sites: usize, worlds: &[Vec<usize>], table: Option<&Sweep>) -> Result<Value> {
    let mut policies = POLICIES.to_vec();
    if table.is_none() {
        policies.push(FollowUp);
    }
    compare(
        worlds.len(),
        &policies,
        |i, p| learn(sites, &worlds[i], p, table),
        |i, Learned { model, resolved }| {
            if let Some(rows) = resolved {
                if rows
                    .iter()
                    .enumerate()
                    .any(|(j, &a)| a != worlds[i][1 << j])
                {
                    return Err("incorrect singleton prediction at family convergence".into());
                }
            }
            for (q, &a) in worlds[i].iter().enumerate() {
                let b = model.bounds(q as u64)?;
                if b.lower != a as u64 || b.upper != b.lower {
                    return Err(format!("wrong answer in case {i} on seed {q}"));
                }
            }
            Ok(())
        },
    )
}

fn closures() -> Vec<Vec<usize>> {
    // All intersection-closed families containing the full set.
    (1usize << 15..1usize << 16)
        .filter_map(|m| {
            let fixed: Vec<_> = (0..16).filter(|i| m & (1 << i) != 0).collect();
            if fixed
                .iter()
                .any(|&a| fixed.iter().any(|&b| m & (1 << (a & b)) == 0))
            {
                return None;
            }
            Some(
                (0..16)
                    .map(|q| fixed.iter().filter(|&&a| a & q == q).fold(15, |x, b| x & b))
                    .collect(),
            )
        })
        .collect()
}

pub fn sweep_closures() -> Result<Value> {
    let worlds = closures();
    let table = Sweep::new(vec![worlds.clone()])?;
    study(4, &worlds, Some(&table))
}

pub fn sweep_joints() -> Result<Value> {
    // Every singleton is fixed, yet a joint activation can have consequences.
    let mut worlds = closures();
    let table = Sweep::new(vec![worlds.clone()])?;
    worlds.retain(|row| [0, 1, 2, 4, 8].iter().all(|&x| row[x] == x));
    study(4, &worlds, Some(&table))
}

fn responses(next: &[usize]) -> Result<Vec<usize>> {
    let graph: Vec<_> = next.iter().map(|&i| vec![i]).collect();
    let singles = (0..next.len())
        .map(|i| {
            Ok(finite::reachable(&graph, &[i], None)?
                .states
                .iter()
                .fold(0usize, |x, k| x | (1 << k)))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut answers = vec![0; 1 << next.len()];
    for q in 1..answers.len() {
        answers[q] = answers[q & (q - 1)] | singles[q.trailing_zeros() as usize];
        let legal = next
            .iter()
            .enumerate()
            .all(|(i, j)| q >> i & 1 <= q >> j & 1);
        if (answers[q] == q) != legal {
            return Err("reachability disagrees with implication".into());
        }
    }
    Ok(answers)
}

pub fn sweep_wirings() -> Result<Value> {
    let worlds = super::implications::systems()
        .map(|(next, _)| responses(&next))
        .collect::<Result<Vec<_>>>()?;
    let table = Sweep::new(vec![closures()])?;
    study(4, &worlds, Some(&table))
}

// Fixed sequence for reproducibility. No source of entropy outside the run.
fn draws() -> impl Iterator<Item = usize> {
    let mut x = 0x9e3779b97f4a7c15u64;
    std::iter::from_fn(move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        Some((x >> 32) as usize)
    })
}

pub fn sweep_scale() -> Result<Value> {
    let n = 14;
    let mut maps: Vec<Vec<_>> = vec![
        (0..n).collect(),
        (0..n).map(|i| (i + 1) % n).collect(),
        (0..n).map(|i| (i + 1).min(n - 1)).collect(),
        vec![0; n],
    ];
    let mut rng = draws();
    maps.extend((0..16).map(|_| rng.by_ref().take(n).map(|x| x % n).collect()));
    let worlds = maps
        .iter()
        .map(|w| responses(w))
        .collect::<Result<Vec<_>>>()?;
    let mut report = study(n, &worlds, None)?;
    report["wirings"] = json!((n as u64).pow(n as u32));
    report["behaviors"] = json!(successor_sweep(n, &[], None, Objective::Worst)?.remaining);
    report["tested_wirings"] = json!(maps);
    Ok(report)
}

// Probe five independent three-state machines with the same word. A binary
// tree in breadth-first order lists the empty word through length four.
fn signature(m: &Machine<usize>) -> Vec<usize> {
    let mut states = vec![m.start];
    for i in 0..15 {
        states.extend_from_slice(&m.next[states[i]]);
    }
    states.iter().map(|&s| m.out[s]).collect()
}

pub fn sweep_histories() -> Result<Value> {
    let mut rows = Vec::new();
    let mut reps = BTreeMap::new();
    for code in 0..3usize.pow(6) {
        for bits in 0..8 {
            let machine = Machine {
                start: 0,
                next: (0..3)
                    .map(|q| (0..2).map(|a| code / 3usize.pow(2 * q + a) % 3).collect())
                    .collect(),
                out: (0..3).map(|q| bits >> q & 1).collect(),
            };
            let row = signature(&machine);
            if let Some(representative) = reps.get(&row) {
                if finite::distinguish(&machine, representative)?.is_some() {
                    return Err("word set missed a distinction".into());
                }
            } else {
                reps.insert(row.clone(), machine);
            }
            rows.push(row);
        }
    }
    let table = Sweep::new(vec![rows.clone(); 5])?;
    let mut rng = draws();
    let cases: Vec<Vec<_>> = (0..64)
        .map(|_| rng.by_ref().take(5).map(|x| x % rows.len()).collect())
        .collect();
    let mut report = compare(
        cases.len(),
        &[Current, Rank(Objective::Worst), Rank(Objective::Mean)],
        |i, p| {
            let mut model = table.clone();
            let mut probes = 0;
            let mut next = 0;
            while model.resolved().is_none() {
                let q = if let Rank(objective) = p {
                    model.next_probe(objective).unwrap().probe
                } else {
                    let mass = model.remaining();
                    while model.split(next)?.worst == mass {
                        next += 1;
                    }
                    let q = next;
                    next += 1;
                    q
                };
                let answers: Vec<_> = cases[i].iter().map(|&r| rows[r][q]).collect();
                model.observe(q, &answers)?;
                probes += 1;
            }
            Ok(Run {
                model,
                probes,
                extra: 0,
            })
        },
        |i, model| {
            if !model
                .resolved()
                .unwrap()
                .iter()
                .zip(&cases[i])
                .all(|(&row, &index)| row == rows[index])
            {
                return Err("wrong recovered machine".into());
            }
            Ok(())
        },
    )?;
    report["machines"] = json!(rows.len());
    report["tested_indices"] = json!(cases);
    report["joint_population"] = crate::wire::number(table.remaining());
    report["behaviors"] = crate::wire::number(table.behaviors());
    Ok(report)
}
