//! Project only the quantities shared by an observation and its premises.
//! A local example establishes attainability, never coverage. Each subsequent
//! projection is conditioned on the earlier choices in the same component.
use super::{
    finite,
    input::{self, Expr},
    projection, Answer, Goal, Problem, Projection, DEFAULT_BUDGET, Q,
};
use crate::Result;
use num_traits::{ToPrimitive, Zero};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "goal_composition_lean.rs"]
mod lean;
#[path = "goal_moments.rs"]
mod moments;
pub(super) use lean::{guards as scalar_guards, scalar_term, NATURAL_DEFS};

const LIMIT: &str = "composition limit";
const INVALID: &str = "invalid composition";
const MAX_STEPS: usize = 128;
const MAX_ROWS: usize = 256;
type Point = BTreeMap<String, String>;
// Cover every value of the equations, even when its first example fails
// a guard. A value can be reported only with an admissible witness.
type Values = BTreeMap<Q, Option<Point>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// Project expressions shared with links or the requested observation.
    Shared,
    /// Project operands against the complete system.
    Whole,
    /// Recover coordinates in blocks before checking the links.
    Coordinates,
    /// Keep every equation in its connected component.
    Connected,
    /// Replay the bounded integer index instead of projection identities.
    Finite,
    /// Prove a single rational operand under the original declarations.
    Determined,
    /// Recover a multiset from a full sequence of power sums.
    Moments,
    /// Resolve signs of independent linear forms with determined squares.
    SquareForms,
    /// Propagate known products through a rank-one symmetric matrix.
    Products,
    /// Eliminate among the premises before reducing the observation.
    Relations,
    /// Both attained bounds coincide on the original constrained model.
    Bounds,
    /// Eliminate dependent coordinates using the proven affine hull.
    Observables,
    /// Reuse proven intermediate equalities in a final projection.
    Reductions,
    /// A finite range that holds every integer point has none.
    IntegerRange,
    /// No residues for this modulus satisfy the integer equations.
    Residues { modulus: u64 },
}

/// Entries are ordered by component, field and preceding values. The verifier
/// derives the field, premises and exact number of children of every entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Composition {
    pub plan: Plan,
    pub steps: Vec<Split>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reductions: Vec<Reduction>,
}

/// A polynomial question in declaration order. An absent projection
/// requires replay of matching attained bounds for this exact question.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reduction {
    pub terms: Vec<(Vec<usize>, String)>,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projection: Option<Projection>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Split {
    pub values: Vec<String>,
    pub examples: Vec<Point>,
    pub projection: Projection,
}

impl Expr {
    fn children(&self, mut f: impl FnMut(&Expr)) {
        match self {
            Self::Number(_) | Self::Variable(_) => (),
            Self::Power(x, _) => f(x),
            Self::Apply(_, x, y) => {
                f(x);
                f(y);
            }
            Self::Scalar(_, xs) | Self::Variance { values: xs, .. } => xs.iter().for_each(f),
        }
    }

    pub(super) fn variables(&self) -> u16 {
        if let Self::Variable(i) = self {
            return 1 << i;
        }
        let mut mask = 0;
        self.children(|x| mask |= x.variables());
        mask
    }

    pub(super) fn symbolic(&self) -> bool {
        // A variable divisor needs a domain proof even if the whole
        // quotient would cancel. Project its operands before dividing.
        let mut call = matches!(self, Self::Scalar(..))
            || matches!(self, Self::Apply('/', _, d) if d.variables() != 0);
        self.children(|x| call |= x.symbolic());
        call
    }

    pub(super) fn valid_observation(&self) -> bool {
        if matches!(self, Self::Variance { .. }) {
            return false;
        }
        let mut valid = true;
        self.children(|x| valid &= x.valid_observation());
        valid
    }

