//! Recover reusable trials from one ongoing history. No initial state,
//! trial boundaries or restart operation are supplied.
use crate::{
    induction::{encode, orbit, suffix_matches},
    interactions::{self, Discovery, Trial},
    Result,
};
use num_integer::Integer;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::Hash;

#[derive(Debug, Serialize)]
pub struct Obstruction {
    /// A compatible assignment to the observed positions, in first-use order.
    pub states: Vec<usize>,
    /// Trial indices, followed from the current (last) position.
    pub schedule: Vec<usize>,
    /// Index of the first failed step in the original trial.
    pub step: usize,
    /// Position with the conflicting reading, or None for an unobserved edge.
    pub observed: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct Access {
    pub minimum: usize,
    pub models: usize,
    /// Positions identified with the last one in every smallest realization.
    pub visits: Vec<usize>,
    /// Representative [start, end] positions. Steps exclude end.
    pub trials: Vec<[usize; 2]>,
    pub order: Vec<usize>,
    /// A shortest schedule absent from the observed order.
    pub challenge: Option<Vec<usize>>,
    /// Inclusive state count through which every schedule is supported.
    pub through: Option<usize>,
    pub obstruction: Option<Obstruction>,
}

#[derive(Serialize)]
pub struct Report<T> {
    pub finished: bool,
    /// None means even the minimum layer could not be completed.
    pub access: Option<Access>,
    pub learning: Option<Learning<T>>,
}

struct Trace<'a> {
    colors: Vec<usize>,
    attempts: &'a [usize],
    distinct: usize,
}

type Edges = HashMap<(usize, usize), usize>;

// Enumerate deterministic partial machines without allocating unobserved
// transitions. A known source and attempt force the entire next choice.
// Fresh states are named on first visit, so renamings never branch.
impl Trace<'_> {
    fn layer(
        &self,
        limit: usize,
        budget: &mut usize,
        mut inspect: impl FnMut(&[usize], &Edges, &mut usize) -> Option<bool>,
    ) -> Option<()> {
        let n = self.colors.len();
        let mut states = vec![0];
        let mut first = vec![0];
        let mut by_color = vec![vec![]; self.distinct];
        by_color[0].push(0);
        let mut unseen = self.distinct - 1;
        let mut rules = Edges::new();
        // Eagerly try reuse before allocating a state of the same color.
        let mut cursor = vec![0; n];
        let mut defined = vec![false; n];
        loop {
            let i = states.len();
            *budget = budget.checked_sub(1)?;
            if i == n {
                if first.len() == limit && inspect(&states, &rules, budget)? {
                    return Some(());
                }
            } else if first.len() + (n - i) >= limit {
                let key = (states[i - 1], self.attempts[i - 1]);
                let c = self.colors[i];
                let j = cursor[i];
                if let Some(&target) = rules.get(&key) {
                    if j == 0 && self.colors[target] == c {
                        cursor[i] = 1;
                        states.push(states[target]);
                        continue;
                    }
                } else {
                    let names = &mut by_color[c];
                    if j < names.len()
                        || (j == names.len() && (names.is_empty() || first.len() + unseen < limit))
                    {
                        if j == names.len() {
                            unseen -= usize::from(names.is_empty());
                            names.push(first.len());
                            first.push(i);
                        }
                        cursor[i] += 1;
                        states.push(names[j]);
                        rules.insert(key, i);
                        defined[i] = true;
                        continue;
                    }
                }
            }
            if i == 1 {
                return Some(());
            }
            let at = i - 1;
            states.pop();
            if i < n {
                cursor[i] = 0;
            }
            if defined[at] {
                rules.remove(&(states[at - 1], self.attempts[at - 1]));
                defined[at] = false;
            }
            if first.last() == Some(&at) {
                let names = &mut by_color[self.colors[at]];
                first.pop();
                names.pop();
                unseen += usize::from(names.is_empty());
            }
        }
    }

    // Explore the closure of *trial boundaries*. The hidden state may
    // change on every trial. Only the observed consequences must recur.
    fn challenge(
        &self,
        trials: &[[usize; 2]],
        states: &[usize],
        rules: &Edges,
        budget: &mut usize,
    ) -> Option<Option<Obstruction>> {
        let start = *states.last()?;
        let mut queue = VecDeque::from([start]);
        let mut parent = HashMap::from([(start, None)]);
        while let Some(q) = queue.pop_front() {
            for (id, &[l, r]) in trials.iter().enumerate() {
                let mut x = q;
                for step in l..r {
                    *budget = budget.checked_sub(1)?;
                    let observed = rules.get(&(x, self.attempts[step])).copied();
                    if let Some(p) = observed.filter(|&p| self.colors[p] == self.colors[step + 1]) {
                        x = states[p];
                    } else {
                        let mut schedule = vec![id];
                        let mut at = q;
                        while let Some((prev, letter)) = parent[&at] {
                            schedule.push(letter);
                            at = prev;
                        }
                        schedule.reverse();
                        return Some(Some(Obstruction {
                            states: states.to_vec(),
                            schedule,
                            step,
                            observed,
                        }));
                    }
                }
                parent.entry(x).or_insert_with(|| {
                    queue.push_back(x);
                    Some((q, id))
                });
            }
        }
        Some(None)
    }
}

