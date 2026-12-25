//! Fold a finite space by its remaining observations. Partial assignments
//! that leave identical coefficient vectors and available positions have
//! indistinguishable continuations. Keep their combined multiplicity.
use super::{model, theory, Expr, Goal, Problem, LIMIT};
#[path = "goal_cover.rs"]
mod cover;
#[path = "goal_descent.rs"]
mod descent;
#[path = "goal_draw.rs"]
mod draw;
pub use draw::{
    draw_reduction, partition_proof, partition_proof_with_resources, DrawReduction, PartitionProof,
    PartitionScope,
};
#[path = "goal_space_fields.rs"]
mod fields;
#[path = "goal_incidence.rs"]
mod incidence;
#[path = "goal_prefix_count.rs"]
mod prefix;
use crate::{
    goal::{Answer, IndexTrial, ResourceUsage, Trial},
    polynomial::Terms,
    Int, Rational as Q, Result,
};
use fields::Fields;
use indexmap::{map::raw_entry_v1::RawEntryMut, map::RawEntryApiV1, IndexMap};
use num_traits::Zero;
use std::{collections::BTreeMap, hash::BuildHasher};

const BAD: &str = "invalid finite space";
const EMPTY: &str = "empty conditioning space";

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Independent,
    Draw,
    Pick,
}

struct Axis {
    coordinate: usize,
    values: Vec<i32>,
    choice: Choice,
    preceding: usize,
    last: bool,
}

// Compare at the top level only. In particular, "2*(x=3)" must
// never acquire the meaning "2*x=3" during arithmetic lowering.
pub(super) enum Predicate {
    Any(Vec<Self>),
    All(Vec<Self>),
    Atom(usize, &'static str),
}

pub(crate) fn parts(s: &str, separator: char) -> Result<Vec<&str>> {
    let mut depth = 0usize;
    let mut start = 0;
    let mut xs = vec![];
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1).ok_or(BAD)?,
            _ if depth == 0 && c == separator => {
                xs.push(&s[start..i]);
                start = i + 1
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(BAD.into());
    }
    xs.push(&s[start..]);
    Ok(xs)
}

impl Predicate {
    fn parse(s: &str, rows: &mut Vec<String>, depth: usize) -> Result<Self> {
        Self::read(s, depth, &mut |a, b, op| {
            if rows.len() >= 32 {
                return Err(LIMIT.into());
            }
            let index = rows.len();
            rows.push(format!("({a})-({b})=0"));
            Ok(Self::Atom(index, op))
        })
    }