    // Only read proved observations, never the unobserved coordinates of
    // an example. Check partial operations even if a later product is zero.
    pub(super) fn evaluate(&self, facts: &[(Expr, Q)]) -> Result<Q> {
        if let Some((_, q)) = facts.iter().find(|(e, _)| e == self) {
            return Ok(q.clone());
        }
        let q = match self {
            Self::Number(q) => q.clone(),
            Self::Power(a, k) => a.evaluate(facts)?.pow(*k as i32),
            Self::Apply(op, a, b) => {
                let a = a.evaluate(facts)?;
                let b = b.evaluate(facts)?;
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' if !b.is_zero() => a / b,
                    _ => return Err(INVALID.into()),
                }
            }
            Self::Scalar(name, xs) => input::scalar_value(
                name,
                xs.iter()
                    .map(|x| x.evaluate(facts))
                    .collect::<Result<_>>()?,
            )?,
            _ => return Err(INVALID.into()),
        };
        if q.numer().bits() > 1024 || q.denom().bits() > 1024 {
            return Err(LIMIT.into());
        }
        Ok(q)
    }

    // Abstract every occurrence of the same polynomial operand. No other
    // unknown may enter the scalar calculation, even in a cancelled term.
    fn bind_operand(&mut self, field: &Expr) -> Result<()> {
        if self == field {
            *self = Self::Variable(0);
            return Ok(());
        }
        match self {
            Self::Number(_) => Ok(()),
            Self::Power(x, _) => x.bind_operand(field),
            Self::Apply(_, x, y) => {
                x.bind_operand(field)?;
                y.bind_operand(field)
            }
            Self::Scalar(_, xs) => xs.iter_mut().try_for_each(|x| x.bind_operand(field)),
            _ => Err(INVALID.into()),
        }
    }

    fn covered(&self, fields: &[Expr]) -> bool {
        if fields.contains(self) {
            return true;
        }
        let mut complete = !matches!(self, Self::Variable(_));
        self.children(|x| complete &= x.covered(fields));
        complete
    }

    pub(super) fn collect_fields(&self, mask: u16, fields: &mut Vec<Expr>) {
        let vars = self.variables();
        if vars & mask == 0 || self.covered(fields) {
            return;
        }
        if vars & !mask == 0 && !self.symbolic() && self.lower().is_ok() {
            fields.push(self.clone());
        } else {
            self.children(|x| x.collect_fields(mask, fields));
        }
    }
}

struct Block {
    vars: Vec<usize>,
    rows: Vec<usize>,
    fields: Vec<Expr>,
}

fn all_axes(p: &Problem) -> u16 {
    ((1u32 << p.vars.len()) - 1) as u16
}

pub(super) fn closure(mut mask: u16, sets: &[u16]) -> u16 {
    loop {
        let old = mask;
        for &s in sets {
            if mask & s != 0 {
                mask |= s
            }
        }
        if mask == old {
            return mask;
        }
    }
}

// Equations connecting otherwise disjoint systems may be postponed, but
// never discarded. Test them on the joined observations before evaluating.
fn partition(p: &Problem, target: &Expr, plan: Plan) -> Result<(Vec<Block>, Vec<usize>)> {
    let masks = p.original.iter().map(Expr::variables).collect::<Vec<_>>();
    let mut groups = masks.clone();
    if plan == Plan::Whole {
        groups.fill(all_axes(p));
    } else if plan != Plan::Connected {
        for s in &mut groups {
            if s.count_ones() > 2 {
                *s = 0
            }
        }
        for i in 0..groups.len() {
            let pair = groups[i];
            if pair.count_ones() != 2 {
                continue;
            }
            groups[i] = 0;
            let rest = groups.iter().fold(0, |m, x| m | x);
            let first = 1 << pair.trailing_zeros();
            if pair & !rest != 0 || closure(first, &groups) & pair == pair {
                groups[i] = pair
            }
        }
    }
    let links: Vec<_> = (0..masks.len()).filter(|&i| groups[i] == 0).collect();
    let mut blocks = Vec::new();
    let mut remaining = all_axes(p);
    while remaining != 0 {
        let mask = closure(1 << remaining.trailing_zeros(), &groups);
        remaining &= !mask;
        let vars = (0..p.vars.len())
            .filter(|i| mask & (1 << i) != 0)
            .collect::<Vec<_>>();
        let rows = (0..groups.len())
            .filter(|&i| groups[i] & mask != 0)
            .collect::<Vec<_>>();
        if rows.is_empty() {
            return Err(INVALID.into());
        }
        let mut fields = vec![];
        if matches!(plan, Plan::Shared | Plan::Whole) {
            for &i in &links {
                p.original[i].collect_fields(mask, &mut fields)
            }
            if target.variables() & !mask == 0
                && !target.symbolic()
                && !matches!(target, Expr::Variable(_))
            {
                target.children(|e| e.collect_fields(mask, &mut fields));
            } else {
                target.collect_fields(mask, &mut fields)
            }
        } else {
            fields.extend(vars.iter().copied().map(Expr::Variable));
        }
        if fields.is_empty() {
            fields.push(Expr::Number(Q::zero()))
        }
        if fields.len() > 8 {
            return Err(LIMIT.into());
        }
        blocks.push(Block { vars, rows, fields });
    }
    Ok((blocks, links))
}

