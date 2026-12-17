//! Ask whether identifying states in transfer::measure also identifies
//! different actions. A comparison always uses the same starting point
//! for both words. No distinguished initial state or matching alphabet.
use super::{charge, measure, validate_tables, System, Test};
use crate::{finite::Machine, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Serialize)]
pub struct Inspection {
    pub finished: bool,
    pub classes: Vec<Vec<usize>>,
    pub audits: Vec<Audit>,
}

/// Two words with different raw effects and identical measured effects.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Witness {
    pub words: Test,
    pub start: usize,
    pub endpoints: [usize; 2],
}

/// A fresh comparison that separates a collision missed by all earlier
/// comparisons. Each target letter is replaced by one reference word.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub collision: Witness,
    pub start: usize,
    pub images: Vec<Vec<usize>>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Each row contains all target endpoints followed by the probe
    /// endpoints. Its measured projection determines the entire row.
    Recovered(Machine<Vec<usize>>),
    /// The two words agree under *every* substitution in the reference.
    Obstruction(Witness),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Audit {
    pub target: usize,
    pub reference: usize,
    pub probes: Vec<Probe>,
    pub verdict: Verdict,
}

struct Trial<'a> {
    target: &'a System,
    classes: &'a [usize],
    reference: &'a System,
    probes: &'a [Probe],
}

impl Trial<'_> {
    fn origin(&self) -> Vec<usize> {
        (0..self.target.len())
            .chain(self.probes.iter().map(|p| p.start))
            .collect()
    }

    fn signature(&self, row: &[usize]) -> Vec<usize> {
        let (raw, readings) = row.split_at(self.target.len());
        raw.iter()
            .map(|&x| self.classes[x])
            .chain(readings.iter().copied())
            .collect()
    }

    fn step(&self, row: &[usize], a: usize, budget: &mut usize) -> Option<Vec<usize>> {
        charge(budget, row.len())?;
        let (raw, readings) = row.split_at(self.target.len());
        let mut next = Vec::with_capacity(row.len());
        next.extend(raw.iter().map(|&x| self.target[x][a]));
        for (p, &x) in self.probes.iter().zip(readings) {
            charge(budget, p.images[a].len())?;
            next.push(run(self.reference, x, &p.images[a]));
        }
        Some(next)
    }

    // Breadth first on signatures. Prefixing both sides of any endpoint
    // test by the same letter proves stability of the original classes.
    // Thus equal signatures stay equal under arbitrary continuations.
    fn search(&self, budget: &mut usize) -> Option<Verdict> {
        let mut rows = vec![self.origin()];
        let mut seen = HashMap::from([(self.signature(&rows[0]), 0)]);
        let mut parent = vec![None];
        let mut next = vec![];
        while next.len() < rows.len() {
            let i = next.len();
            let mut edges = vec![];
            for a in 0..self.target[0].len() {
                let row = self.step(&rows[i], a, budget)?;
                let j = *seen.entry(self.signature(&row)).or_insert(rows.len());
                if j == rows.len() {
                    rows.push(row);
                    parent.push(Some((i, a)));
                } else if let Some(start) = rows[j].iter().zip(&row).position(|(x, y)| x != y) {
                    let mut right = word(&parent, i, budget)?;
                    right.push(a);
                    return Some(Verdict::Obstruction(Witness {
                        words: [word(&parent, j, budget)?, right],
                        start,
                        endpoints: [rows[j][start], row[start]],
                    }));
                }
                edges.push(j);
            }
            next.push(edges);
        }
        Some(Verdict::Recovered(Machine {
            start: 0,
            next,
            out: rows,
        }))
    }
}

// Enumerate effects before imposing any measurement. The raw signature
// makes a collision impossible, so no probes or reference search are used.
pub(super) fn effect_graph(table: &System, budget: &mut usize) -> Option<System> {
    charge(budget, table.len())?;
    let classes: Vec<_> = (0..table.len()).collect();
    let trial = Trial {
        target: table,
        classes: &classes,
        reference: table,
        probes: &[],
    };
    let Verdict::Recovered(graph) = trial.search(budget)? else {
        unreachable!("the raw signature is the entire row")
    };
    Some(graph.next)
}

fn run(table: &System, x: usize, word: &[usize]) -> usize {
    word.iter().fold(x, |y, &a| table[y][a])
}

type Graph = Machine<Vec<usize>>;
type Parent = Option<(usize, usize)>;

fn word(parent: &[Parent], mut at: usize, budget: &mut usize) -> Option<Vec<usize>> {
    let mut w = vec![];
    while let Some((p, a)) = parent[at] {
        charge(budget, 1)?;
        w.push(a);
        at = p;
    }
    w.reverse();
    Some(w)
}