    pub(super) fn read(
        s: &str,
        depth: usize,
        atom: &mut impl FnMut(&str, &str, &'static str) -> Result<Self>,
    ) -> Result<Self> {
        if depth > 16 {
            return Err(LIMIT.into());
        }
        let s = s.trim();
        for sep in ['|', '&'] {
            let xs = parts(s, sep)?;
            if xs.len() > 1 {
                let children = xs
                    .into_iter()
                    .map(|x| Self::read(x, depth + 1, atom))
                    .collect::<Result<_>>()?;
                return Ok(if sep == '|' {
                    Self::Any(children)
                } else {
                    Self::All(children)
                });
            }
        }
        let mut level = 0;
        for (i, c) in s.char_indices() {
            match c {
                '(' => level += 1,
                ')' => level -= 1,
                '=' | '!' | '<' | '>' if level == 0 => {
                    let op = ["<=", ">=", "!=", "=", "<", ">"]
                        .into_iter()
                        .find(|op| s[i..].starts_with(op))
                        .ok_or(BAD)?;
                    let (a, b) = (&s[..i], &s[i + op.len()..]);
                    if a.contains(['<', '>', '=', '!', ':'])
                        || b.contains(['<', '>', '=', '!', ':'])
                    {
                        return Err(BAD.into());
                    }
                    return atom(a.trim(), b.trim(), op);
                }
                _ => {}
            }
        }
        let inner = s
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .ok_or(BAD)?;
        Self::read(inner, depth + 1, atom)
    }

    fn holds(&self, terms: &[Int]) -> bool {
        self.test(&|i| terms[i].cmp(&Int::ZERO))
    }

    pub(super) fn test(&self, compare: &impl Fn(usize) -> std::cmp::Ordering) -> bool {
        match self {
            Self::Any(xs) => xs.iter().any(|e| e.test(compare)),
            Self::All(xs) => xs.iter().all(|e| e.test(compare)),
            Self::Atom(i, op) => {
                let c = compare(*i);
                match *op {
                    "=" => c.is_eq(),
                    "!=" => c.is_ne(),
                    "<" => c.is_lt(),
                    ">" => c.is_gt(),
                    "<=" => c.is_le(),
                    ">=" => c.is_ge(),
                    _ => unreachable!(),
                }
            }
        }
    }

    fn lean(&self, terms: &[super::Expr]) -> String {
        self.render(&|i, op| format!("({} {op} 0)", terms[i].lean_over("Rat")))
    }

    pub(super) fn render(&self, atom: &impl Fn(usize, &str) -> String) -> String {
        match self {
            Self::Atom(i, op) => {
                let op = match *op {
                    "!=" => "≠",
                    ">=" => "≥",
                    "<=" => "≤",
                    _ => op,
                };
                atom(*i, op)
            }
            Self::All(xs) | Self::Any(xs) => {
                let op = if matches!(self, Self::All(_)) {
                    " ∧ "
                } else {
                    " ∨ "
                };
                format!(
                    "({})",
                    xs.iter()
                        .map(|x| x.render(atom))
                        .collect::<Vec<_>>()
                        .join(op)
                )
            }
        }
    }
}

pub(super) enum Fold {
    Count,
    Probability(Predicate),
    Expectation,
    Sum,
    Minimum,
    Maximum,
    Find,
}

pub(in crate::goal) enum Plan {
    Axes(Space),
    Sums(prefix::Prefixes),
    Cover(cover::Cover),
    Edges(incidence::Edges),
    Descent(descent::Family),
    Draw(draw::Draw),
    Factored(Box<super::factored::Graph>),
}
impl Plan {
    pub(in crate::goal) fn replay_budget(&self) -> usize {
        match self {
            Self::Axes(_) => crate::goal::DEFAULT_BUDGET,
            Self::Sums(s) if s.cover.is_none() => crate::goal::DEFAULT_BUDGET,
            _ => 100_000_000_000u64.min(usize::MAX as u64) as usize,
        }
    }

    pub(in crate::goal) fn solve(
        &self,
        p: &Problem,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        match self {
            Self::Axes(s) => s.solve(p, left, trace, usage),
            Self::Sums(s) => match (s.solve(left, trace, usage), &s.cover) {
                (Err(e), Some(c)) if e == "table budget exhausted" => {
                    usage.required_table_bytes = None;
                    c.count(left, usage)
                }
                (result, _) => result,
            },
            Self::Cover(c) => c.count(left, usage),
            Self::Edges(e) => e.count(left, usage),
            Self::Descent(d) => d.count(p, left),
            Self::Draw(s) => s.solve(left, trace, usage),
            Self::Factored(g) => g.solve(p, left, trace, usage),
        }
    }

    // `text` is the original question. Where no other proof exists or fits,
    // read it as one graph of expressions and prove the table of that graph.
    pub(in crate::goal) fn proof(
        &self,
        text: &str,
        p: &Problem,
        a: &Answer,
        work: usize,
    ) -> Result<String> {
        let table = || {
            let q = super::factored::read(text.trim());
            match q.as_ref().map(|q| (q, &q.space)) {
                Ok((q, Some(Self::Factored(g)))) => g.table_proof(q, a),
                _ => Err("Lean table limit".into()),
            }
        };
        match self {
            Self::Axes(s) => s
                .proof(p, a, work.min(LISTED))
                .or_else(|_| s.table_proof(p, a).ok_or(()))
                .or_else(|()| s.proof(p, a, work)),
            Self::Draw(s) => s.proof(a),
            Self::Factored(g) => g.table_proof(p, a),
            Self::Sums(_) | Self::Descent(_) | Self::Edges(_) | Self::Cover(_) => table(),
        }
    }
}

// Lean needs over a millisecond for each listed choice, and about two seconds
// for the smallest table. List only what is as cheap as a table.
const LISTED: usize = 1 << 11;

pub(in crate::goal) struct Space {
    axes: Vec<Axis>,
    fold: Fold,
    filters: Vec<Predicate>,
    fixed: usize,
    deferred: Option<Fields>,
}

fn values(s: &str) -> Result<Vec<i32>> {
    values_with_limit(s, 64)
}

pub(super) fn values_with_limit(s: &str, limit: usize) -> Result<Vec<i32>> {
    let int = |v: &str| v.trim().parse::<i32>().map_err(|_| BAD.to_string());
    let xs = if let Some(inner) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        inner.split(',').map(int).collect::<Result<Vec<_>>>()?
    } else {
        let (a, b) = s.split_once("..").ok_or(BAD)?;
        let (a, b) = (int(a)?, int(b)?);
        if i64::from(b) - i64::from(a) >= limit as i64 {
            return Err(LIMIT.into());
        }
        (a..=b).collect()
    };
    if xs.is_empty() || xs.len() > limit {
        return Err(BAD.into());
    }
    Ok(xs)
}