type Facts = Vec<(Expr, Q)>;
#[derive(Clone, Default)]
struct Row {
    facts: Facts,
    point: Point,
}

impl Block {
    fn problem(&self, p: &Problem, mapping: &[Expr]) -> Result<Problem> {
        let original = self
            .rows
            .iter()
            .map(|&i| p.original[i].substitute(mapping, &mut 512))
            .collect::<Result<Vec<_>>>()?;
        let rows = original
            .iter()
            .map(|e| e.compile(self.vars.len()))
            .collect::<Result<_>>()?;
        Ok(Problem {
            task: Goal::Image,
            vars: self.vars.iter().map(|&i| p.vars[i].clone()).collect(),
            rows,
            original,
            target: None,
            objective: None,
            finite: None,
            positive_rows: None,
            quotient: None,
            space: None,
            real_coordinates: false,
            rational: false,
            periodic: None,
            clauses: vec![],
            unit: None,
            interpretation: None,
            guards: vec![],
            checks: vec![],
            sum: None,
            matrix: None,
            calculus: None,
        })
    }

    fn table(&self, p: &Problem, run: &mut Run) -> Result<Vec<Row>> {
        let mut mapping = vec![Expr::Number(Q::zero()); p.vars.len()];
        for (i, &j) in self.vars.iter().enumerate() {
            mapping[j] = Expr::Variable(i)
        }
        let mut local = self.problem(p, &mapping)?;
        let mut rows = vec![Row::default()];
        for (index, field) in self.fields.iter().enumerate() {
            let expr = field.substitute(&mapping, &mut 512)?;
            let (terms, den) = expr.compile(self.vars.len())?;
            local.target = Some((expr, terms, den));
            let mut next = vec![];
            for row in rows {
                local.original.truncate(self.rows.len());
                local.rows.truncate(self.rows.len());
                for (e, v) in &row.facts {
                    let lhs = e.substitute(&mapping, &mut 512)?;
                    let cond = Expr::Apply('-', Box::new(lhs), Box::new(Expr::Number(v.clone())));
                    local.rows.push(cond.compile(self.vars.len())?);
                    local.original.push(cond);
                }
                if local.rows.len() > 8 {
                    return Err(LIMIT.into());
                }
                let step = run.split(&local, self, index, &row.facts)?;
                for (v, point) in step.values.iter().zip(&step.examples) {
                    if next.len() >= MAX_ROWS {
                        return Err(LIMIT.into());
                    }
                    let mut facts = row.facts.clone();
                    facts.push((field.clone(), projection::number(v)?));
                    next.push(Row {
                        facts,
                        point: point.clone(),
                    });
                }
            }
            rows = next;
        }
        Ok(rows)
    }
}

enum Evidence<'a> {
    Record(&'a mut Vec<Split>),
    Replay(std::slice::Iter<'a, Split>),
}

struct Run<'a> {
    left: &'a mut usize,
    plan: Plan,
    steps: Evidence<'a>,
    lean: Option<&'a mut lean::Proof>,
}