// Encode consecutive intervals once, retaining the positions as evidence.
fn episodes(visits: &[usize], attempts: &[usize]) -> (Vec<[usize; 2]>, Vec<usize>) {
    let mut ids = HashMap::new();
    let mut trials = Vec::new();
    let order = visits
        .windows(2)
        .map(|p| {
            *ids.entry(&attempts[p[0]..p[1]]).or_insert_with(|| {
                trials.push([p[0], p[1]]);
                trials.len() - 1
            })
        })
        .collect();
    (trials, order)
}

// At each depth only observed words can have all their extensions present.
// With at least two trials a missing word occurs by logarithmic depth.
fn missing(order: &[usize], width: usize) -> Vec<usize> {
    if width == 1 {
        return vec![0; order.len() + 1];
    }
    for len in 1..=order.len() {
        let mut following = BTreeMap::new();
        for word in order.windows(len) {
            following.entry(word).or_insert_with(Vec::new);
        }
        for word in order.windows(len + 1) {
            following.get_mut(&word[..len]).unwrap().push(word[len]);
        }
        for (prefix, mut letters) in following {
            letters.sort_unstable();
            letters.dedup();
            if letters.len() < width {
                let a = letters
                    .iter()
                    .enumerate()
                    .position(|(i, &v)| i != v)
                    .unwrap_or(letters.len());
                let mut word = prefix.to_vec();
                word.push(a);
                return word;
            }
        }
    }
    unreachable!("a finite trace omits some continuation")
}

#[derive(Serialize)]
pub struct Learning<T> {
    /// Actual [start, end] observations supplied to the trial learner.
    pub evidence: Vec<[usize; 2]>,
    pub inference: Discovery<T>,
    /// Trial indices realizing the requested prefix and returning.
    pub plan: Option<Vec<usize>>,
}

// First-return words are prefix-free: a proper prefix returning in
// every minimum fit would have created an intervening visit.
fn plan(trials: &[[usize; 2]], steps: &[usize], mut word: &[usize]) -> Option<Vec<usize>> {
    let mut schedule = Vec::new();
    while !word.is_empty() {
        let (id, &[l, r]) = trials
            .iter()
            .enumerate()
            .filter(|(_, span)| {
                let w = &steps[span[0]..span[1]];
                word.starts_with(w) || w.starts_with(word)
            })
            .min_by_key(|(_, span)| span[1] - span[0])?;
        schedule.push(id);
        word = &word[(r - l).min(word.len())..];
    }
    Some(schedule)
}