fn observation(s: &str, tests: &mut Vec<String>) -> Result<(Fold, String)> {
    if s == "count" {
        return Ok((Fold::Count, "1".into()));
    }
    let (verb, body) = s.split_once(' ').ok_or(BAD)?;
    let fold = match verb {
        "sum" => Fold::Sum,
        "find" => Fold::Find,
        "minimum" => Fold::Minimum,
        "maximum" => Fold::Maximum,
        "expectation" => Fold::Expectation,
        "probability" => {
            return Ok((
                Fold::Probability(Predicate::parse(body, tests, 0)?),
                "1".into(),
            ))
        }
        _ => return Err(BAD.into()),
    };
    Ok((fold, body.into()))
}

pub(super) fn large_count(body: &str) -> Result<Problem> {
    prefix::read(body, true)
}

pub(super) fn extended(body: &str) -> Result<Problem> {
    if body.trim_start().starts_with("draw ") {
        draw::read(body)
    } else {
        prefix::read(body, false)
    }
}

pub(super) fn read(body: &str) -> Result<Problem> {
    let (facts, goal) = body.rsplit_once(';').ok_or(BAD)?;
    let mut tests = vec![];
    let mut filters = vec![];
    let (fold, query) = observation(goal.trim(), &mut tests)?;
    let mut names = vec![];
    let mut axes = vec![];
    let mut domains = [""; 8];
    let mut wide = false;
    let mut rows = vec![];
    for s in facts.split(';').map(str::trim) {
        if let Some(c) = s.strip_prefix("where ") {
            filters.push(Predicate::parse(c, &mut tests, 0)?);
            continue;
        }
        let (choice, decl, sep) = if let Some(rest) = s.strip_prefix("draw ") {
            (Choice::Draw, rest, " from ")
        } else if let Some(rest) = s.strip_prefix("pick ") {
            (Choice::Pick, rest, " from ")
        } else {
            (Choice::Independent, s, " in ")
        };
        let Some((ids, domain)) = decl.split_once(sep) else {
            if choice != Choice::Independent {
                return Err(BAD.into());
            }
            rows.push(s.to_string());
            continue;
        };
        let xs = match values(domain.trim()) {
            Ok(xs) => xs,
            Err(e)
                if e == LIMIT && matches!(fold, Fold::Count) && choice == Choice::Independent =>
            {
                // Defer this interval without materializing its positions.
                // The ordinary fold below never sees a deferred axis.
                wide = true;
                vec![]
            }
            Err(e) => return Err(e),
        };
        let ids = ids.split(',').map(str::trim).collect::<Vec<_>>();
        if names.len() + ids.len() > 8 {
            return Err(LIMIT.into());
        }
        for (i, &id) in ids.iter().enumerate() {
            domains[names.len()] = domain.trim();
            names.push(id);
            rows.push(format!("{id}:real"));
            axes.push(Axis {
                coordinate: 0,
                values: xs.clone(),
                choice,
                preceding: if choice == Choice::Independent { 0 } else { i },
                last: choice == Choice::Independent || i + 1 == ids.len(),
            });
        }
    }
    if axes.is_empty() {
        return Err(BAD.into());
    }
    let atoms = tests.len();
    let bare = rows.len() == axes.len();
    rows.extend(tests.iter().cloned());
    rows.push(format!("find {query}"));
    // A named attribute must be computed from the bound positions. Never
    // assign arbitrary probability mass to an unresolved continuous input.
    let parsed = theory::expand(&rows.join("; "), &names).and_then(|s| model::read(&s));
    if wide {
        if !bare || axes.iter().any(|a| a.choice != Choice::Independent) {
            return Err(LIMIT.into());
        }
        let mut p = parsed.map_err(|_| LIMIT)?;
        if p.vars.len() != names.len() || p.rows.len() != atoms || !p.guards.is_empty() {
            return Err(LIMIT.into());
        }
        let ranges = p
            .vars
            .iter()
            .map(|name| names.iter().position(|v| v == name).map(|i| domains[i]))
            .collect::<Option<Vec<_>>>()
            .ok_or(LIMIT)?;
        p.space = Some(Plan::Descent(
            descent::Family::compile(&p, &ranges, filters).ok_or(LIMIT)?,
        ));
        p.task = Goal::Measure;
        return Ok(p);
    }
    let (mut p, deferred) = match parsed {
        Ok(p) => (p, None),
        Err(reason) if bare => {
            // A known period avoids even the finite-space distribution.
            if body.contains("mod") {
                if let Ok(p) = super::periodic::read(&format!("Space {body}")) {
                    return Ok(p);
                }
            }
            let plan = Fields::prepare(&names, &tests, &query).map_err(|_| reason)?;
            (
                Problem::observation(Goal::Measure, names.iter().map(|s| s.to_string()).collect()),
                Some(plan),
            )
        }
        Err(reason) => return Err(reason),
    };
    if p.vars.len() != names.len() {
        return Err("unbound space coordinate".into());
    }
    for (axis, name) in axes.iter_mut().zip(names) {
        axis.coordinate = p.vars.iter().position(|v| v == name).ok_or(BAD)?;
    }
    // Check the coefficient table while the reader can still choose
    // the expression graph. A short product can expand past the limit.
    if let Some(fields) = &deferred {
        check_width(fields.polynomials())?;
    } else {
        check_width(polynomials(&p)?)?;
    }
    p.task = Goal::Measure;
    p.space = Some(Plan::Axes(Space {
        axes,
        fold,
        filters,
        fixed: if deferred.is_some() {
            0
        } else {
            p.rows.len().checked_sub(atoms).ok_or(BAD)?
        },
        deferred,
    }));
    Ok(p)
}