impl Run<'_> {
    fn spend(&mut self, n: usize) -> Result<()> {
        *self.left = self.left.checked_sub(n).ok_or("budget exhausted")?;
        Ok(())
    }

    fn split(
        &mut self,
        p: &Problem,
        block: &Block,
        index: usize,
        prefix: &Facts,
    ) -> Result<&Split> {
        self.spend(1)?;
        let step = match &mut self.steps {
            Evidence::Replay(steps) => {
                let step = steps.next().ok_or(INVALID)?;
                step.projection
                    .check_cover(p, &step.values, &step.examples, self.left)?;
                step
            }
            Evidence::Record(steps) => {
                if steps.len() >= MAX_STEPS {
                    return Err(LIMIT.into());
                }
                let (answer, projection) = projection::discover(p, self.left)?;
                let Answer::Image { values, examples } = answer else {
                    return Err(INVALID.into());
                };
                steps.push(Split {
                    values,
                    examples,
                    projection,
                });
                steps.last().unwrap()
            }
        };
        if let Some(proof) = self.lean.as_deref_mut() {
            proof.cover(block, index, p, prefix, step)?;
        }
        Ok(step)
    }

    fn compose(&mut self, p: &Problem, target: &Expr) -> Result<Values> {
        self.spend(1)?;
        if !target.valid_observation() {
            return Err(INVALID.into());
        }
        if let Some(domain) = p.finite {
            if self.plan != Plan::Finite {
                return Err(INVALID.into());
            }
            let (_, _, graph) = finite::constrained(p, domain, self.left, &mut vec![])?;
            let n = graph.count().to_usize().ok_or(LIMIT)?;
            self.spend(n)?;
            let mut values = Values::new();
            let check = !p.guards.is_empty() && !p.natural_domain();
            for address in 0..n {
                let point = graph.point(&address.into())?;
                // The index covers the equations. Test the remaining
                // conditions before evaluating a possibly partial target.
                if check {
                    let coords = point
                        .iter()
                        .map(|n| Q::from_integer(n.clone().into()))
                        .collect::<Vec<_>>();
                    if !p.admissible(&coords, self.left)? {
                        continue;
                    }
                }
                let facts = point
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (Expr::Variable(i), Q::from_integer(n.clone().into())))
                    .collect::<Vec<_>>();
                let v = target.evaluate(&facts)?;
                values.entry(v).or_insert_with(|| {
                    Some(
                        p.vars
                            .iter()
                            .cloned()
                            .zip(point.iter().map(ToString::to_string))
                            .collect(),
                    )
                });
                if values.len() > MAX_ROWS {
                    return Err(LIMIT.into());
                }
            }
            return Ok(values);
        }
        if self.plan == Plan::Finite {
            return Err(INVALID.into());
        }
        let (blocks, mut pending) = partition(p, target, self.plan)?;
        let mut product = vec![Row::default()];
        let mut seen = 0;
        for block in blocks {
            let rows = block.table(p, self)?;
            for i in block.vars {
                seen |= 1 << i
            }
            let active = pending
                .iter()
                .copied()
                .filter(|&i| p.original[i].variables() & !seen == 0)
                .collect::<Vec<_>>();
            pending.retain(|i| !active.contains(i));
            let mut joined = vec![];
            for a in &product {
                for b in &rows {
                    self.spend(1)?;
                    let mut facts = a.facts.clone();
                    facts.extend_from_slice(&b.facts);
                    let mut accepted = true;
                    for &i in &active {
                        if !p.original[i].evaluate(&facts)?.is_zero() {
                            accepted = false;
                            break;
                        }
                    }
                    if !accepted {
                        continue;
                    }
                    if joined.len() >= MAX_ROWS {
                        return Err(LIMIT.into());
                    }
                    let mut point = a.point.clone();
                    point.extend(b.point.clone());
                    joined.push(Row { facts, point });
                }
            }
            product = joined;
            if product.is_empty() {
                return Ok(Values::new());
            }
        }
        if !pending.is_empty() {
            return Err(INVALID.into());
        }
        let mut values = Values::new();
        for row in product {
            self.spend(1)?;
            let v = target.evaluate(&row.facts)?;
            let example = values.entry(v.clone()).or_default();
            if example.is_some() {
                continue;
            }
            let point = p
                .vars
                .iter()
                .map(|name| projection::number(row.point.get(name).ok_or(INVALID)?))
                .collect::<Result<Vec<_>>>()?;
            let facts = point
                .iter()
                .cloned()
                .enumerate()
                .map(|(i, q)| (Expr::Variable(i), q))
                .collect::<Vec<_>>();
            if !p.satisfies(&point) || target.evaluate(&facts)? != v {
                return Err(INVALID.into());
            }
            if p.admissible(&point, self.left)? {
                *example = Some(row.point);
            }
        }
        Ok(values)
    }
}

