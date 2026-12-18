//! Which blocked runs can the solver prove by asking a stronger question?
use super::sample;
use crate::{
    construction::{discover, discover_with, Discovery, Problem, Strategy, DEFAULT_BUDGET},
    lean, wire, Result,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const STRATEGIES: [Strategy; 5] = [
    Strategy::Direct,
    Strategy::Nearest,
    Strategy::Blind,
    Strategy::Extend,
    Strategy::Auto,
];

fn windows() -> Vec<Problem> {
    let pattern = [1, 2, 3, 4, 4, 3, 2, 1];
    let mut inputs = BTreeSet::new();
    for len in 1..=pattern.len() {
        inputs.extend(pattern.windows(len));
    }
    inputs
        .into_iter()
        .map(|counts| Problem::Run {
            power: 3,
            counts: counts.to_vec(),
        })
        .collect()
}

// Freeze the comparison on all short count lists, including impossible ones.
fn controls(power: u32) -> Vec<Problem> {
    let mut inputs = Vec::new();
    for len in 1..=4 {
        for index in 0..4usize.pow(len) {
            let counts = (0..len)
                .rev()
                .map(|j| 1 + (index / 4usize.pow(j)) % 4)
                .collect();
            inputs.push(Problem::Run { power, counts });
        }
    }
    inputs
}

fn check(problem: &Problem, d: &Discovery) -> Result<()> {
    if d.work > DEFAULT_BUDGET
        || d.certificate
            .as_ref()
            .is_some_and(|c| &c.problem != problem || !c.verify())
    {
        return Err(format!("invalid discovery for {problem:?}"));
    }
    Ok(())
}

fn compare(inputs: &[Problem], cases: &mut Vec<Value>) -> Result<Value> {
    let start = cases.len();
    let mut solved = [0; STRATEGIES.len()];
    let mut work = [0u64; STRATEGIES.len()];
    let mut root_questions = BTreeSet::new();
    let mut extra = 0;
    for problem in inputs {
        // Always start cold, before running any controls.
        let result = discover(problem, DEFAULT_BUDGET)?;
        check(problem, &result)?;
        let mut trials = Vec::new();
        let mut other = Vec::new();
        for strategy in &STRATEGIES[..STRATEGIES.len() - 1] {
            let d = discover_with(problem, DEFAULT_BUDGET, *strategy)?;
            check(problem, &d)?;
            other.push(d);
        }
        let direct = &other[0];
        if direct.certificate.is_some() && direct.certificate != result.certificate {
            return Err("direct construction changed".into());
        }
        for (i, d) in other.iter().chain([&result]).enumerate() {
            let found = d.certificate.is_some();
            solved[i] += usize::from(found);
            work[i] += d.work as u64;
            trials.push(json!([found, d.work]));
        }
        let mut report = json!({"problem":problem,"trials":trials, "status":"unknown"});
        if let Some(c) = &result.certificate {
            if !lean::verify_family(c)? {
                return Err("unverified family".into());
            }
            report["status"] = json!("verified");
            report["certificate"] = wire::family_certificate(c);
            if let Some(trace) = &result.auxiliary {
                let source = &trace.attempts.last().ok_or("missing source")?.question;
                root_questions.insert(json!(source).to_string());
                extra += 1;
            }
        }
        if let Some(trace) = &result.auxiliary {
            report["auxiliary"] = json!(trace);
        }
        cases.push(report);
    }
    Ok(
        json!({"first_case":start,"requests":inputs.len(),"solved":solved,"work":work,
        "additional":extra,"distinct_auxiliary_sources":root_questions.len()}),
    )
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let cubes = windows();
    let development = compare(&cubes, &mut cases)?;
    let squares = compare(&controls(2), &mut cases)?;
    let fourths = compare(&controls(4), &mut cases)?;
    let mut timings = Vec::new();
    for strategy in STRATEGIES {
        let run = || {
            cubes.iter().try_fold(0, |work, p| {
                discover_with(p, DEFAULT_BUDGET, strategy).map(|d| work + d.work)
            })
        };
        timings.push(sample(1, run)?);
    }
    Ok(json!({"strategies":STRATEGIES,"budget":DEFAULT_BUDGET,
        "cubes":development,"squares":squares,"fourths":fourths,"cube_timing":timings,
        "cases":cases}))
}
