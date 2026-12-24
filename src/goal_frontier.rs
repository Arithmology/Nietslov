//! Two assignments with identical live expressions and unfinished
//! comparisons admit exactly the same continuations. Keep one row for
//! both, carrying multiplicity and the requested aggregate separately.
use super::{Answer, Domain, Goal, Graph, Id, Node, ResourceUsage, Result, EXHAUSTED, OVERFLOW};
use crate::{goal::DEFAULT_BUDGET, Rational};
use indexmap::IndexMap;
use std::collections::BTreeMap;

#[path = "goal_line_cover.rs"]
mod lines;
#[path = "goal_selection.rs"]
mod selection;
pub(super) use lines::Board;
#[path = "goal_sum_streams.rs"]
mod streams;

#[derive(Clone, Copy)]
pub(super) enum Measure {
    Count,
    Sum,
    Expectation,
    Probability(usize), // first event row, after the conditioning rows
}

const PLAN_LIMIT: usize = 262_144;
type Term = (Id, i128);
pub(super) type Row = (Id, &'static str, Id);

fn inputs(node: &Node) -> impl DoubleEndedIterator<Item = Id> {
    let ids = match *node {
        Node::Power(a, _) => [Some(a), None],
        Node::Binary(_, a, b) => [Some(a), Some(b)],
        _ => [None, None],
    };
    ids.into_iter().flatten()
}

// Split only the outer additive layer. Products, powers and maxima remain
// shared subexpressions, evaluated exactly once when their inputs arrive.
fn terms(g: &Graph, mut todo: Vec<Term>, allowance: &mut usize) -> Option<Vec<Term>> {
    let mut out = BTreeMap::<Id, i128>::new();
    while let Some((id, c)) = todo.pop() {
        *allowance = allowance.checked_sub(1)?;
        match g.nodes[id] {
            Node::Binary(op @ ('+' | '-'), a, b) => {
                todo.push((a, c));
                todo.push((b, if op == '+' { c } else { -c }));
            }
            _ => *out.entry(id).or_default() += c,
        }
    }
    Some(out.into_iter().filter(|&(_, c)| c != 0).collect())
}

fn accumulate(terms: &[Term], regs: &[i128], mut v: i128) -> Result<i128> {
    for &(id, c) in terms {
        v = regs[id]
            .checked_mul(c)
            .and_then(|d| v.checked_add(d))
            .ok_or(OVERFLOW)?;
    }
    Ok(v)
}

fn registers(g: &Graph) -> Vec<i128> {
    let mut regs = vec![0; g.nodes.len() + g.rows.len()];
    for (i, node) in g.nodes.iter().enumerate() {
        if let Node::Num(v) = *node {
            regs[i] = v;
        }
    }
    regs
}

struct Form {
    terms: Vec<Term>,
    op: &'static str,
}

struct Update {
    slot: Id,
    start: bool,
    terms: Vec<Term>,
    op: &'static str,
    // Range of the still unseen contribution. None means defer the test.
    remaining: Option<(i128, i128)>,
}

impl Update {
    fn apply(&self, regs: &mut [i128]) -> Result<bool> {
        let prefix = if self.start { 0 } else { regs[self.slot] };
        let mut v = accumulate(&self.terms, regs, prefix)?;
        // Once even the worst suffix satisfies a one-sided comparison,
        // forget any excess. Each subsequent update preserves satisfaction.
        if let Some((lo, hi)) = self.remaining {
            let feasible = match self.op {
                "=" => (-hi..=-lo).contains(&v),
                "!=" => lo != hi || v != -lo,
                ">=" => {
                    v = v.min(-lo);
                    v >= -hi
                }
                ">" => {
                    v = v.min(1 - lo);
                    v > -hi
                }
                "<=" => {
                    v = v.max(-hi);
                    v <= -lo
                }
                "<" => {
                    v = v.max(-1 - hi);
                    v < -lo
                }
                _ => unreachable!(),
            };
            if !feasible {
                return Ok(false);
            }
        }
        regs[self.slot] = v;
        Ok(true)
    }
}

#[derive(Default)]
struct Stage {
    compute: Vec<Id>,
    tests: Vec<Update>,
    objective: Vec<Term>,
    keep: Vec<Id>,
}

struct Program {
    order: Vec<usize>,
    stages: Vec<Stage>,
}

fn schedule(g: &Graph, forms: &[Form], objective: &[Term], order: Vec<usize>) -> Program {
    let mut stages: Vec<Stage> = order.iter().map(|_| Stage::default()).collect();
    let mut at = vec![0; g.domains.len()];
    for (i, &j) in order.iter().enumerate() {
        at[j] = i;
    }
    let mut ready = Vec::with_capacity(g.nodes.len());
    for node in &g.nodes {
        ready.push(match *node {
            Node::Var(j) => at[j],
            _ => inputs(node).map(|id| ready[id]).max().unwrap_or(0),
        });
    }
    let ranges = g
        .domains
        .iter()
        .map(|d| {
            let Domain::Finite(xs) = d else {
                unreachable!()
            };
            (
                i128::from(*xs.iter().min().unwrap()),
                i128::from(*xs.iter().max().unwrap()),
            )
        })
        .collect::<Vec<_>>();
    let mut last = vec![None; g.nodes.len()];
    for (i, form) in forms.iter().enumerate() {
        let mut sections = BTreeMap::<usize, Vec<Term>>::new();
        for &(id, c) in &form.terms {
            last[id] = Some(ready[id]);
            sections.entry(ready[id]).or_default().push((id, c));
        }
        if sections.is_empty() {
            sections.insert(0, vec![]);
        }
        let start = *sections.first_key_value().unwrap().0;
        let end = *sections.last_key_value().unwrap().0;
        let slot = g.nodes.len() + i;
        for stage in &mut stages[start..end] {
            stage.keep.push(slot);
        }
        let mut remaining = Some((0, 0));
        for (t, terms) in sections.into_iter().rev() {
            let update = Update {
                slot,
                start: t == start,
                terms,
                op: form.op,
                remaining,
            };
            for &(id, c) in &update.terms {
                remaining = remaining.and_then(|(lo, hi)| {
                    // With variable terms alone, i32 domains and the
                    // expansion cap bound every suffix. For a computed
                    // term defer pruning until that term is known.
                    let Node::Var(j) = g.nodes[id] else {
                        return None;
                    };
                    let (l, h) = ranges[j];
                    let (a, b) = (c * l, c * h);
                    Some((lo + a.min(b), hi + a.max(b)))
                });
            }
            stages[t].tests.push(update);
        }
    }
    for &(id, c) in objective {
        last[id] = Some(ready[id]);
        stages[ready[id]].objective.push((id, c));
    }
    // A gate consumes its operands at its own evaluation stage. Walking
    // backwards also drops unused definitions without expanding them.
    for id in (0..g.nodes.len()).rev() {
        let Some(end) = last[id] else { continue };
        if matches!(g.nodes[id], Node::Num(_)) {
            continue;
        }
        let t = ready[id];
        for a in inputs(&g.nodes[id]) {
            last[a] = Some(last[a].unwrap_or(0).max(t));
        }
        for stage in &mut stages[t..end] {
            stage.keep.push(id);
        }
        stages[t].compute.push(id);
    }
    for stage in &mut stages {
        stage.compute.reverse();
    }
    Program { order, stages }
}

// Keep nearby comparisons together. Prefer an axis that releases the
// most existing neighbors, then one that opens the fewest new ones.
fn adjacent(g: &Graph, rows: &[Row]) -> Vec<usize> {
    let n = g.domains.len();
    let mut edges = vec![vec![false; n]; n];
    let mut seen = vec![0; g.nodes.len()];
    let mut left = PLAN_LIMIT;
    for (i, &(a, _, b)) in rows.iter().enumerate() {
        let mut todo = vec![a, b];
        let mut ids = vec![];
        while let Some(id) = todo.pop() {
            if seen[id] == i + 1 {
                continue;
            }
            seen[id] = i + 1;
            if left == 0 {
                return (0..n).collect();
            }
            left -= 1;
            if let Node::Var(j) = g.nodes[id] {
                ids.push(j);
            }
            todo.extend(inputs(&g.nodes[id]));
        }
        if ids.len() * ids.len() > left {
            return (0..n).collect();
        }
        left -= ids.len() * ids.len();
        for &j in &ids {
            for &k in &ids {
                edges[j][k] = j != k;
            }
        }
    }
    let mut used = vec![false; n];
    let mut unseen = edges
        .iter()
        .map(|row| row.iter().filter(|&&b| b).count())
        .collect::<Vec<_>>();
    let mut touched = vec![0; n];
    let mut order = vec![];
    while order.len() < n {
        let j = (0..n)
            .filter(|&j| !used[j])
            .min_by_key(|&j| {
                let mut closed = 0i32;
                let mut opened = 0;
                for (k, &edge) in edges[j].iter().enumerate() {
                    if edge && used[k] && unseen[k] == 1 {
                        closed += 1
                    }
                    if edge && !used[k] && touched[k] == 0 {
                        opened += 1
                    }
                }
                (touched[j] == 0, -closed, -touched[j], opened, j)
            })
            .unwrap();
        used[j] = true;
        for (k, &edge) in edges[j].iter().enumerate() {
            if edge {
                unseen[k] -= 1;
                touched[k] += 1;
            }
        }
        order.push(j);
    }
    order
}

// Orders in which to choose the values. Try the declared one first.
pub(super) fn orders(g: &Graph, rows: &[Row], valued: bool) -> [Vec<usize>; 3] {
    // An expression may accumulate a sum in a different order than
    // either the declarations or the comparisons suggest.
    let mut walk = Vec::new();
    let mut seen = vec![false; g.nodes.len()];
    let mut stack = rows
        .iter()
        .flat_map(|&(a, _, b)| [a, b])
        .collect::<Vec<_>>();
    if valued {
        stack.push(g.target);
    }
    while let Some(id) = stack.pop() {
        if std::mem::replace(&mut seen[id], true) {
            continue;
        }
        if let Node::Var(j) = g.nodes[id] {
            walk.push(j);
        }
        stack.extend(inputs(&g.nodes[id]).rev());
    }
    let declared = (0..g.domains.len()).collect::<Vec<_>>();
    for &j in &declared {
        if !walk.contains(&j) {
            walk.push(j)
        }
    }
    [declared, walk, adjacent(g, rows)]
}

#[derive(Clone, Copy, Default)]
struct Total {
    count: i128,
    value: i128,
}

impl Total {
    // Report improvements so only the winning prefix needs to be copied.
    fn add(&mut self, goal: Goal, parent: Self, delta: i128, weight: i128) -> Result<bool> {
        if matches!(goal, Goal::Minimum | Goal::Maximum) {
            let v = parent.value.checked_add(delta).ok_or(OVERFLOW)?;
            if self.count == 0
                || if goal == Goal::Minimum {
                    v < self.value
                } else {
                    v > self.value
                }
            {
                self.value = v;
                self.count = 1;
                return Ok(true);
            }
        } else {
            self.count = parent
                .count
                .checked_mul(weight)
                .and_then(|n| self.count.checked_add(n))
                .ok_or(OVERFLOW)?;
            self.value = parent
                .count
                .checked_mul(delta)
                .and_then(|v| parent.value.checked_add(v))
                .and_then(|v| v.checked_mul(weight))
                .and_then(|v| self.value.checked_add(v))
                .ok_or(OVERFLOW)?;
        }
        Ok(false)
    }
}

impl Program {
    fn width(&self) -> (usize, usize) {
        let sizes = self.stages.iter().map(|s| s.keep.len());
        (sizes.clone().max().unwrap_or(0), sizes.sum())
    }

    fn run(
        &self,
        g: &Graph,
        goal: Goal,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<(Total, Vec<i128>)> {
        let row_size = |width| size_of::<(Vec<i128>, Total)>() + width * size_of::<i128>();
        usage.table(row_size(0))?;
        let mut states = IndexMap::from([(vec![], Total { count: 1, value: 0 })]);
        let mut x = vec![0; self.order.len()];
        let mut regs = registers(g);
        let mut before: &[Id] = &[];
        // Keep domain positions in reverse declaration order, matching
        // enumeration (axis zero changes fastest) even if the plan reorders
        // the axes. This keeps old certificates valid on a tie.
        let mut prefixes = Vec::<u32>::new();
        let mut children = Vec::new();
        for (&j, stage) in self.order.iter().zip(&self.stages) {
            let Domain::Finite(xs) = &g.domains[j] else {
                unreachable!()
            };
            let mut choices = IndexMap::new();
            for (pos, &v) in xs.iter().enumerate() {
                choices
                    .entry(i128::from(v))
                    .or_insert((0i128, pos as u32))
                    .0 += 1;
            }
            let mut next = IndexMap::<Vec<i128>, Total>::new();
            let mut tables = usage.tables();
            let depth = prefixes.len() / states.len();
            let slot = self.order[..depth].iter().filter(|&&i| i > j).count();
            tables.reserve(
                states.len() * row_size(before.len()) + size_of_val(prefixes.as_slice()),
            )?;
            let bytes = row_size(stage.keep.len())
                + if g.witness {
                    (depth + 1) * size_of::<u32>()
                } else {
                    0
                };
            children.clear();
            let mut key = Vec::with_capacity(stage.keep.len());
            // Only a whole layer can yield a smaller question. Leave
            // unused work available for independent one-sided bounds.
            if states.len() > *left / choices.len() {
                return Err(EXHAUSTED.into());
            }
            for (parent, (row, &total)) in states.iter().enumerate() {
                'choice: for (&v, &(weight, pos)) in &choices {
                    *left -= 1;
                    for (&id, &val) in before.iter().zip(row) {
                        regs[id] = val;
                    }
                    x[j] = v;
                    for &id in &stage.compute {
                        regs[id] = g.nodes[id].value(&x, &regs)?;
                    }
                    for test in &stage.tests {
                        if !test.apply(&mut regs)? {
                            continue 'choice;
                        }
                    }
                    let delta = accumulate(&stage.objective, &regs, 0)?;
                    key.clear();
                    key.extend(stage.keep.iter().map(|&id| regs[id]));
                    let (i, entry) = if let Some((i, _, t)) = next.get_full_mut(&key) {
                        (i, t)
                    } else {
                        tables.reserve(bytes)?;
                        let i = next.len();
                        if g.witness {
                            children.resize(children.len() + depth + 1, 0);
                        }
                        (i, next.entry(key.clone()).or_default())
                    };
                    let improved = entry.add(goal, total, delta, weight)?;
                    if g.witness && entry.value == total.value + delta {
                        let prefix = &prefixes[parent * depth..(parent + 1) * depth];
                        let winner = &mut children[i * (depth + 1)..(i + 1) * (depth + 1)];
                        let candidate = prefix[..slot].iter().chain([&pos]).chain(&prefix[slot..]);
                        if improved || candidate.cmp(winner.iter()).is_lt() {
                            winner[..slot].copy_from_slice(&prefix[..slot]);
                            winner[slot] = pos;
                            winner[slot + 1..].copy_from_slice(&prefix[slot..]);
                        }
                    }
                }
            }
            if next.is_empty() {
                return Ok((Total::default(), vec![]));
            }
            std::mem::swap(&mut prefixes, &mut children);
            states = next;
            before = &stage.keep;
        }
        for (j, pos) in prefixes.into_iter().rev().enumerate() {
            let Domain::Finite(xs) = &g.domains[j] else {
                unreachable!()
            };
            x[j] = xs[pos as usize].into();
        }
        Ok((states[0], x))
    }
}

pub(super) fn solve(
    g: &Graph,
    p: &super::Problem,
    left: &mut usize,
    usage: &mut ResourceUsage,
) -> Option<Result<Answer>> {
    let goal = p.task;
    if !g.distinct.is_empty() || g.nodes.iter().any(|node| matches!(node, Node::Det(_))) {
        return None;
    }
    let mut size = 1usize;
    for d in &g.domains {
        let Domain::Finite(xs) = d else { return None };
        size = size.saturating_mul(xs.len());
    }
    if g.measure.is_none() && size <= DEFAULT_BUDGET {
        return None;
    }
    if g.measure.is_none()
        && g.rows.is_empty()
        && (goal == Goal::Count || !matches!(g.nodes[g.target], Node::Binary('+' | '-', _, _)))
    {
        return None;
    }
    let mut allowance = PLAN_LIMIT;
    let forms = g
        .rows
        .iter()
        .map(|&(a, op, b)| {
            Some(Form {
                op,
                terms: terms(g, vec![(a, 1), (b, -1)], &mut allowance)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let objective = if goal == Goal::Count || matches!(g.measure, Some(Measure::Probability(_))) {
        vec![]
    } else {
        terms(g, vec![(g.target, 1)], &mut allowance)?
    };
    if goal == Goal::Maximum && !g.witness {
        if let Some(result) = selection::maximize(g, &forms, &objective, left, usage) {
            return Some(result);
        }
    }
    let mut plan = schedule(g, &forms, &objective, (0..g.domains.len()).collect());
    if goal == Goal::Count && streams::independent(g, &plan) {
        return Some(streams::count(g, &plan, left, usage));
    }
    for order in orders(g, &g.rows, goal != Goal::Count) {
        if order != plan.order {
            let candidate = schedule(g, &forms, &objective, order);
            if candidate.width() < plan.width() {
                plan = candidate;
            }
        }
    }
    Some((|| {
        let (result, point) = plan.run(g, goal, left, usage)?;
        let mut count = result.count;
        let mut v = result.value;
        if let Some(Measure::Probability(first)) = g.measure {
            v = count;
            count = schedule(g, &forms[..first], &[], plan.order)
                .run(g, Goal::Count, left, usage)?
                .0
                .count;
        }
        if goal == Goal::Count {
            return Ok(Answer::Count {
                count: count.to_string(),
            });
        }
        if g.witness && count == 0 {
            return Ok(Answer::Empty);
        }
        if count == 0 && !matches!(g.measure, Some(Measure::Sum)) {
            return Err("empty conditioning space".into());
        }
        if g.witness {
            return Ok(super::assignment(p, v, &point, None));
        }
        let value = if matches!(
            g.measure,
            Some(Measure::Expectation | Measure::Probability(_))
        ) {
            Rational::new(v.into(), count.into()).to_string()
        } else {
            v.to_string()
        };
        Ok(Answer::Value { value })
    })())
}