// Would this probe distinguish two words that already have *identical*
// raw effects? If every target effect gets just one reference endpoint,
// the added comparison requires no extra history.
fn respects_equalities(target: &Graph, reference: &Graph, ids: &[usize], start: usize) -> bool {
    let mut image = vec![start];
    // Graph rows are discovered in breadth-first order, from row 0.
    for (i, edges) in target.next.iter().enumerate() {
        for (a, &j) in edges.iter().enumerate() {
            let y = reference.out[ids[a]][image[i]];
            if j == image.len() {
                image.push(y);
            } else if image[j] != y {
                return false;
            }
        }
    }
    true
}

// Each self-audit has already generated all effects of reference
// words, including the empty word. Enumerate substitutions by effect.
// A failed search is conclusive only in the unrestricted mode.
fn substitution(
    reference: &Graph,
    n: usize,
    width: usize,
    words: &Test,
    preserve: Option<&Graph>,
    budget: &mut usize,
) -> Option<Option<(usize, Vec<usize>)>> {
    let mut used: Vec<_> = if preserve.is_some() {
        (0..width).collect()
    } else {
        words.iter().flatten().copied().collect()
    };
    used.sort_unstable();
    used.dedup();
    let mut ids = vec![0; width];
    loop {
        for x in 0..n {
            charge(budget, 1 + words[0].len() + words[1].len())?;
            let end = |w: &[usize]| w.iter().fold(x, |y, &a| reference.out[ids[a]][y]);
            if end(&words[0]) == end(&words[1]) {
                continue;
            }
            if let Some(target) = preserve {
                charge(budget, target.next.len().checked_mul(width)?)?;
                if !respects_equalities(target, reference, &ids, x) {
                    continue;
                }
            }
            return Some(Some((x, ids)));
        }
        let mut carry = true;
        for &a in &used {
            ids[a] += 1;
            if ids[a] < reference.out.len() {
                carry = false;
                break;
            }
            ids[a] = 0;
        }
        if carry {
            return Some(None);
        }
    }
}

fn inspect(
    tables: &[System],
    target: usize,
    reference: usize,
    classes: &[usize],
    basis: Option<(&Graph, &Graph, &[Parent])>,
    budget: &mut usize,
) -> Option<Audit> {
    let t = &tables[target];
    let r = &tables[reference];
    let width = t[0].len();
    let mut probes = vec![];
    let mut compact = true;
    let verdict = loop {
        let trial = Trial {
            target: t,
            reference: r,
            classes,
            probes: &probes,
        };
        let v = trial.search(budget)?;
        let Verdict::Obstruction(collision) = v else {
            break v;
        };
        charge(budget, width)?;
        let (start, images) = if let Some((raw, other, parents)) = basis {
            let Some(first) = substitution(other, r.len(), width, &collision.words, None, budget)?
            else {
                break Verdict::Obstruction(collision);
            };
            // Once a probe needs to split a raw effect, adding more
            // probes cannot undo that split. Stop seeking a compact fit.
            let mut chosen = first;
            if compact {
                let allowance = *budget / 2;
                let mut left = allowance;
                let preferred = substitution(
                    other,
                    r.len(),
                    width,
                    &collision.words,
                    Some(raw),
                    &mut left,
                );
                charge(budget, allowance - left)?;
                match preferred.flatten() {
                    Some(probe) => chosen = probe,
                    None => compact = false,
                }
            }
            let (start, ids) = chosen;
            let images = ids
                .into_iter()
                .map(|i| word(parents, i, budget))
                .collect::<Option<_>>()?;
            (start, images)
        } else {
            (collision.start, (0..width).map(|a| vec![a]).collect())
        };
        probes.push(Probe {
            collision,
            start,
            images,
        });
    };
    Some(Audit {
        target,
        reference,
        probes,
        verdict,
    })
}

/// Challenge the finest measurements used by transfer discovery. First
/// repair each system from its own collisions. Then try each other
/// system as a source of tests, without a proposed action alignment.
pub fn audit(systems: &[System], mut budget: usize) -> Result<Inspection> {
    validate_tables(systems)?;
    let mut report = Inspection {
        finished: false,
        classes: vec![],
        audits: vec![],
    };
    for (i, t) in systems.iter().enumerate() {
        let Some((classes, _)) = measure(t, &mut budget) else {
            return Ok(report);
        };
        let Some(a) = inspect(systems, i, i, &classes, None, &mut budget) else {
            return Ok(report);
        };
        report.classes.push(classes);
        report.audits.push(a);
    }
    let mut pairs = vec![];
    report.finished = compare(&report, systems, &mut pairs, &mut budget).is_some();
    report.audits.extend(pairs);
    Ok(report)
}