// Check every observed prefix from every shared visit. For each state
// retain the first mismatch along the suffix beginning at this step.
fn mismatch<T: Eq>(
    access: &Access,
    readings: &[T],
    steps: &[usize],
    machine: &crate::finite::Machine<T>,
    actions: &[Vec<usize>],
) -> Option<[usize; 2]> {
    let columns: HashMap<_, _> = actions
        .iter()
        .enumerate()
        .flat_map(|(j, group)| group.iter().map(move |&x| (x, j)))
        .collect();
    let mut next = vec![None; machine.out.len()];
    let mut here = next.clone();
    let mut visits = access.visits.iter().rev().skip(1).peekable();
    for i in (access.visits[0]..steps.len()).rev() {
        let a = columns[&steps[i]];
        for (q, cell) in here.iter_mut().enumerate() {
            let dest = machine.next[q][a];
            *cell = if machine.out[dest] == readings[i + 1] {
                next[dest]
            } else {
                Some(i + 1)
            };
        }
        if visits.next_if_eq(&&i).is_some() {
            if let Some(end) = here[machine.start] {
                return Some([i, end]);
            }
        }
        std::mem::swap(&mut here, &mut next);
    }
    None
}

// Use genuine prefixes at shared visits. Predictions never become data.
// Charge each refit its total input length, including the trace scan.
fn learn<T: Eq + Hash + Clone>(
    access: &Access,
    readings: &[T],
    steps: &[usize],
    mut budget: usize,
) -> Result<Option<Learning<T>>> {
    let mut evidence = access.trials.clone();
    evidence.push([access.visits[0]; 2]);
    let sample = |[l, r]: [usize; 2]| Trial {
        word: steps[l..r].to_vec(),
        reading: readings[r].clone(),
        permission: None,
    };
    let mut trials: Vec<_> = evidence.iter().copied().map(sample).collect();
    let mut cost = readings.len() + trials.iter().map(|t| t.word.len()).sum::<usize>();
    while cost <= budget {
        budget -= cost;
        let inference = interactions::discover(&trials)?;
        let word = match &inference {
            Discovery::Ask { word, .. } => word,
            Discovery::Hypothesis {
                machine,
                actions,
                challenge,
                ..
            } => {
                let checks = readings.len().saturating_mul(machine.out.len());
                if checks > budget {
                    return Ok(None);
                }
                budget -= checks;
                if let Some(span) = mismatch(access, readings, steps, machine, actions) {
                    cost += span[1] - span[0];
                    evidence.push(span);
                    trials.push(sample(span));
                    continue;
                }
                challenge
            }
            Discovery::NeedAttempt => return Ok(None),
        };
        let Some(&l) = access
            .visits
            .iter()
            .find(|&&i| steps[i..].starts_with(word))
        else {
            let plan = plan(&access.trials, steps, word);
            return Ok(Some(Learning {
                evidence,
                inference,
                plan,
            }));
        };
        cost += word.len();
        let span = [l, l + word.len()];
        evidence.push(span);
        trials.push(sample(span));
    }
    Ok(None)
}

/// With no recorded attempts, study autonomous evolution by one step.
/// Otherwise each gap carries its observed opaque attempt ID. No ability
/// to cause a step follows from its occurrence.
pub fn discover<T: Eq + Hash + Clone>(
    readings: &[T],
    attempts: Option<&[usize]>,
    budget: usize,
) -> Result<Report<T>> {
    let n = readings.len();
    if n == 0 || attempts.is_some_and(|a| a.len() != n - 1) {
        return Err("expected a nonempty record and one attempt per gap if supplied".into());
    }
    if budget < n {
        return Ok(Report {
            finished: false,
            access: None,
            learning: None,
        });
    }
    let (mut finished, access) = fit(readings, attempts, budget);
    let mut learning = None;
    if let (Some(a), Some(steps)) = (&access, attempts) {
        if !a.trials.is_empty() {
            learning = learn(a, readings, steps, budget)?;
            finished &= learning.is_some();
        }
    }
    Ok(Report {
        finished,
        access,
        learning,
    })
}