// Each step removes one power from the exponent vectors. Compile the
// resulting collisions once per axis, shared by every partial assignment.
struct Step {
    width: usize,
    slots: Vec<(usize, usize)>,
    powers: Vec<Vec<Int>>,
}

impl Step {
    fn prepare(
        axis: &Axis,
        terms: &mut Vec<(usize, Vec<usize>)>,
        outputs: usize,
        n: usize,
    ) -> Result<Self> {
        let mut dest = BTreeMap::new();
        let mut degrees = BTreeMap::new();
        let mut next = vec![];
        let mut slots = vec![];
        for (index, mut monomial) in terms.drain(..) {
            let d = std::mem::take(&mut monomial[axis.coordinate]);
            if d > 64 {
                return Err(LIMIT.into());
            }
            let power = degrees.len();
            let power = *degrees.entry(d).or_insert(power);
            let dst = if monomial.iter().all(|&x| x == 0) {
                index
            } else {
                let key = (index, monomial);
                *dest.entry(key.clone()).or_insert_with(|| {
                    let j = outputs + next.len();
                    next.push(key);
                    j
                })
            };
            slots.push((dst, power));
        }
        *terms = (0..outputs).map(|k| (k, vec![0; n])).collect();
        terms.extend(next);
        let powers = axis
            .values
            .iter()
            .map(|&x| {
                let mut values = vec![Int::zero(); degrees.len()];
                for (&d, &i) in &degrees {
                    values[i] = Int::from(x).pow(d as u32)
                }
                values
            })
            .collect();
        Ok(Self {
            width: terms.len(),
            slots,
            powers,
        })
    }
    fn apply(&self, coeffs: &[Int], pos: usize, row: &mut Vec<Int>) {
        row.clear();
        row.resize(self.width, Int::zero());
        for (&(j, k), c) in self.slots.iter().zip(coeffs) {
            if !c.is_zero() {
                row[j] += c * &self.powers[pos][k]
            }
        }
    }
}

// Stable traversal also makes partial storage and work reports reproducible.
type States = IndexMap<(u64, Vec<Int>), u64>;

impl Axis {
    fn choices(&self, used: u64) -> impl Iterator<Item = (usize, u64)> + '_ {
        let all = u64::MAX >> (64 - self.values.len());
        let mut available = all & !used;
        std::iter::from_fn(move || {
            if available == 0 {
                return None;
            }
            let j = available.trailing_zeros();
            available &= available - 1;
            let next = if self.last {
                0
            } else if self.choice == Choice::Pick {
                all & !available
            } else {
                used | (1u64 << j)
            };
            Some((j as usize, next))
        })
    }
}

fn check_width<'a>(polys: impl Iterator<Item = &'a Terms>) -> Result<()> {
    if polys.map(|p| 1 + p.len()).sum::<usize>() > 128 {
        return Err(LIMIT.into());
    }
    Ok(())
}

