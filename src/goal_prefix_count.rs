//! Count finite assignments with bounds on overlapping partial sums.
//! A prefix that no later comparison extends can be forgotten immediately.
use super::{
    cover::Cover, model, values, Answer, Goal, IndexTrial, Problem, Result, Trial, BAD, LIMIT,
};
use crate::Nat;
use indexmap::{IndexMap, IndexSet};
use std::collections::{hash_map::Entry, BTreeMap, HashMap};

pub(super) fn charge(left: &mut usize, amount: usize) -> Result<()> {
    *left = left.checked_sub(amount).ok_or("budget exhausted")?;
    Ok(())
}

struct Sum {
    axis: usize,
    parent: Option<usize>,
    last: usize,
    lo: i64,
    hi: i64,
}

pub(in crate::goal) struct Prefixes {
    domains: Vec<Vec<i32>>,
    pub(super) cover: Option<Cover>,
    sums: Vec<Sum>,
    stages: Vec<Vec<usize>>,
}

// Accept only independent positions and conjunctions of sums of distinct
// names. Every input comparison intersects an interval. Preserve repeated
// domain entries as separate choices. No branch can discard a predicate.
pub(in crate::goal::input) fn read(body: &str, large: bool) -> Result<Problem> {
    let (facts, goal) = body.rsplit_once(';').ok_or(BAD)?;
    if goal.trim() != "count" {
        return Err(BAD.into());
    }
    let mut names = IndexSet::new();
    let mut domains = Vec::new();
    let mut bounds = BTreeMap::new();
    let mut atoms = 0;
    let mut strict = false;
    for s in facts.split(';').map(str::trim) {
        if let Some(tests) = s.strip_prefix("where ") {
            for atom in tests.split('&') {
                atoms += 1;
                if atoms > 16384 {
                    return Err(LIMIT.into());
                }
                let (lhs, op, rhs) = [">=", "<=", "=", ">", "<"]
                    .into_iter()
                    .find_map(|op| atom.split_once(op).map(|(a, b)| (a, op, b)))
                    .ok_or(BAD)?;
                let k = i64::from(rhs.trim().parse::<i32>().map_err(|_| BAD)?);
                let mut key = lhs
                    .split('+')
                    .map(|x| names.get_index_of(x.trim()).ok_or(BAD))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                key.sort_unstable();
                if key.windows(2).any(|p| p[0] == p[1]) {
                    return Err(BAD.into());
                }
                let (lo, hi) = bounds.entry(key).or_insert((i64::MIN, i64::MAX));
                strict |= matches!(op, ">" | "<");
                if !matches!(op, "<=" | "<") {
                    *lo = (*lo).max(k + i64::from(op == ">"));
                }
                if !matches!(op, ">=" | ">") {
                    *hi = (*hi).min(k - i64::from(op == "<"));
                }
            }
        } else {
            let (ids, domain) = s.split_once(" in ").ok_or(BAD)?;
            let xs = values(domain.trim())?;
            for id in ids.split(',') {
                let name = model::name(id)?;
                if names.contains(&name) {
                    return Err(BAD.into());
                }
                if names.len() >= 4096 {
                    return Err(LIMIT.into());
                }
                names.insert(name);
                domains.push(xs.clone());
            }
        }
    }
    if domains.is_empty() || bounds.is_empty() {
        return Err(BAD.into());
    }

    let mut p = Problem::observation(
        Goal::Measure,
        names.into_iter().map(str::to_string).collect(),
    );
    // Keep the existing prefix proofs when the input fits. Try
    // incidence on constraints outside that grammar or its limits.
    let edges = super::incidence::Edges::read(&domains, &bounds);
    if strict || atoms > 512 || large && domains.len() <= 256 {
        p.space = Some(super::Plan::Edges(edges.ok_or(LIMIT)?));
        return Ok(p);
    }
    let cover = Cover::compile(&domains, &bounds);
    // The existing graph path handles up to 256 axes on short input.
    // Leave those questions with it, including earlier resource limits.
    if domains.len() > 256 {
        p.space = Some(super::Plan::Cover(cover.ok_or(LIMIT)?));
        return Ok(p);
    }
    if large || domains.len() > 128 {
        return Err(LIMIT.into());
    }
    // Fill gaps in each chain without adding predicates. The projection
    // stores a sum once even when several distinct comparisons extend it.
    for key in bounds.keys().cloned().collect::<Vec<_>>() {
        for j in 1..key.len() {
            bounds
                .entry(key[..j].to_vec())
                .or_insert((i64::MIN, i64::MAX));
            if bounds.len() > 512 {
                p.space = Some(super::Plan::Edges(edges.ok_or(LIMIT)?));
                return Ok(p);
            }
        }
    }
    let mut sums: Vec<Sum> = Vec::new();
    let mut stages = vec![vec![]; domains.len()];
    let mut ids: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    // Lexicographic order places a parent before all its extensions.
    for (key, (lo, hi)) in bounds {
        let (&axis, rest) = key.split_last().ok_or(BAD)?;
        let parent = if rest.is_empty() {
            None
        } else {
            let j = *ids.get(rest).ok_or(BAD)?;
            sums[j].last = sums[j].last.max(axis);
            Some(j)
        };
        ids.insert(key, sums.len());
        stages[axis].push(sums.len());
        sums.push(Sum {
            axis,
            parent,
            last: axis,
            lo,
            hi,
        });
    }
    p.space = Some(super::Plan::Sums(Prefixes {
        cover,
        domains,
        sums,
        stages,
    }));
    Ok(p)
}

