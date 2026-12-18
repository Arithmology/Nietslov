//! Invent a stronger run when an independent position is too wide to sample.
//! All children are direct searches. Only a proof of the input may escape.
use super::{discover_with, distances, run_rows, Certificate, Discovery, Problem, Round};
use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    #[default]
    Auto,
    /// The original planner, also used to solve each child.
    Direct,
    /// Try just the first feasible unit extension.
    Nearest,
    /// Try arbitrary padding in length and lexicographic order.
    Blind,
    /// Allow unit extensions but no redistribution of terms.
    Extend,
}

#[derive(Default, Debug, Serialize)]
pub struct Auxiliary {
    /// Positions exceeding the direct sampler's term capacity.
    pub blocked: Vec<usize>,
    pub proposals: usize,
    pub residue_rejections: usize,
    pub capacity_rejections: usize,
    pub attempts: Vec<Attempt>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Unknown,
    Rejected,
    Budget,
    Verified,
}

#[derive(Debug, Serialize)]
pub struct Attempt {
    pub question: Problem,
    pub offset: usize,
    /// Source and destination rows in the child, if an odd power crosses the equality.
    pub transfer: Option<[usize; 2]>,
    pub moved_index: Option<usize>,
    pub reused: bool,
    pub work: usize,
    pub rounds: Vec<Round>,
    pub outcome: Outcome,
}

// A run may need more than two terms at a position, yet the same
// difference of sums may be searchable after moving an odd power.
// Record the reverse move. With two nonempty rows of capacity two,
// at most one term can cross.
fn question(
    power: u32,
    counts: &[usize],
    strategy: Strategy,
) -> Option<(Problem, Option<[usize; 2]>)> {
    let run = Problem::Run {
        power,
        counts: counts.to_vec(),
    };
    let roots = run.plan();
    if roots.len() > 2 {
        return None;
    }
    if roots.iter().all(|&(_, width)| width <= 2) {
        return Some((run, None));
    }
    let &[(i, a), (j, b)] = roots.as_slice() else {
        return None;
    };
    if strategy != Strategy::Auto || power % 2 == 0 || a + b > 4 {
        return None;
    }
    // The only remaining split is 1+3 or 3+1. Rebalance to 2+2,
    // then derive each intervening count by the same unit rule.
    let (from, to) = if a < b { (i, j) } else { (j, i) };
    let balanced: Vec<_> = (0..counts.len())
        .map(|k| 2 + i.abs_diff(k).min(j.abs_diff(k)))
        .collect();
    if balanced.iter().any(|&v| v > 4) {
        return None;
    }
    Some((
        Problem::Run {
            power,
            counts: balanced,
        },
        Some([from, to]),
    ))
}

fn project(
    padded: &[usize],
    offset: usize,
    target: &[usize],
    cert: &Certificate,
    transfer: Option<[usize; 2]>,
    work: &mut usize,
    budget: usize,
) -> Option<(Certificate, Option<usize>)> {
    let power = cert.problem.power();
    let problem = Problem::Run {
        power,
        counts: target.to_vec(),
    };
    let take = |rows: &[Vec<_>]| rows[offset..offset + target.len()].to_vec();
    let mut lifted = Certificate {
        problem,
        rows: vec![],
        step: cert.step,
        modulus: cert.modulus,
        measure: 0,
    };
    if let Some([from, to]) = transfer {
        let plan = Problem::Run {
            power,
            counts: padded.to_vec(),
        }
        .plan();
        for index in (0..cert.rows[from].len()).rev() {
            if *work == budget {
                break;
            }
            *work += 1;
            let mut left = cert.rows[from].clone();
            let mut right = cert.rows[to].clone();
            right.push(left.remove(index).map(|v| -v));
            let rows = run_rows(padded, power, &plan, |k, _| {
                if plan[k].0 == from {
                    &left
                } else {
                    &right
                }
            });
            lifted.rows = take(&rows);
            if lifted.verify() {
                return Some((lifted, Some(index)));
            }
        }
        None
    } else {
        if *work == budget {
            return None;
        }
        *work += 1;
        lifted.rows = take(&cert.rows);
        lifted.verify().then_some((lifted, None))
    }
}

