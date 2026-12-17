//! No restart, trial marks, state count or action table reach the learner.
use super::sample;
use crate::{
    finite::{distinguish, Machine},
    induction,
    interactions::{self, Discovery, Trial},
    renewal::discover,
    Result,
};
use serde_json::{json, Value};

const BUDGET: usize = 262144;

// The full state includes the strictly increasing step count. The
// observable effect alternates between recording a token and clearing.
fn stream(tokens: &[usize]) -> Vec<usize> {
    std::iter::once(0)
        .chain(
            tokens
                .iter()
                .enumerate()
                .map(|(i, &a)| if i % 2 == 0 { a + 1 } else { 0 }),
        )
        .collect()
}

fn control() -> Machine<usize> {
    Machine {
        start: 0,
        out: vec![0, 1, 2],
        next: vec![vec![1, 2], vec![0, 0], vec![0, 0]],
    }
}

// Vary the entire token history, including records that never provide
// enough evidence. The reference machine is used only after discovery.
fn coverage() -> Result<Value> {
    let mut matched = 0;
    let mut partial = 0;
    let mut waiting = 0;
    let mut plans = 0;
    let reference = control();
    for bits in 0..4096usize {
        let tokens: Vec<_> = (0..12).map(|i| (bits >> i) & 1).collect();
        let report = discover(&stream(&tokens), Some(&tokens), BUDGET)?;
        if !report.finished {
            return Err("incomplete coverage search".into());
        }
        let access = report.access.unwrap();
        let learning = report.learning.ok_or("lost an observed return")?;
        let probe = match learning.inference {
            Discovery::Ask { word, .. } => {
                waiting += 1;
                word
            }
            Discovery::Hypothesis {
                machine,
                actions,
                challenge,
                ..
            } => {
                if actions.len() < 2 {
                    partial += 1;
                } else if actions == [vec![0], vec![1]]
                    && distinguish(&reference, &machine)?.is_none()
                {
                    matched += 1;
                } else {
                    return Err("a continuation distinguishes the learned machine".into());
                }
                challenge
            }
            Discovery::NeedAttempt => return Err("lost all recorded attempts".into()),
        };
        if let Some(plan) = learning.plan {
            let word: Vec<_> = plan
                .iter()
                .flat_map(|&t| {
                    let [l, r] = access.trials[t];
                    &tokens[l..r]
                })
                .copied()
                .collect();
            if !word.starts_with(&probe) || word.len() % 2 != 0 {
                return Err("plan fails to run the probe and restore the phase".into());
            }
            plans += 1;
        }
    }
    Ok(
        json!({"histories":4096,"matched":matched,"partial":partial,"waiting":waiting,"plans":plans}),
    )
}

// Let each source run on its own. No question from the learner can
// affect these tokens. Check whether a previously missing measurement
// actually enters the learner's evidence in the second half.
fn spontaneous() -> Result<Value> {
    let mut cases = vec![];
    let mut answered = 0;
    for factor in (1..16usize).step_by(2) {
        let tokens: Vec<_> = (1..=64)
            .map(|i| (factor * i).count_ones() as usize % 2)
            .collect();
        let readings = stream(&tokens);
        let early = discover(&readings[..33], Some(&tokens[..32]), BUDGET)?;
        let late = discover(&readings, Some(&tokens), BUDGET)?;
        if !early.finished || !late.finished {
            return Err("unresolved spontaneous search".into());
        }
        let probe = match early.learning.ok_or("no early trial")?.inference {
            Discovery::Ask { word, .. } => word,
            Discovery::Hypothesis { challenge, .. } => challenge,
            Discovery::NeedAttempt => return Err("no attempt".into()),
        };
        let evidence = late
            .learning
            .ok_or("no late trial")?
            .evidence
            .into_iter()
            .find(|&[l, r]| tokens[l..r] == probe);
        let observed = (0..tokens.len())
            .step_by(2)
            .find(|&i| tokens[i..].starts_with(&probe))
            .map(|l| [l, l + probe.len()]);
        if evidence != observed || evidence.is_some_and(|[_, r]| r <= 32) {
            return Err("disagreement about the new observation".into());
        }
        answered += usize::from(evidence.is_some());
        cases.push(json!({"factor":factor,"probe":probe,"evidence":evidence}));
    }
    Ok(json!({"answered":answered,"cases":cases}))
}