fn polynomials(p: &Problem) -> Result<impl Iterator<Item = &Terms>> {
    let (_, target, _) = p.target.as_ref().ok_or(BAD)?;
    Ok(std::iter::once(target)
        .chain(p.rows.iter().map(|(ts, _)| ts))
        .chain(p.guards.iter().map(|g| g.finite().0)))
}

impl Space {
    // Keep the dense reader and its original expressions for proof export.
    // Only independent, total integer calculations can use the shared DAG.
    fn graph(&self, p: &Problem) -> Option<(super::factored::Graph, Goal)> {
        if self.axes.iter().any(|a| a.choice != Choice::Independent)
            || !p.guards.is_empty()
            || matches!(self.fold, Fold::Find)
        {
            return None;
        }
        let (tests, target) = if let Some(fields) = &self.deferred {
            (fields.tests.as_slice(), &fields.target)
        } else {
            // A model without equations has a synthetic zero row. Any
            // actual model equations still need the ordinary proof path.
            if !p.original[..self.fixed]
                .iter()
                .all(|e| matches!(e, Expr::Number(v) if v.is_zero()))
            {
                return None;
            }
            (&p.original[self.fixed..], &p.target.as_ref()?.0)
        };
        let mut domains = vec![&[][..]; self.axes.len()];
        for axis in &self.axes {
            domains[axis.coordinate] = axis.values.as_slice();
        }
        super::factored::Graph::from_axes(&domains, tests, &self.filters, &self.fold, target)
    }

    fn integer_plan(&self, p: &Problem) -> Option<(super::factored::Graph, Goal)> {
        let conditions = match (&self.deferred, &self.fold) {
            (Some(fields), Fold::Probability(_)) => fields.tests.len(),
            (None, Fold::Probability(_)) => p.original.len() - self.fixed,
            _ => 0,
        };
        let useful = !self.filters.is_empty()
            || matches!(self.fold, Fold::Sum | Fold::Expectation)
            || conditions > 1;
        useful.then(|| self.graph(p)).flatten()
    }

    fn table_proof(&self, p: &Problem, a: &Answer) -> Option<String> {
        let (graph, goal) = self.graph(p)?;
        let q = Problem::observation(goal, p.vars.clone());
        graph.table_proof(&q, a).ok()
    }

    fn distribution(
        &self,
        polys: &[&Terms],
        left: &mut usize,
        early: &[Vec<(&Predicate, usize)>],
        usage: &mut ResourceUsage,
    ) -> Result<(States, usize)> {
        let mut terms = vec![];
        let mut initial = vec![];
        for (i, p) in polys.iter().enumerate() {
            for (m, c) in *p {
                if c.bits() > 1024 {
                    return Err(LIMIT.into());
                }
                terms.push((i, m.clone()));
                initial.push(c.clone());
            }
        }
        // With at most eight axes of at most 64 choices, multiplicities
        // are bounded by 2^48. The observation itself is arbitrary precision.
        // Account both frontiers until the new one replaces the old.
        let entry_bytes = |row: &[Int]| {
            size_of::<((u64, Vec<Int>), u64)>()
                + size_of_val(row)
                + row
                    .iter()
                    .map(|n| n.bits().div_ceil(8) as usize)
                    .sum::<usize>()
        };
        let mut previous = entry_bytes(&initial);
        usage.table(previous)?;
        let mut states = States::from([((0, initial), 1u64)]);
        let mut visited = 1;
        for (i, axis) in self.axes.iter().enumerate() {
            let step = Step::prepare(axis, &mut terms, polys.len(), self.axes.len())?;
            let filters = early.get(i).map_or(&[][..], Vec::as_slice);
            let mut next = States::new();
            let mut bytes = 0usize;
            // Only a new state takes ownership of the scratch row.
            let mut child = (0, Vec::new());
            for ((used, row), weight) in states {
                for (j, mask) in axis.choices(used) {
                    *left = left.checked_sub(1).ok_or("budget exhausted")?;
                    child.0 = mask;
                    step.apply(&row, j, &mut child.1);
                    if filters
                        .iter()
                        .all(|(p, k)| p.test(&|_| child.1[*k].cmp(&Int::ZERO)))
                    {
                        let hash = next.hasher().hash_one(&child);
                        match next
                            .raw_entry_mut_v1()
                            .from_key_hashed_nocheck(hash, &child)
                        {
                            RawEntryMut::Occupied(mut slot) => *slot.get_mut() += weight,
                            RawEntryMut::Vacant(slot) => {
                                bytes = bytes
                                    .checked_add(entry_bytes(&child.1))
                                    .ok_or("table size overflow")?;
                                usage.table(
                                    previous.checked_add(bytes).ok_or("table size overflow")?,
                                )?;
                                slot.insert_hashed_nocheck(
                                    hash,
                                    std::mem::take(&mut child),
                                    weight,
                                );
                            }
                        }
                    }
                }
            }
            visited += next.len();
            states = next;
            previous = bytes;
        }
        Ok((states, visited))
    }