fn answer(task: Goal, values: Values) -> Result<Answer> {
    match task {
        Goal::Determine if values.len() == 1 => {
            let (v, example) = values.into_iter().next().unwrap();
            Ok(Answer::Determined {
                value: v.to_string(),
                example: example.ok_or("missing admissible witness")?,
            })
        }
        Goal::Image => {
            let (values, examples) = values
                .into_iter()
                .map(|(v, x)| Some((v.to_string(), x?)))
                .collect::<Option<(_, _)>>()
                .ok_or(INVALID)?;
            Ok(Answer::Image { values, examples })
        }
        _ => Err("unresolved observation".into()),
    }
}

// An unrestricted image may include an excluded root, or lack a rational
// example. Ask the original model for the operand itself in that case.
// The projection must prove both uniqueness and attainment.
fn operand(p: &mut Problem, mut target: Expr) -> Result<Expr> {
    if p.task != Goal::Determine
        || p.finite.is_some()
        || !target.symbolic()
        || !target.valid_observation()
    {
        return Err(INVALID.into());
    }
    let mut fields = vec![];
    target.collect_fields(all_axes(p), &mut fields);
    if fields.len() != 1 {
        return Err(INVALID.into());
    }
    let field = fields.remove(0);
    target.bind_operand(&field)?;
    let (terms, den) = field.compile(p.vars.len())?;
    p.target = Some((field, terms, den));
    Ok(target)
}

impl Split {
    fn apply(&self, expr: &Expr) -> Result<Answer> {
        let ([value], [example]) = (self.values.as_slice(), self.examples.as_slice()) else {
            return Err(INVALID.into());
        };
        let result = expr.evaluate(&[(Expr::Variable(0), projection::number(value)?)])?;
        Ok(Answer::Determined {
            value: result.to_string(),
            example: example.clone(),
        })
    }
}

fn search(
    p: &Problem,
    task: Goal,
    target: &Expr,
    left: &mut usize,
) -> Result<(Answer, Composition)> {
    let plans: &[_] = if p.finite.is_some() {
        &[Plan::Finite]
    } else {
        &[
            Plan::Shared,
            Plan::Coordinates,
            Plan::Whole,
            Plan::Connected,
        ]
    };
    let mut reason = INVALID.to_string();
    for &plan in plans {
        let mut proof = Composition {
            reductions: vec![],
            plan,
            steps: vec![],
        };
        // Preserve room for a different representation if a nonlinear
        // intermediate is more expensive to project than its coordinates.
        let allowance = if plan == Plan::Shared && p.vars.len() > 2 {
            (*left).min((*left).max(DEFAULT_BUDGET) / 4)
        } else {
            *left
        };
        let reserve = *left - allowance;
        let mut remaining = allowance;
        let mut run = Run {
            plan,
            left: &mut remaining,
            steps: Evidence::Record(&mut proof.steps),
            lean: None,
        };
        let result = run.compose(p, target);
        *left = if result.as_ref().err().map(String::as_str) == Some("budget exhausted") {
            reserve
        } else {
            reserve + remaining
        };
        match result {
            Ok(values) => return Ok((answer(task, values)?, proof)),
            Err(e) if e == "budget exhausted" && reserve == 0 => return Err(e),
            Err(e) => reason = e,
        }
    }
    Err(reason)
}

pub(super) struct Observation {
    problem: Problem,
    pub(super) task: Goal,
    target: Expr,
    moments: bool,
}

impl Observation {
    // Declared real coordinates need no extra domain interpretation.
    // Keep the original plans available for discovery and old proofs.
    fn real_model(&self) -> bool {
        self.problem.real_coordinates
            && self.problem.guards.is_empty()
            && self.problem.checks.is_empty()
            && self.problem.finite.is_none()
    }
}

// Keep the real-domain qualifier tied to the only composition plan that
// proves it. Search and replay must agree on the original domain.
pub(super) fn read(text: &str) -> Result<Observation> {
    let real_body = text.strip_suffix(" over the reals");
    if real_body.is_some_and(|body| body.contains(" over ") || !super::explicit_observation(body)) {
        return Err(INVALID.into());
    }
    let (problem, task, target) = input::observation(real_body.unwrap_or(text))?;
    Ok(Observation {
        problem,
        task,
        target,
        moments: real_body.is_some(),
    })
}