fn compare(
    report: &Inspection,
    systems: &[System],
    pairs: &mut Vec<Audit>,
    budget: &mut usize,
) -> Option<()> {
    for (reference, a) in report.audits.iter().enumerate() {
        let Verdict::Recovered(other) = &a.verdict else {
            unreachable!("a system separates its own collisions")
        };
        if systems.len() == 1 {
            break;
        }
        charge(
            budget,
            other.out.len().checked_mul(systems[reference][0].len())?,
        )?;
        let mut parent = vec![None; other.out.len()];
        for (i, edges) in other.next.iter().enumerate() {
            for (a, &j) in edges.iter().enumerate() {
                if j != 0 && parent[j].is_none() {
                    parent[j] = Some((i, a));
                }
            }
        }
        for (target, t) in report.audits.iter().enumerate() {
            if target == reference {
                continue;
            }
            let Verdict::Recovered(raw) = &t.verdict else {
                unreachable!()
            };
            pairs.push(inspect(
                systems,
                target,
                reference,
                &report.classes[target],
                Some((raw, other, &parent)),
                budget,
            )?);
        }
    }
    Some(())
}

impl Trial<'_> {
    // Replay the supplied pair directly, without searching through words.
    fn hidden(&self, w: &Witness, budget: &mut usize) -> Option<bool> {
        let n = self.target.len();
        if w.start >= n || w.words.iter().flatten().any(|&a| a >= self.target[0].len()) {
            return Some(false);
        }
        let mut ends = [self.origin(), self.origin()];
        for (row, word) in ends.iter_mut().zip(&w.words) {
            for &a in word {
                *row = self.step(row, a, budget)?;
            }
        }
        Some(
            w.endpoints[0] != w.endpoints[1]
                && w.endpoints == [ends[0][w.start], ends[1][w.start]]
                && self.signature(&ends[0]) == self.signature(&ends[1]),
        )
    }

    // Starting at the empty word, every extension stays inside the
    // certificate, with just one possible raw effect per signature.
    fn closed(&self, m: &Machine<Vec<usize>>, budget: &mut usize) -> Option<bool> {
        if m.alphabet().ok() != Some(self.target[0].len()) || m.out[m.start] != self.origin() {
            return Some(false);
        }
        let mut seen = HashSet::new();
        let mut reached = vec![false; m.out.len()];
        reached[m.start] = true;
        let mut pending = vec![m.start];
        while let Some(i) = pending.pop() {
            let row = &m.out[i];
            if !seen.insert(self.signature(row)) {
                return Some(false);
            }
            for (a, &j) in m.next[i].iter().enumerate() {
                if self.step(row, a, budget)? != m.out[j] {
                    return Some(false);
                }
                if !reached[j] {
                    reached[j] = true;
                    pending.push(j);
                }
            }
        }
        Some(seen.len() == m.out.len())
    }
}

impl Audit {
    /// Validate the collisions and every claimed repair, then check
    /// closure or all word substitutions. None means insufficient budget.
    pub fn check(&self, systems: &[System], mut budget: usize) -> Result<Option<bool>> {
        validate_tables(systems)?;
        let t = systems.get(self.target).ok_or("unknown target")?;
        let r = systems.get(self.reference).ok_or("unknown reference")?;
        Ok(self.replay(t, r, &mut budget))
    }

    fn replay(&self, t: &System, r: &System, budget: &mut usize) -> Option<bool> {
        let (classes, _) = measure(t, budget)?;
        let mut trial = Trial {
            target: t,
            reference: r,
            classes: &classes,
            probes: &[],
        };
        for (i, p) in self.probes.iter().enumerate() {
            if p.start >= r.len()
                || p.images.len() != t[0].len()
                || p.images.iter().flatten().any(|&a| a >= r[0].len())
                || !trial.hidden(&p.collision, budget)?
            {
                return Some(false);
            }
            let mut endpoints = [p.start; 2];
            for (end, word) in endpoints.iter_mut().zip(&p.collision.words) {
                for &a in word {
                    charge(budget, p.images[a].len())?;
                    *end = run(r, *end, &p.images[a]);
                }
            }
            if endpoints[0] == endpoints[1] {
                return Some(false);
            }
            trial.probes = &self.probes[..=i];
        }
        match &self.verdict {
            Verdict::Recovered(m) => trial.closed(m, budget),
            Verdict::Obstruction(w) => {
                if !trial.hidden(w, budget)? {
                    return Some(false);
                }
                // Recreate only the reference word effects. Distinct
                // raw endpoints may never merge in this closure.
                let ids: Vec<_> = (0..r.len()).collect();
                let full = Trial {
                    target: r,
                    reference: r,
                    probes: &[],
                    classes: &ids,
                };
                let Verdict::Recovered(m) = full.search(budget)? else {
                    return Some(false);
                };
                Some(substitution(&m, r.len(), t[0].len(), &w.words, None, budget)?.is_none())
            }
        }
    }
}