    pub(in crate::goal) fn solve(
        &self,
        p: &Problem,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        if let Some((graph, goal)) = self.integer_plan(p) {
            let task = Problem::observation(goal, p.vars.clone());
            return graph.solve(&task, left, trace, usage);
        }
        if let Some(fields) = &self.deferred {
            return fields.solve(self, left, trace, usage);
        }
        let (_, _, den) = p.target.as_ref().ok_or(BAD)?;
        if den.bits() > 1024
            || p.rows.iter().any(|(_, d)| d.bits() > 1024)
            || p.guards.iter().any(|g| g.finite().1.bits() > 1024)
        {
            return Err(LIMIT.into());
        }
        let polys = polynomials(p)?.collect::<Vec<_>>();
        let distribution = self.distribution(&polys, left, &[], usage)?;
        self.aggregate(
            distribution,
            p.rows.len() + p.guards.len(),
            trace,
            |mut row| {
                let (eqs, guards) = row[1..].split_at(p.rows.len());
                let (eqs, tests) = eqs.split_at(self.fixed);
                if !eqs.iter().all(Zero::is_zero)
                    || !self.filters.iter().all(|f| f.holds(tests))
                    || !p
                        .guards
                        .iter()
                        .zip(guards)
                        .all(|(g, c)| g.holds(&Q::new(c.clone(), g.finite().1.clone())))
                {
                    return Ok(None);
                }
                Ok(Some(if let Fold::Probability(event) = &self.fold {
                    Int::from(event.holds(tests))
                } else {
                    row.swap_remove(0)
                }))
            },
            |v, w| v * w,
            |v| Q::new(v, den.clone()),
        )
    }

    fn aggregate<T: Ord + Zero + std::ops::AddAssign>(
        &self,
        distribution: (States, usize),
        equations: usize,
        trace: &mut Vec<Trial>,
        mut observe: impl FnMut(Vec<Int>) -> Result<Option<T>>,
        weighted: impl Fn(&T, u64) -> T,
        value: impl Fn(T) -> Q,
    ) -> Result<Answer> {
        let (states, visited) = distribution;
        let mut count = 0u64;
        let mut sum = T::zero();
        let mut endpoint: Option<T> = None;
        let mut varies = false;
        for ((_, row), weight) in states {
            let Some(x) = observe(row)? else {
                continue;
            };
            count += weight;
            match self.fold {
                Fold::Count => (),
                Fold::Sum | Fold::Expectation | Fold::Probability(_) => sum += weighted(&x, weight),
                Fold::Find => {
                    if let Some(v) = &endpoint {
                        varies |= x != *v;
                    } else {
                        endpoint = Some(x)
                    }
                }
                Fold::Maximum => {
                    if endpoint.as_ref().is_none_or(|v| x > *v) {
                        endpoint = Some(x)
                    }
                }
                Fold::Minimum => {
                    if endpoint.as_ref().is_none_or(|v| x < *v) {
                        endpoint = Some(x)
                    }
                }
            }
        }
        trace.push(Trial {
            depth: 0,
            equations,
            coordinates: self.axes.len(),
            parameters: None,
            index: Some(IndexTrial {
                bounds: self
                    .axes
                    .iter()
                    .map(|a| a.values.len() as u32 - 1)
                    .collect(),
                states: visited,
                count: Some(count.to_string()),
            }),
        });
        let v = match self.fold {
            Fold::Count => {
                return Ok(Answer::Count {
                    count: count.to_string(),
                })
            }
            Fold::Sum => value(sum),
            _ if count == 0 => return Err(EMPTY.into()),
            Fold::Expectation | Fold::Probability(_) => value(sum) / Int::from(count),
            Fold::Find if varies => return Err("quantity varies".into()),
            _ => value(endpoint.ok_or(EMPTY)?),
        };
        Ok(Answer::Value {
            value: v.to_string(),
        })
    }