pub fn renewal() -> Result<Value> {
    // The source emits its own tokens. It ignores any probes. Consecutive
    // even and odd integers 2k, 2k+1 have opposite bit parity, so no
    // three consecutive tokens can be zero.
    let mut tokens: Vec<_> = (1..=12usize).map(|t| t.count_ones() as usize % 2).collect();
    let mut readings = stream(&tokens);
    let initial = discover(&readings, Some(&tokens), BUDGET)?;
    let learning = initial.learning.as_ref().ok_or("no recovered trial")?;
    let Discovery::Hypothesis {
        machine, challenge, ..
    } = &learning.inference
    else {
        return Err("no hypothesis".into());
    };
    let excludes = challenge.windows(3).any(|w| w == [0, 0, 0]);
    if distinguish(machine, &control())?.is_some() || !excludes {
        return Err("unexpected response or missing-word challenge".into());
    }

    // Supply the earlier learner exactly the same observations with
    // externally marked starts. Compare evidence before measuring time.
    let marked: Vec<_> = learning
        .evidence
        .iter()
        .map(|&[l, r]| Trial {
            word: tokens[l..r].to_vec(),
            reading: readings[r],
            permission: None,
        })
        .collect();
    if json!(interactions::discover(&marked)?) != json!(learning.inference) {
        return Err("different trial evidence".into());
    }
    let timing = json!({
        "given_trials":sample(100,||interactions::discover(&marked))?,
        "continuous":sample(100,||discover(&readings,Some(&tokens),BUDGET))?,
    });

    // A second source has the identical past but accepts tokens from
    // here on. Apply only the learner's plans, never a reset.
    let mut followups = vec![];
    for _ in 0..6 {
        let report = discover(&readings, Some(&tokens), BUDGET)?;
        let access = report.access.unwrap();
        let learned = report.learning.ok_or("missing inference")?;
        let Discovery::Hypothesis { challenge, .. } = learned.inference else {
            return Err("lost learned machine".into());
        };
        let start = tokens.len();
        for t in learned.plan.ok_or("unsupported probe")? {
            let [l, r] = access.trials[t];
            for i in l..r {
                let a = tokens[i];
                let observed = if tokens.len() % 2 == 0 { a + 1 } else { 0 };
                if readings[i + 1] != observed {
                    return Err("failed prediction during recovery".into());
                }
                tokens.push(a);
                readings.push(observed);
            }
        }
        if !tokens[start..].starts_with(&challenge) || tokens.len() % 2 != 0 {
            return Err("unfulfilled challenge".into());
        }
        followups
            .push(json!({"probe":challenge,"executed":tokens[start..],"through":access.through}));
    }
    let alias = discover(b"ABACA", Some(&[0, 1, 0, 1]), BUDGET)?;
    if !alias.access.as_ref().unwrap().trials.is_empty() {
        return Err("mistook a repeated reading for a shared return".into());
    }
    let raw: Vec<_> = (0..4097).map(|i| i % 2).collect();
    let passive = discover(&raw, None, BUDGET)?.access.unwrap();
    let previous = induction::extremes(&raw)?;
    if previous[0].states.iter().max().map(|s| s + 1) != Some(passive.minimum)
        || passive.through != Some(raw.len() - 1)
    {
        return Err("wrong autonomous orbit".into());
    }
    Ok(json!({
        "readings":readings[..13],"attempts":tokens[..12],"initial":initial,
        "spontaneous":spontaneous()?,
        "free_source_excludes_probe":excludes,"controlled_followups":followups,
        "external_resets":0,"coverage":coverage()?,"ambiguous":alias,
        "autonomous":{"readings":raw.len(),"minimum":passive.minimum,"through":passive.through,
            "extremes":sample(10,||induction::extremes(&raw))?,
            "renewal":sample(10,||discover(&raw,None,BUDGET))?},
        "timing":timing
    }))
}