// Each extension must agree with at least one modular lower bound for
// the original request. Compute these short periodic rows just once.
fn contexts(power: u32, counts: &[usize], before: usize, after: usize) -> Vec<Vec<usize>> {
    let mut contexts = Vec::new();
    for m in 2..=16 {
        let d = distances(power, m);
        for start in 0..m {
            if counts
                .iter()
                .enumerate()
                .all(|(i, &n)| d[(start + i) % m] == n)
            {
                let origin = start + m - before % m;
                let row = (0..before + counts.len() + after)
                    .map(|i| d[(origin + i) % m])
                    .collect();
                if !contexts.contains(&row) {
                    contexts.push(row);
                }
            }
        }
    }
    contexts
}

pub(super) fn search(
    power: u32,
    counts: &[usize],
    budget: usize,
    strategy: Strategy,
    result: &mut Discovery,
) -> Result<()> {
    let trace = result.auxiliary.insert(Auxiliary::default());
    trace.blocked = result
        .anchors
        .iter()
        .copied()
        .filter(|&i| counts[i] > 2)
        .collect();
    // If k terms are obtained by extending c terms, the distance is k-c.
    // Even powers can only extend forwards. Prefer the least extra context.
    let before = counts[0] - 1;
    let after = if power % 2 == 1 {
        counts[counts.len() - 1] - 1
    } else {
        0
    };
    let contexts = contexts(power, counts, before, after);
    if contexts.is_empty() {
        trace.residue_rejections = 1;
        trace.proposals = 1;
        result.work = 1;
        return Ok(());
    }
    // Different lifts can ask the same question. Reuse its answer only
    // within this request, and verify every projection independently.
    let mut answers = Vec::<Option<Certificate>>::new();
    for width in 0..=(before + after).min(16 - counts.len()) {
        for offset in (width.saturating_sub(after)..=width.min(before)).rev() {
            let variants = if strategy == Strategy::Blind {
                4usize.pow(width as u32)
            } else {
                1
            };
            let mut padded = vec![0; counts.len() + width];
            let end = offset + counts.len();
            padded[offset..end].copy_from_slice(counts);
            for mut variant in 0..variants {
                if result.work == budget {
                    return Ok(());
                }
                trace.proposals += 1;
                result.work += 1;
                for i in (0..offset).chain(end..padded.len()).rev() {
                    padded[i] = if strategy == Strategy::Blind {
                        let n = 1 + variant % 4;
                        variant /= 4;
                        n
                    } else if i < offset {
                        counts[0] - (offset - i)
                    } else {
                        counts[counts.len() - 1] - (i - end + 1)
                    };
                }
                let start = before - offset;
                if !contexts
                    .iter()
                    .any(|row| row[start..start + padded.len()] == padded)
                {
                    trace.residue_rejections += 1;
                    continue;
                }
                let Some((question, transfer)) = question(power, &padded, strategy) else {
                    trace.capacity_rejections += 1;
                    continue;
                };
                if result.work == budget {
                    return Ok(());
                }
                let begin = result.work;
                let previous = trace.attempts.iter().position(|a| a.question == question);
                let (answer, rounds) = if let Some(i) = previous {
                    (answers[i].clone(), vec![])
                } else {
                    let child = discover_with(&question, budget - result.work, Strategy::Direct)?;
                    result.work += child.work;
                    (child.certificate, child.rounds)
                };
                let mut moved_index = None;
                let outcome = if let Some(c) = &answer {
                    if let Some((lifted, index)) = project(
                        &padded,
                        offset,
                        counts,
                        c,
                        transfer,
                        &mut result.work,
                        budget,
                    ) {
                        result.certificate = Some(lifted);
                        moved_index = index;
                        Outcome::Verified
                    } else if result.work == budget {
                        Outcome::Budget
                    } else {
                        Outcome::Rejected
                    }
                } else {
                    Outcome::Unknown
                };
                answers.push(answer);
                trace.attempts.push(Attempt {
                    question,
                    offset,
                    transfer,
                    moved_index,
                    work: result.work - begin,
                    reused: previous.is_some(),
                    rounds,
                    outcome,
                });
                if result.certificate.is_some() || strategy == Strategy::Nearest {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}