    // Lean enumerates input positions independently. In particular it never
    // sees a native cache key, transition, multiplicity or feasible count.
    // A total natural expression needs no partial-operation guard. Keep
    // subtraction at the comparison, never inside truncated Nat arithmetic.
    fn natural(&self, e: &Expr) -> Option<String> {
        match e {
            Expr::Number(q) if q.is_integer() && q >= &Q::zero() => Some(format!("({q}:Nat)")),
            Expr::Variable(j)
                if self
                    .axes
                    .iter()
                    .any(|a| a.coordinate == *j && a.values.iter().all(|v| *v >= 0)) =>
            {
                Some(format!("v{j}"))
            }
            Expr::Apply(op @ ('+' | '*'), x, y) => {
                Some(format!("({} {op} {})", self.natural(x)?, self.natural(y)?))
            }
            Expr::Power(x, k) => Some(format!("({}^{k})", self.natural(x)?)),
            Expr::Scalar(name, xs)
                if name == "mod"
                    && xs.len() == 2
                    && matches!(&xs[1],Expr::Number(q) if q>&Q::zero()) =>
            {
                Some(format!(
                    "({} % {})",
                    self.natural(&xs[0])?,
                    self.natural(&xs[1])?
                ))
            }
            _ => None,
        }
    }

    // Place each conjunct at the first depth where all its operands
    // are bound. Count visited prefixes before emitting the nested fold.
    fn prefix_proof(&self, a: &Answer, mut room: usize) -> Option<String> {
        let fields = self.deferred.as_ref()?;
        if self
            .axes
            .iter()
            .any(|a| a.choice != Choice::Independent || a.values.iter().any(|v| *v < 0))
        {
            return None;
        }
        let mut stages = vec![vec![]; self.axes.len()];
        let mut stack = self.filters.iter().collect::<Vec<_>>();
        while let Some(filter) = stack.pop() {
            match filter {
                Predicate::All(children) => stack.extend(children),
                Predicate::Any(_) => return None,
                Predicate::Atom(i, _) => {
                    let e = fields.tests.get(*i)?;
                    let Expr::Apply('-', x, y) = e else {
                        return None;
                    };
                    let (u, v) = (self.natural(x)?, self.natural(y)?);
                    let mask = e.variables();
                    let at = self
                        .axes
                        .iter()
                        .rposition(|a| mask & (1 << a.coordinate) != 0)
                        .unwrap_or(0);
                    stages[at].push((filter, e, filter.render(&|_, op| format!("({u} {op} {v})"))));
                }
            }
        }
        let (mut body, claim) = match (&self.fold, a) {
            (Fold::Sum, Answer::Value { value }) => (
                format!("[{}]", self.natural(&fields.target)?),
                format!("output.sum = {value}"),
            ),
            (Fold::Count, Answer::Count { count }) => {
                ("[1]".to_string(), format!("output.length = {count}"))
            }
            _ => return None,
        };
        let mut frontier = vec![vec![]];
        for (axis, tests) in self.axes.iter().zip(&stages) {
            let mut next = vec![];
            for row in frontier {
                for &v in &axis.values {
                    room = room.checked_sub(1)?;
                    let mut values = row.clone();
                    values.push((Expr::Variable(axis.coordinate), Q::from_integer(v.into())));
                    let mut keep = true;
                    for (f, e, _) in tests {
                        let x = e.evaluate(&values).ok()?;
                        if !f.test(&|_| x.cmp(&Q::zero())) {
                            keep = false;
                            break;
                        }
                    }
                    if keep {
                        next.push(values)
                    }
                }
            }
            frontier = next;
        }
        for (axis, tests) in self.axes.iter().zip(stages).rev() {
            if !tests.is_empty() {
                let test = tests
                    .into_iter()
                    .map(|(_, _, s)| s)
                    .collect::<Vec<_>>()
                    .join(" ∧ ");
                body = format!("if {test} then ({body}) else []");
            }
            let name = format!("v{}", axis.coordinate);
            let name = if body.contains(&name) { &name } else { "_" };
            body = format!(
                "({:?} : List Nat).flatMap fun {name} => {body}",
                axis.values
            );
        }
        Some(format!("import Std\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 8192\ndef output : List Nat := {body}\ntheorem certified : {claim} := by decide +kernel\n#print axioms certified\n"))
    }