fn fit<T: Eq + Hash>(
    readings: &[T],
    attempts: Option<&[usize]>,
    mut budget: usize,
) -> (bool, Option<Access>) {
    let n = readings.len();
    let Some(attempts) = attempts.filter(|a| a.windows(2).any(|p| p[0] != p[1])) else {
        return (true, Some(autonomous(readings)));
    };
    let (colors, distinct) = encode(readings);
    let trace = Trace {
        colors,
        attempts,
        distinct,
    };
    for minimum in distinct..=n {
        let mut visits: Vec<_> = (0..n).collect();
        let mut models = 0;
        let done = trace.layer(minimum, &mut budget, |states, _, _| {
            models += 1;
            visits.retain(|&i| states[i] == states[n - 1]);
            Some(false)
        });
        if done.is_none() {
            return (false, None);
        }
        if models == 0 {
            continue;
        }
        let (trials, order) = episodes(&visits, attempts);
        let challenge = (!trials.is_empty()).then(|| missing(&order, trials.len()));
        let mut access = Access {
            minimum,
            models,
            visits,
            trials,
            order,
            challenge,
            through: None,
            obstruction: None,
        };
        // At the minimum, each trial returns to its very same source
        // in every fit. Larger fits need only reproduce all responses.
        if !access.trials.is_empty() {
            access.through = Some(minimum);
            for size in minimum + 1..=n {
                let done = trace.layer(size, &mut budget, |states, rules, remaining| {
                    access.obstruction =
                        trace.challenge(&access.trials, states, rules, remaining)?;
                    Some(access.obstruction.is_some())
                });
                if done.is_none() {
                    return (false, Some(access));
                }
                if access.obstruction.is_some() {
                    break;
                }
                access.through = Some(size);
            }
        }
        return (true, Some(access));
    }
    unreachable!("a state per position always fits")
}

// With a single step type, k visited states force a periodic tail as
// soon as k < n. A period d is possible iff z[d] >= n-k. The longest
// match therefore gives *all* smallest orbits without enumerating them.
fn autonomous<T: Eq>(readings: &[T]) -> Access {
    let n = readings.len();
    let z = suffix_matches(readings);
    let longest = *z.iter().max().unwrap();
    let minimum = n - longest;
    let mut result = Access {
        minimum,
        models: 1,
        visits: vec![n - 1],
        trials: vec![],
        order: vec![],
        challenge: None,
        through: None,
        obstruction: None,
    };
    if longest == 0 {
        return result;
    }
    let mut stride: usize = 1;
    let mut lower = 0;
    result.models = 0;
    for (d, &matched) in z.iter().enumerate().skip(1) {
        if matched == longest {
            result.models += 1;
            lower = lower.max(minimum - d);
            stride = (stride / stride.gcd(&d)).saturating_mul(d).min(n);
        }
    }
    // A shared visit must be on every cycle and a whole number of
    // revolutions behind the current position in every smallest orbit.
    let repeats = (n - 1 - lower) / stride;
    if repeats == 0 {
        return result;
    }
    result.visits = (0..=repeats).rev().map(|j| n - 1 - j * stride).collect();
    let start = result.visits[0];
    result.trials.push([start, start + stride]);
    result.order = vec![0; repeats];
    result.challenge = Some(vec![0; repeats + 1]);

    // A competing cycle gives the same infinite readings iff its length
    // is a multiple of the primitive period and its whole block matches
    // the same periodic suffix. Pick the earliest possible dissent.
    let primitive = (1..stride)
        .find(|&d| stride % d == 0 && z[d] >= stride - d)
        .unwrap_or(stride);
    let extent = stride + z[stride];
    let d = (1..n)
        .filter(|&j| j % primitive != 0 || j > extent)
        .max_by_key(|&j| z[j])
        .unwrap_or(0);
    let k = n - z[d];
    result.through = Some(k - 1);
    let states = orbit(n, k, d);
    let (mut offset, mut observed) = (0, None);
    if k < n {
        // Agreement over one block of each length would make both
        // periodic tails identical. The first mismatch is within that sum.
        for j in 0..stride + d {
            let at = n - d + j % d;
            if readings[at] != readings[start + 1 + j % stride] {
                offset = j;
                observed = Some(at);
                break;
            }
        }
        debug_assert!(observed.is_some());
    }
    result.obstruction = Some(Obstruction {
        states,
        schedule: vec![0; 1 + offset / stride],
        step: start + offset % stride,
        observed,
    });
    result
}