pub(super) fn discover(
    observation: Observation,
    left: &mut usize,
) -> Result<(Answer, Composition)> {
    if observation.moments || observation.real_model() {
        match moments::reduce(&observation, left, None, false) {
            Ok((answer, _)) => {
                return Ok((
                    answer,
                    Composition {
                        reductions: vec![],
                        plan: Plan::Moments,
                        steps: vec![],
                    },
                ))
            }
            Err(e) if observation.moments || e == "budget exhausted" => return Err(e),
            Err(_) => (),
        }
    }
    let Observation {
        problem: mut p,
        task,
        target,
        ..
    } = observation;
    if p.finite.is_none() && p.original.len() == 1 && matches!(target, Expr::Variable(_)) {
        return Err(INVALID.into());
    }
    let reason = match search(&p, task, &target, left) {
        Ok(found) => return Ok(found),
        Err(e) if e == "budget exhausted" || p.finite.is_some() => return Err(e),
        Err(e) => e,
    };
    if p.use_filtered_index() {
        return search(&p, task, &target, left);
    }
    if task == Goal::Determine && (p.real_coordinates || !p.guards.is_empty()) {
        if let Ok(expr) = operand(&mut p, target) {
            match projection::discover(&p, left) {
                Ok((Answer::Determined { value, example }, projection)) => {
                    let step = Split {
                        values: vec![value],
                        examples: vec![example],
                        projection,
                    };
                    return Ok((
                        step.apply(&expr)?,
                        Composition {
                            reductions: vec![],
                            plan: Plan::Determined,
                            steps: vec![step],
                        },
                    ));
                }
                Err(e) if e == "budget exhausted" => return Err(e),
                _ => (),
            }
        }
    }
    Err(reason)
}

impl Composition {
    pub(super) fn check(
        &self,
        text: &str,
        claimed: &Answer,
        emit: bool,
        mut left: usize,
    ) -> Result<String> {
        let observation = read(text)?;
        if observation.moments && self.plan != Plan::Moments {
            return Err(INVALID.into());
        }
        if self.plan == Plan::Moments {
            if !self.steps.is_empty() || (!observation.moments && !observation.real_model()) {
                return Err(INVALID.into());
            }
            let (answer, proof) = moments::reduce(&observation, &mut left, Some(claimed), emit)?;
            return if &answer == claimed {
                Ok(proof)
            } else {
                Err(INVALID.into())
            };
        }
        if self.steps.len() > MAX_STEPS {
            return Err(LIMIT.into());
        }
        let Observation {
            problem: mut p,
            task,
            target,
            ..
        } = observation;
        if self.plan == Plan::Determined {
            let [step] = self.steps.as_slice() else {
                return Err(INVALID.into());
            };
            let expr = operand(&mut p, target)?;
            step.projection
                .check_cover(&p, &step.values, &step.examples, &mut left)?;
            let Answer::Determined { value, .. } = claimed else {
                return Err(INVALID.into());
            };
            if &step.apply(&expr)? != claimed {
                return Err(INVALID.into());
            }
            if !emit {
                return Ok(String::new());
            }
            p.checks.push(input::Check::observation(
                expr,
                projection::number(&step.values[0])?,
                projection::number(value)?,
            ));
            return step.projection.lean(
                &p,
                &Answer::Determined {
                    value: step.values[0].clone(),
                    example: step.examples[0].clone(),
                },
            );
        }
        if self.plan == Plan::Finite && p.finite.is_none() && !p.use_filtered_index() {
            return Err(INVALID.into());
        }
        let mut lean = lean::Proof::default();
        let mut run = Run {
            plan: self.plan,
            left: &mut left,
            steps: Evidence::Replay(self.steps.iter()),
            lean: emit.then_some(&mut lean),
        };
        let values = run.compose(&p, &target)?;
        if !matches!(run.steps, Evidence::Replay(iter) if iter.len() == 0)
            || &answer(task, values)? != claimed
        {
            return Err(INVALID.into());
        }
        if emit {
            lean.finish(&p, &target, claimed)
        } else {
            Ok(String::new())
        }
    }
}