    pub(in crate::goal) fn proof(&self, p: &Problem, a: &Answer, work: usize) -> Result<String> {
        // Each prefix of k picked positions occurs exactly once in
        // increasing order. Count C(n,k) incrementally, per pick group.
        let (mut width, mut cost) = (1usize, 0usize);
        for axis in &self.axes {
            if axis.choice == Choice::Pick {
                width = width
                    .checked_mul(axis.values.len().saturating_sub(axis.preceding))
                    .ok_or("Lean enumeration limit")?
                    / (axis.preceding + 1);
            } else if axis.choice == Choice::Draw {
                width = width
                    .checked_mul(axis.values.len().saturating_sub(axis.preceding))
                    .ok_or("Lean enumeration limit")?;
            } else {
                width = width
                    .checked_mul(axis.values.len())
                    .ok_or("Lean enumeration limit")?;
            }
            cost = cost.checked_add(width).ok_or("Lean enumeration limit")?;
            if cost > work {
                return self
                    .prefix_proof(a, work)
                    .ok_or_else(|| "Lean enumeration limit".into());
            }
        }
        let (fixed, tests, target) = if let Some(fields) = &self.deferred {
            (&[][..], fields.tests.as_slice(), &fields.target)
        } else {
            let (fixed, tests) = p.original.split_at(self.fixed);
            (fixed, tests, &p.target.as_ref().ok_or(BAD)?.0)
        };
        let target = target.lean_over("Rat");
        let value = match a {
            Answer::Count { count } => count,
            Answer::Value { value } => value,
            _ => return Err(BAD.into()),
        };
        let test = match self.fold {
            Fold::Probability(ref predicate) => {
                format!("(if {} then (1:Rat) else 0)", predicate.lean(tests))
            }
            _ => target,
        };
        let mut conditions = fixed
            .iter()
            .map(|e| format!("({} = 0)", e.lean_over("Rat")))
            .collect::<Vec<_>>();
        conditions.extend(self.filters.iter().map(|f| f.lean(tests)));
        if conditions.is_empty() {
            conditions.push("True".into())
        }
        conditions.extend(p.guards.iter().map(|g| format!("({})", g.claim())));
        let list = self.enumerate(format!(
            "if {} then [{test}] else []",
            conditions.join(" ∧ ")
        ));
        let y = format!("({value} : Rat)");
        let claim = match self.fold {
            Fold::Count => format!("output.length = {value}"),
            Fold::Sum => format!("output.sum = {y}"),
            Fold::Probability(_) | Fold::Expectation => {
                format!("output ≠ [] ∧ output.sum = (output.length : Rat) * {y}")
            }
            Fold::Find => format!("output ≠ [] ∧ output.all (fun v => v == {y}) = true"),
            Fold::Minimum | Fold::Maximum => {
                let cmp = if matches!(self.fold, Fold::Maximum) {
                    "≤"
                } else {
                    "≥"
                };
                format!("output.contains {y} = true ∧ output.all (fun v => decide (v {cmp} {y})) = true")
            }
        };
        let mut extra = String::new();
        let mut claim = claim;
        if let Some(fields) = &self.deferred {
            extra += super::SORT;
            extra += crate::goal::composition::NATURAL_DEFS;
            let mut domains = vec![];
            for e in tests.iter().chain([&fields.target]) {
                crate::goal::composition::scalar_guards(e, &mut domains);
            }
            if !domains.is_empty() {
                let failures =
                    self.enumerate(format!("if {} then [] else [()]", domains.join(" ∧ ")));
                extra += &format!("def invalid : List Unit := {failures}\n");
                claim = format!("invalid = [] ∧ ({claim})");
            }
        }
        let theorem = p.theorem("", &claim, "by decide +kernel");
        Ok(format!("import Std\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 8192\n{extra}def output : List Rat := {list}\n{theorem}\n#print axioms certified\n"))
    }
    fn enumerate(&self, mut list: String) -> String {
        for (i, axis) in self.axes.iter().enumerate().rev() {
            if axis.preceding > 0 && axis.choice == Choice::Draw {
                let valid = (i - axis.preceding..i)
                    .map(|j| format!("_j{j} ≠ _j{i}"))
                    .collect::<Vec<_>>()
                    .join(" ∧ ");
                list = format!("if {valid} then ({list}) else []");
            }
            let v = format!("v{}", axis.coordinate);
            let name = if list.contains(&v) { &v } else { "_" };
            let mut domain = format!("({:?} : List Rat).zipIdx", axis.values);
            if axis.choice == Choice::Pick && axis.preceding > 0 {
                domain = format!("({domain}.drop (_j{} + 1))", i - 1);
            }
            list = format!("{domain}.flatMap fun ({name}, _j{i}) => {list}");
        }
        list
    }
}