impl Prefixes {
    fn live(&self, cut: usize) -> Vec<usize> {
        self.sums
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (s.axis < cut && cut <= s.last).then_some(i))
            .collect()
    }

    // Compile just the touched part of a block. All reads are from earlier
    // stages, so a failed alternative needs no register rollback.
    fn extend(
        &self,
        range: std::ops::Range<usize>,
        regs: &mut [i64],
        out: &[usize],
        leaves: &mut IndexMap<Vec<i64>, u32>,
        left: &mut usize,
    ) -> Result<()> {
        let i = range.start;
        if i == range.end {
            // The product cap bounds each local multiplicity by 64.
            let row = out.iter().map(|&j| regs[j]).collect();
            *leaves.entry(row).or_default() += 1;
            return Ok(());
        }
        charge(left, self.domains[i].len())?;
        'choice: for &x in &self.domains[i] {
            for &j in &self.stages[i] {
                let s = &self.sums[j];
                let v = s.parent.map_or(0, |p| regs[p]) + i64::from(x);
                if v < s.lo || v > s.hi {
                    continue 'choice;
                }
                regs[j] = v;
            }
            self.extend(i + 1..range.end, regs, out, leaves, left)?;
        }
        Ok(())
    }

    pub(super) fn solve(
        &self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut crate::goal::ResourceUsage,
    ) -> Result<Answer> {
        // Up to 64 choices per axis. Allow enough magnitude bytes for
        // every multiplicity, including the endpoint 64^n.
        let state_bytes = |axes: usize, columns: usize| {
            size_of::<(Vec<i64>, Nat)>() + columns * size_of::<i64>() + (6 * axes + 1).div_ceil(8)
        };
        usage.table(state_bytes(0, 0))?;
        let mut weights = IndexMap::from([(Vec::new(), Nat::from(1u8))]);
        let mut regs = vec![0; self.sums.len()];
        let mut visited = 1;
        let mut begin = 0;
        while begin < self.domains.len() && !weights.is_empty() {
            // Bound the local Cartesian product independently of the
            // size of the full space. Cache by the inputs actually read.
            let mut end = begin;
            let mut width = 1;
            while end < self.domains.len() && width * self.domains[end].len() <= 64 {
                width *= self.domains[end].len();
                end += 1;
            }
            let before = self.live(begin);
            let after = self.live(end);
            let changed: Vec<_> = after
                .iter()
                .copied()
                .filter(|&j| self.sums[j].axis >= begin)
                .collect();
            let mut needed: Vec<_> = self.stages[begin..end]
                .iter()
                .flatten()
                .filter_map(|&j| self.sums[j].parent)
                .filter(|&j| self.sums[j].axis < begin)
                .collect();
            needed.sort_unstable();
            needed.dedup();
            let mut cache = HashMap::new();
            let mut next = IndexMap::<Vec<i64>, Nat>::new();
            let mut tables = usage.tables();
            tables.reserve(
                weights
                    .len()
                    .checked_mul(state_bytes(begin, before.len()))
                    .ok_or("table size overflow")?,
            )?;
            let entry_bytes = state_bytes(end, after.len());
            charge(left, weights.len())?;
            for (state, count) in weights {
                for (&j, v) in before.iter().zip(state) {
                    regs[j] = v;
                }
                let key: Vec<_> = needed.iter().map(|&j| regs[j]).collect();
                let outputs = match cache.entry(key) {
                    Entry::Occupied(e) => e.into_mut(),
                    Entry::Vacant(e) => {
                        tables.reserve(
                            size_of::<(Vec<i64>, IndexMap<Vec<i64>, u32>)>()
                                + needed.len() * size_of::<i64>(),
                        )?;
                        let mut rows = IndexMap::new();
                        self.extend(begin..end, &mut regs, &changed, &mut rows, left)?;
                        tables.reserve(
                            rows.len()
                                * (size_of::<(Vec<i64>, u32)>() + changed.len() * size_of::<i64>()),
                        )?;
                        e.insert(rows)
                    }
                };
                for (row, &multiplicity) in outputs.iter() {
                    for (&j, &v) in changed.iter().zip(row) {
                        regs[j] = v;
                    }
                    let child = after.iter().map(|&j| regs[j]).collect();
                    let weight = match next.entry(child) {
                        indexmap::map::Entry::Occupied(e) => e.into_mut(),
                        indexmap::map::Entry::Vacant(e) => {
                            tables.reserve(entry_bytes)?;
                            e.insert(Nat::ZERO)
                        }
                    };
                    if multiplicity == 1 {
                        *weight += &count;
                    } else {
                        *weight += &count * multiplicity;
                    }
                    // Every nonterminal state needs at least one more lookup.
                    if end < self.domains.len() && next.len() > *left {
                        return Err("budget exhausted".into());
                    }
                }
            }
            visited += next.len();
            weights = next;
            begin = end;
        }
        let count = weights.into_values().sum::<Nat>().to_string();
        trace.push(Trial {
            depth: 0,
            equations: self.sums.len(),
            coordinates: self.domains.len(),
            parameters: None,
            index: Some(IndexTrial {
                bounds: self.domains.iter().map(|xs| xs.len() as u32 - 1).collect(),
                states: visited,
                count: Some(count.clone()),
            }),
        });
        Ok(Answer::Count { count })
    }

    // Lean enumerates a sum of indicator functions over individual positions
    // in the original order. It sees neither the native block boundaries nor
    // the table entries. Pass bounded subtotals as literals for kernel sharing.
    pub(super) fn proof(&self, p: &Problem, a: &Answer) -> Result<String> {
        let Answer::Count { count } = a else {
            return Err(BAD.into());
        };
        let n = self.domains.len();
        let mut source = format!(
            "{}def ways{n} : Nat := 1\n",
            crate::goal::projection::HEADER
        );
        // The range is only a sharing hint. Even outside it the same
        // continuation receives the actual sum, and the original bounds
        // are checked independently below.
        let mut hints: Vec<(i64, i64)> = vec![];
        for (j, s) in self.sums.iter().enumerate() {
            let xs = &self.domains[s.axis];
            let (lo, hi) = s.parent.map_or((0, 0), |k| hints[k]);
            let lower = s.lo.max(lo + i64::from(*xs.iter().min().ok_or(BAD)?));
            let upper = s.hi.min(hi + i64::from(*xs.iter().max().ok_or(BAD)?));
            if s.last > s.axis && upper - lower > 15 {
                return Err("Lean partial sum range limit".into());
            }
            hints.push((lower, upper));
            let prefix = s.parent.map_or(String::new(), |k| format!("s{k} + "));
            source += &format!("-- s{j} = {prefix}{}\n", p.vars[s.axis]);
        }
        for i in (0..n).rev() {
            let params = self
                .live(i)
                .iter()
                .map(|j| format!(" (s{j} : Int)"))
                .collect::<String>();
            let args = self
                .live(i + 1)
                .iter()
                .map(|j| format!(" s{j}"))
                .collect::<String>();
            let mut body = format!("ways{}{args}", i + 1);
            for &j in self.stages[i].iter().rev() {
                let s = &self.sums[j];
                let term = s.parent.map_or("x".into(), |k| format!("(s{k} + x)"));
                if s.last > i {
                    let mut cases = format!("k {term}");
                    let (lo, hi) = hints[j];
                    for v in (lo..=hi).rev() {
                        cases = format!("if {term} = ({v}:Int) then k ({v}) else {cases}");
                    }
                    body = format!("(let k := fun (s{j}:Int) => {body}; {cases})");
                }
                let mut checks = vec![];
                if s.lo != i64::MIN {
                    checks.push(format!("({}:Int) ≤ {term}", s.lo));
                }
                if s.hi != i64::MAX {
                    checks.push(format!("{term} ≤ ({}:Int)", s.hi));
                }
                if !checks.is_empty() {
                    body = format!("(if {} then {body} else 0)", checks.join(" ∧ "));
                }
            }
            let x = if self.stages[i].is_empty() { "_x" } else { "x" };
            let terms = self.domains[i]
                .iter()
                .map(|v| format!("branch ({v})"))
                .collect::<Vec<_>>()
                .join(" + ");
            let name = &p.vars[i];
            source += &format!(
                "-- Choose {name}\ndef ways{i}{params} : Nat :=\n  let branch := fun ({x}:Int) => {body}\n  {terms}\n"
            );
        }
        source += &format!(
            "theorem certified : ways0 = {count} := by decide +kernel\n#print axioms certified\n"
        );
        Ok(source)
    }
}
