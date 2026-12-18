//! Fold a finite space by its remaining observations. Partial assignments
//! that leave identical coefficient vectors and available positions have
//! indistinguishable continuations. Keep their combined multiplicity.
use super::{model, theory, Goal, Problem, LIMIT};
use crate::{
    goal::{Answer, IndexTrial, Trial},
    polynomial::Terms,
    Int, Rational as Q, Result,
};
use num_traits::Zero;
use std::collections::{BTreeMap, HashMap};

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

fn parts(s: &str, separator: char) -> Result<Vec<&str>> {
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
            if rows.len() >= 8 {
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

enum Fold {
    Count,
    Probability(Predicate),
    Expectation,
    Sum,
    Minimum,
    Maximum,
    Find,
}

pub(in crate::goal) struct Space {
    axes: Vec<Axis>,
    fold: Fold,
    filters: Vec<Predicate>,
    fixed: usize,
}

fn values(s: &str) -> Result<Vec<i32>> {
    let int = |v: &str| v.trim().parse::<i32>().map_err(|_| BAD.to_string());
    let xs = if let Some(inner) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        inner.split(',').map(int).collect::<Result<Vec<_>>>()?
    } else {
        let (a, b) = s.split_once("..").ok_or(BAD)?;
        let (a, b) = (int(a)?, int(b)?);
        if i64::from(b) - i64::from(a) >= 64 {
            return Err(LIMIT.into());
        }
        (a..=b).collect()
    };
    if xs.is_empty() || xs.len() > 64 {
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

pub(super) fn read(body: &str) -> Result<Problem> {
    let (facts, goal) = body.rsplit_once(';').ok_or(BAD)?;
    let mut tests = vec![];
    let mut filters = vec![];
    let (fold, query) = observation(goal.trim(), &mut tests)?;
    let mut names = vec![];
    let mut axes = vec![];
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
        let xs = values(domain.trim())?;
        let ids = ids.split(',').map(str::trim).collect::<Vec<_>>();
        if names.len() + ids.len() > 8 {
            return Err(LIMIT.into());
        }
        for (i, &id) in ids.iter().enumerate() {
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
    rows.extend(tests);
    rows.push(format!("find {query}"));
    // A named attribute must be computed from the bound positions. Never
    // assign arbitrary probability mass to an unresolved continuous input.
    let expanded = theory::expand(&rows.join("; "), &names)?;
    let mut p = model::read(&expanded)?;
    if p.vars.len() != names.len() {
        return Err("unbound space coordinate".into());
    }
    for (axis, name) in axes.iter_mut().zip(names) {
        axis.coordinate = p.vars.iter().position(|v| v == name).ok_or(BAD)?;
    }
    p.task = Goal::Measure;
    p.space = Some(Space {
        axes,
        fold,
        filters,
        fixed: p.rows.len().checked_sub(atoms).ok_or(BAD)?,
    });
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
    fn apply(&self, coeffs: &[Int], pos: usize) -> Vec<Int> {
        let mut row = vec![Int::zero(); self.width];
        for (&(j, k), c) in self.slots.iter().zip(coeffs) {
            if !c.is_zero() {
                row[j] += c * &self.powers[pos][k]
            }
        }
        row
    }
}

type States = HashMap<(u64, Vec<Int>), u64>;

impl Axis {
    fn advance(&self, used: u64, j: usize) -> Option<u64> {
        let bit = 1u64 << j;
        match self.choice {
            Choice::Draw if used & bit != 0 => return None,
            Choice::Pick if bit <= used => return None,
            _ => {}
        }
        Some(if self.last {
            0
        } else if self.choice == Choice::Pick {
            bit
        } else {
            used | bit
        })
    }
}

impl Space {
    fn distribution(&self, polys: &[&Terms], left: &mut usize) -> Result<(States, usize)> {
        if polys.len() + polys.iter().map(|p| p.len()).sum::<usize>() > 128 {
            return Err(LIMIT.into());
        }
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
        let mut states = HashMap::from([((0, initial), 1u64)]);
        let mut visited = 1;
        for axis in &self.axes {
            let step = Step::prepare(axis, &mut terms, polys.len(), self.axes.len())?;
            let mut next = HashMap::new();
            for ((used, row), weight) in states {
                for j in 0..axis.values.len() {
                    *left = left.checked_sub(1).ok_or("budget exhausted")?;
                    if let Some(mask) = axis.advance(used, j) {
                        let child = step.apply(&row, j);
                        *next.entry((mask, child)).or_insert(0) += weight;
                    }
                }
            }
            visited += next.len();
            states = next;
        }
        Ok((states, visited))
    }

    pub(in crate::goal) fn solve(
        &self,
        p: &Problem,
        left: &mut usize,
        trace: &mut Vec<Trial>,
    ) -> Result<Answer> {
        let (_, terms, den) = p.target.as_ref().ok_or(BAD)?;
        if den.bits() > 1024
            || p.rows.iter().any(|(_, d)| d.bits() > 1024)
            || p.guards.iter().any(|g| g.finite().1.bits() > 1024)
        {
            return Err(LIMIT.into());
        }
        let mut polys = vec![terms];
        polys.extend(p.rows.iter().map(|(ts, _)| ts));
        polys.extend(p.guards.iter().map(|g| g.finite().0));
        let (states, visited) = self.distribution(&polys, left)?;
        let mut count = 0u64;
        let mut sum = Int::zero();
        let mut low: Option<Int> = None;
        let mut high: Option<Int> = None;
        for ((_, row), weight) in states {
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
                continue;
            }
            let x = &row[0];
            count += weight;
            match self.fold {
                Fold::Count => {}
                Fold::Sum | Fold::Expectation => sum += x * weight,
                Fold::Probability(ref predicate) => {
                    if predicate.holds(tests) {
                        sum += weight
                    }
                }
                _ => {
                    if low.as_ref().is_none_or(|v| x < v) {
                        low = Some(x.clone())
                    }
                    if high.as_ref().is_none_or(|v| x > v) {
                        high = Some(x.clone())
                    }
                }
            }
        }
        trace.push(Trial {
            depth: 0,
            equations: p.rows.len() + p.guards.len(),
            coordinates: p.vars.len(),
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
            Fold::Sum => Q::new(sum, den.clone()),
            _ if count == 0 => return Err(EMPTY.into()),
            Fold::Expectation => Q::new(sum, den * count),
            Fold::Probability(_) => Q::new(sum, count.into()),
            Fold::Find if low != high => return Err("quantity varies".into()),
            Fold::Maximum => Q::new(high.ok_or(EMPTY)?, den.clone()),
            Fold::Minimum | Fold::Find => Q::new(low.ok_or(EMPTY)?, den.clone()),
        };
        Ok(Answer::Value {
            value: v.to_string(),
        })
    }

    // Lean enumerates input positions independently. In particular it never
    // sees a native cache key, transition, multiplicity or feasible count.
    pub(in crate::goal) fn proof(&self, p: &Problem, a: &Answer) -> Result<String> {
        // The independent verifier visits the uncompressed product.
        let (mut width, mut cost) = (1usize, 0usize);
        for a in &self.axes {
            width *= a.values.len();
            cost += width;
            if cost > 16384 {
                return Err("Lean enumeration limit".into());
            }
        }
        let (fixed, tests) = p.original.split_at(self.fixed);
        let target = p.target.as_ref().ok_or(BAD)?.0.lean_over("Rat");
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
        for (i, axis) in self.axes.iter().enumerate() {
            for j in i - axis.preceding..i {
                let cmp = if axis.choice == Choice::Pick {
                    "<"
                } else {
                    "≠"
                };
                conditions.push(format!("_j{j} {cmp} _j{i}"));
            }
        }
        let mut list = format!("if {} then [{test}] else []", conditions.join(" ∧ "));
        for (i, axis) in self.axes.iter().enumerate().rev() {
            let v = format!("v{}", axis.coordinate);
            if !list.contains(&v) {
                list = format!(
                    "({:?} : List Rat).zipIdx.flatMap fun (_, _j{i}) => {list}",
                    axis.values
                )
            } else {
                list = format!(
                    "({:?} : List Rat).zipIdx.flatMap fun ({v}, _j{i}) => {list}",
                    axis.values
                )
            }
        }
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
        let theorem = p.theorem("", &claim, "by decide +kernel");
        Ok(format!("import Std\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 8192\ndef output : List Rat := {list}\n{theorem}\n#print axioms certified\n"))
    }
}
