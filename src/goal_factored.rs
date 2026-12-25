//! Preserve the observation when expanding every named expression into
//! polynomial coordinates would exceed the dense reader's limits.
use super::{model, space, Expr, Goal, Problem, ReadMode, LIMIT, SYNTAX};
use crate::{
    goal::{Answer, ResourceUsage, Trial},
    Result,
};
use indexmap::IndexSet;
use num_traits::ToPrimitive;
use serde::Serialize;
use std::collections::HashSet;

#[path = "goal_attainment.rs"]
mod attainment;
pub(in crate::goal) use attainment::cone;
#[path = "goal_consequence.rs"]
mod consequence;
pub use consequence::{
    Bound as PartialBound, Direction as BoundDirection, Step as BoundStep, SCHEMA as BOUND_SCHEMA,
};
#[path = "goal_cube.rs"]
mod cube;
#[path = "goal_frontier.rs"]
mod frontier;
#[path = "goal_images.rs"]
mod images;
#[path = "goal_implications.rs"]
mod implications;
#[path = "goal_orbit_intervals.rs"]
mod intervals;
#[path = "goal_orders.rs"]
mod orders;
#[path = "goal_posets.rs"]
mod posets;
#[path = "goal_rectangles.rs"]
mod rectangles;
#[path = "goal_sublevel.rs"]
mod sublevel;
#[path = "goal_table_lean.rs"]
mod table;
#[path = "goal_volume.rs"]
mod volume;

#[derive(Debug, Serialize)]
pub struct Factorization {
    pub variables: usize,
    pub nodes: usize,
    pub constraints: usize,
    pub all_different: usize,
    pub forced: usize,
    pub additive_terms: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_images: Option<usize>,
}

type Id = usize;
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Node {
    Var(usize),
    Num(i128),
    Binary(char, Id, Id),
    Power(Id, u32),
    Det(Vec<Id>),
}

#[derive(Clone, PartialEq)]
enum Domain {
    Natural,
    Integer,
    Real,
    Nonnegative,
    Positive,
    Finite(Vec<i32>),
}

enum Counting {
    Choices(implications::Choices),
    Cycle(cube::Cycle),
    Rectangle(rectangles::Rectangle),
    Relations(posets::Relations),
}

#[derive(Default)]
pub(in crate::goal) struct Graph {
    nodes: IndexSet<Node>,
    domains: Vec<Domain>,
    rows: Vec<(Id, &'static str, Id)>,
    distinct: Vec<Id>,
    target: Id,
    witness: bool,
    measure: Option<frontier::Measure>,
    search: Option<sublevel::Search>,
    images: Option<images::Images>,
    count: Option<Counting>,
    cover: Option<frontier::Board>,
}

impl Graph {
    fn binary_axes(&self) -> bool {
        self.domains
            .iter()
            .all(|d| matches!(d,Domain::Finite(v) if matches!(v.as_slice(),[0,1]|[1,0])))
    }

    pub(in crate::goal) fn retry_extremum(&self, task: Goal) -> bool {
        self.geometric_candidate(task)
            || self.support_candidate()
            || self.fit_candidate(task)
            || task == Goal::Maximum
                && (self.coefficient_candidate()
                    || self.trace_candidate()
                    || self.action_candidate())
    }

    fn intern(&mut self, e: &Expr, axes: bool) -> Result<Id> {
        let n = match e {
            // Scalar symbols, including let definitions, point into this arena.
            Expr::Variable(i) => return Ok(*i),
            Expr::Number(q) if q.is_integer() => Node::Num(q.numer().to_i128().ok_or(LIMIT)?),
            Expr::Apply(op @ ('+' | '-' | '*'), a, b) => {
                Node::Binary(*op, self.intern(a, axes)?, self.intern(b, axes)?)
            }
            Expr::Power(x, k) => Node::Power(self.intern(x, axes)?, *k as u32),
            Expr::Scalar(op, xs) if op == "max" || axes && op == "min" => {
                let op = if op == "max" { '>' } else { '<' };
                let mut args = xs.iter();
                let mut a = self.intern(args.next().ok_or(SYNTAX)?, axes)?;
                for b in args {
                    let b = self.intern(b, axes)?;
                    a = self.nodes.insert_full(Node::Binary(op, a, b)).0;
                }
                return Ok(a);
            }
            // Only the axes compiler proves the operand bounds below.
            Expr::Scalar(op, xs) if axes && op == "abs" => {
                let a = self.intern(&xs[0], true)?;
                let zero = self.nodes.insert_full(Node::Num(0)).0;
                let b = self.nodes.insert_full(Node::Binary('-', zero, a)).0;
                Node::Binary('>', a, b)
            }
            Expr::Scalar(op, xs) if axes && op == "mod" => {
                Node::Binary('%', self.intern(&xs[0], true)?, self.intern(&xs[1], true)?)
            }
            Expr::Scalar(op, xs) if op == "det" => Node::Det(
                xs.iter()
                    .map(|x| self.intern(x, axes))
                    .collect::<Result<_>>()?,
            ),
            _ => return Err(SYNTAX.into()),
        };
        Ok(self.nodes.insert_full(n).0)
    }

    fn expr(&mut self, s: &str, symbols: &model::Symbols) -> Result<Id> {
        let result = self.summand(s, symbols);
        // A long outer sum need not create a deeply nested syntax tree.
        // Each summand keeps the normal depth and atom limits.
        if result.as_ref().is_err_and(|e| e == LIMIT) && !s.contains(['{', '}']) {
            let parts = space::parts(s, '+')?;
            // Indexed aggregates enclose the sum as a whole. Splitting
            // the interior still checks that every term is balanced.
            let group = (parts.len() == 1)
                .then(|| s.trim().strip_prefix('('))
                .flatten();
            let square = group.and_then(|t| t.strip_suffix(")^2"));
            let parts = match square.or_else(|| group?.strip_suffix(')')) {
                Some(inner) => space::parts(inner, '+')?,
                None => parts,
            };
            if parts.len() > 1 {
                let mut sum = self.summand(parts[0], symbols)?;
                for term in &parts[1..] {
                    let x = self.summand(term, symbols)?;
                    sum = self.nodes.insert_full(Node::Binary('+', sum, x)).0;
                }
                if square.is_some() {
                    sum = self.nodes.insert_full(Node::Power(sum, 2)).0;
                }
                return Ok(sum);
            }
        }
        result
    }

    fn summand(&mut self, s: &str, symbols: &model::Symbols) -> Result<Id> {
        let e = self.read_expression(s, symbols)?;
        self.intern(&e, false)
    }

    fn read_expression(&self, s: &str, symbols: &model::Symbols) -> Result<Expr> {
        // Bound stack use independently of the size of the whole graph.
        if s.bytes().filter(|b| matches!(b, b'(' | b'{')).count() > 48 || self.nodes.len() > 65536 {
            return Err(LIMIT.into());
        }
        model::read_expr(s, symbols, &mut vec![], ReadMode::Shared)
    }

    fn comparisons(&mut self, row: &str, symbols: &model::Symbols) -> Result<()> {
        let mut atoms = vec![];
        let condition = space::Predicate::read(row, 0, &mut |a, b, op| {
            if self.rows.len() + atoms.len() >= 65536 {
                return Err(LIMIT.into());
            }
            let x = self.expr(a, symbols)?;
            let y = self.expr(b, symbols)?;
            atoms.push((x, y));
            Ok(space::Predicate::Atom(atoms.len() - 1, op))
        })?;
        self.conjunction(&condition, &atoms)
    }

    fn conjunction(&mut self, pred: &space::Predicate, atoms: &[(Id, Id)]) -> Result<()> {
        use space::Predicate::*;
        match pred {
            Atom(i, op) => self.rows.push((atoms[*i].0, op, atoms[*i].1)),
            All(children) => {
                for item in children {
                    self.conjunction(item, atoms)?;
                }
            }
            Any(children) => {
                // For integer expressions this is the exact indicator of
                // equality. A positive sum represents an inclusive union.
                let zero = self.nodes.insert_full(Node::Num(0)).0;
                let one = self.nodes.insert_full(Node::Num(1)).0;
                let mut sum = zero;
                for child in children {
                    let Atom(i, "=") = child else {
                        return Err(SYNTAX.into());
                    };
                    if self.nodes.len() + 5 > 65536 {
                        return Err(LIMIT.into());
                    }
                    let (a, b) = atoms[*i];
                    let delta = self.nodes.insert_full(Node::Binary('-', a, b)).0;
                    let square = self.nodes.insert_full(Node::Power(delta, 2)).0;
                    let test = self.nodes.insert_full(Node::Binary('-', one, square)).0;
                    let indicator = self.nodes.insert_full(Node::Binary('>', zero, test)).0;
                    sum = self.nodes.insert_full(Node::Binary('+', sum, indicator)).0;
                }
                self.rows.push((sum, ">", zero));
            }
        }
        Ok(())
    }

    // Reuse the validated expressions. No second grammar or conversion
    // through text is involved, and every comparison keeps its own sign.
    pub(super) fn from_axes(
        domains: &[&[i32]],
        tests: &[Expr],
        filters: &[space::Predicate],
        fold: &space::Fold,
        target: &Expr,
    ) -> Option<(Self, Goal)> {
        use space::Fold;
        let mut g = Self::default();
        for (i, xs) in domains.iter().enumerate() {
            g.nodes.insert(Node::Var(i));
            g.domains.push(Domain::Finite(xs.to_vec()));
        }
        let zero = g.nodes.insert_full(Node::Num(0)).0;
        let atoms = tests
            .iter()
            .map(|e| Some((g.intern(e, true).ok()?, zero)))
            .collect::<Option<Vec<_>>>()?;
        for pred in filters {
            g.conjunction(pred, &atoms).ok()?;
        }
        let goal = match fold {
            Fold::Find => return None,
            Fold::Count => {
                // Local constraints can close before the last axis even
                // on a small product. Prefer merging their prefixes when
                // they outnumber tests that require the complete tuple.
                let local = tests
                    .iter()
                    .filter(|e| (e.variables().count_ones() as usize) < domains.len())
                    .count();
                if local > tests.len() - local {
                    g.measure = Some(frontier::Measure::Count);
                }
                Goal::Count
            }
            Fold::Probability(event) => {
                g.measure = Some(frontier::Measure::Probability(g.rows.len()));
                g.conjunction(event, &atoms).ok()?;
                Goal::Measure
            }
            _ => {
                g.target = g.intern(target, true).ok()?;
                match fold {
                    Fold::Minimum => Goal::Minimum,
                    Fold::Maximum => Goal::Maximum,
                    Fold::Sum => {
                        g.measure = Some(frontier::Measure::Sum);
                        Goal::Measure
                    }
                    Fold::Expectation => {
                        g.measure = Some(frontier::Measure::Expectation);
                        Goal::Measure
                    }
                    _ => unreachable!(),
                }
            }
        };
        // Bound each intermediate, even in branches that pruning might
        // later skip. Wider calculations retain arbitrary precision.
        let mut bounds = Vec::<i128>::with_capacity(g.nodes.len());
        let mut natural = Vec::with_capacity(g.nodes.len());
        for node in &g.nodes {
            let bound = match *node {
                Node::Var(i) => domains[i].iter().map(|&v| i128::from(v).abs()).max()?,
                Node::Num(n) => n.checked_abs()?,
                Node::Binary('+' | '-', a, b) => bounds[a].checked_add(bounds[b])?,
                Node::Binary('*', a, b) => bounds[a].checked_mul(bounds[b])?,
                Node::Binary('>' | '<', a, b) => bounds[a].max(bounds[b]),
                Node::Binary('%', a, b) if natural[a] && matches!(g.nodes[b], Node::Num(1..)) => {
                    bounds[a].min(bounds[b] - 1)
                }
                Node::Power(a, k) => bounds[a].checked_pow(k)?,
                _ => return None,
            };
            natural.push(match *node {
                Node::Var(i) => domains[i].iter().all(|&x| x >= 0),
                Node::Num(v) => v >= 0,
                Node::Binary('-', _, _) => false,
                Node::Binary(_, a, b) => natural[a] && natural[b],
                Node::Power(a, k) => k % 2 == 0 || natural[a],
                Node::Det(_) => return None,
            });
            bounds.push(bound);
        }
        if matches!(fold, Fold::Sum | Fold::Expectation) {
            domains
                .iter()
                .try_fold(bounds[g.target], |v, xs| v.checked_mul(xs.len() as i128))?;
        }
        Some((g, goal))
    }

    // Only collapse a complete simple graph. Repeated or reversed edges
    // must never stand in for a missing comparison.
    fn compress(&mut self) {
        let mut edges = HashSet::new();
        let mut ids = IndexSet::new();
        for &(a, op, b) in &self.rows {
            if op != "!=" {
                continue;
            }
            if a == b {
                return;
            }
            edges.insert((a.min(b), a.max(b)));
            ids.extend([a, b]);
        }
        let n = ids.len();
        if n >= 3 && edges.len() == n * (n - 1) / 2 {
            self.distinct = ids.into_iter().collect();
            self.rows.retain(|&(_, op, _)| op != "!=");
        }
    }

    pub(in crate::goal) fn summary(&self) -> Factorization {
        Factorization {
            variables: self.domains.len(),
            nodes: self.nodes.len(),
            constraints: self.rows.len() + usize::from(!self.distinct.is_empty()),
            all_different: self.distinct.len(),
            additive_terms: self
                .search
                .as_ref()
                .map_or(0, |s| s.terms.len().saturating_sub(1)),
            shared_images: self.images.as_ref().map(|s| s.copies.len()),
            forced: self.search.as_ref().map_or(0, |s| s.rules.len()),
        }
    }

    pub(in crate::goal) fn solve(
        &self,
        p: &Problem,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let f = self.summary();
        trace.push(Trial {
            depth: 0,
            equations: f.constraints,
            coordinates: f.variables,
            parameters: None,
            index: None,
        });
        if let Some(search) = &self.search {
            let answer = search.solve(p, left, usage)?;
            self.check_example(p, &answer)?;
            return Ok(answer);
        }
        if let Some(images) = &self.images {
            let answer = images.solve(self, p, left, usage)?;
            self.check_example(p, &answer)?;
            return Ok(answer);
        }
        if matches!(self.domains[0], Domain::Finite(_)) {
            if self.witness {
                let answer = self.finite(p, left, usage)?;
                self.check_example(p, &answer)?;
                return Ok(answer);
            }
            if let Some(answer) = self.determinant_extremum(p, left, usage)? {
                return Ok(answer);
            }
            return self.finite(p, left, usage);
        }
        if let Some(a) = self.search_sharp(p, left)? {
            return Ok(a);
        }
        if let Some(a) = self.linear_answer(p, left, usage)? {
            return Ok(a);
        }
        if let Some(a) = self.projector(p.task, left)? {
            return Ok(a);
        }
        if let Some(a) = self.quadrature(p, left)? {
            return Ok(a);
        }
        if let Some(a) = self.rank_fit(p, left)? {
            return Ok(a);
        }
        if let Some(a) = self.cubic_support(p, left)? {
            return Ok(a);
        }
        if let Some(a) = self.centered_trace(p, left)? {
            return Ok(a);
        }
        if let Some(a) = self.coefficient_bound(p, left)? {
            return Ok(a);
        }
        Err(if self.domains.iter().all(|d| *d == Domain::Natural) {
            "no bounded integer factorization"
        } else {
            "no certified attainable bound"
        }
        .into())
    }
}

pub(in crate::goal) fn sublevel(s: &str) -> Result<Problem> {
    let p = read(s.trim())?;
    if matches!(&p.space,Some(space::Plan::Factored(g)) if g.search.is_some() || g.images.is_some())
    {
        Ok(p)
    } else {
        Err("no sublevel representation".into())
    }
}

pub(in crate::goal) fn read(s: &str) -> Result<Problem> {
    if s.len() > 2_097_152 || s.contains('@') || (s.contains('|') && !s.starts_with("Space ")) {
        return Err(LIMIT.into());
    }
    let (kind, body) = s.split_once(' ').ok_or(SYNTAX)?;
    let finite = match kind {
        "Model" => false,
        "Space" => true,
        _ => return Err(SYNTAX.into()),
    };
    let (facts, query) = body.rsplit_once(';').ok_or(SYNTAX)?;
    let mut names = vec![];
    let mut symbols = model::Symbols::new();
    let mut g = Graph::default();
    let register = |symbols: &mut model::Symbols, key: &str, id| -> Result<()> {
        if symbols.len() >= 4096
            || symbols
                .insert(
                    model::name(key)?.into(),
                    model::Object::Scalar(Expr::Variable(id)),
                )
                .is_some()
        {
            return Err(SYNTAX.into());
        }
        Ok(())
    };
    for part in facts.split(';').map(str::trim) {
        if let Some(def) = part.strip_prefix("let ") {
            let (key, rhs) = def.split_once('=').ok_or(SYNTAX)?;
            let id = g.expr(rhs, &symbols)?;
            register(&mut symbols, key, id)?;
            continue;
        }
        let declaration = if finite {
            if let Some((ids, range)) = part.split_once(" in ") {
                Some((
                    ids,
                    Domain::Finite(space::values_with_limit(range.trim(), 4096)?),
                ))
            } else {
                None
            }
        } else {
            part.split_once(' ').and_then(|(d, ids)| {
                Some((
                    ids,
                    match d {
                        "real" => Domain::Real,
                        "positive" => Domain::Positive,
                        "nonnegative" => Domain::Nonnegative,
                        "integer" => Domain::Integer,
                        "natural" => Domain::Natural,
                        _ => return None,
                    },
                ))
            })
        };
        if let Some((ids, domain)) = declaration {
            for id in ids.split(',') {
                if (!finite && names.len() >= crate::goal::MODEL_AXES)
                    || (finite
                        && names.len() >= 256
                        && !matches!(&domain,Domain::Finite(v) if matches!(v.as_slice(), [0,1]|[1,0])))
                {
                    return Err(LIMIT.into());
                }
                let var = g.nodes.insert_full(Node::Var(names.len())).0;
                register(&mut symbols, id, var)?;
                names.push(id.trim().to_owned());
                g.domains.push(domain.clone());
            }
            continue;
        }
        let row = if finite {
            part.strip_prefix("where ").ok_or(SYNTAX)?
        } else {
            part
        };
        g.comparisons(row, &symbols)?;
    }
    if names.is_empty() {
        return Err(SYNTAX.into());
    }
    let task = if finite && query.trim() == "count" {
        Goal::Count
    } else {
        let (op, target) = query.trim().split_once(' ').ok_or(SYNTAX)?;
        if finite && op == "probability" {
            g.measure = Some(frontier::Measure::Probability(g.rows.len()));
            g.comparisons(target, &symbols)?;
            Goal::Measure
        } else {
            // Keep a determinant scale on the root. Do not pull a
            // denominator out of a sum or permit integer division.
            g.target = if op == "maximum"
                && target.contains('/')
                && g.domains.iter().all(|d| *d == Domain::Real)
            {
                let Expr::Apply('/', a, b) = g.read_expression(target, &symbols)? else {
                    return Err(SYNTAX.into());
                };
                let (u, v) = (g.intern(&a, false)?, g.intern(&b, false)?);
                let det = match g.nodes[u] {
                    Node::Power(x, 2) => x,
                    _ => u,
                };
                if !matches!(g.nodes[det], Node::Det(_)) || !matches!(g.nodes[v], Node::Num(1..)) {
                    return Err(SYNTAX.into());
                }
                g.nodes.insert_full(Node::Binary('/', u, v)).0
            } else {
                g.expr(target, &symbols)?
            };
            match op {
                "minimizer" | "maximizer" if finite => {
                    g.witness = true;
                    if op == "minimizer" {
                        Goal::Minimum
                    } else {
                        Goal::Maximum
                    }
                }
                "minimum" => Goal::Minimum,
                "maximum" => Goal::Maximum,
                "find" if !finite && g.linear_candidate() => Goal::Determine,
                "sum" | "expectation" if finite => {
                    g.measure = Some(if op == "sum" {
                        frontier::Measure::Sum
                    } else {
                        frontier::Measure::Expectation
                    });
                    Goal::Measure
                }
                _ => return Err(SYNTAX.into()),
            }
        }
    };
    if task == Goal::Minimum && finite && !g.witness {
        g.cover = frontier::Board::compile(&g);
    }
    // Only the validated incidence problem can bypass the general
    // frontier's axis limit. All other wide spaces fail as before.
    if finite && names.len() > 256 && g.cover.is_none() {
        return Err(LIMIT.into());
    }
    if task == Goal::Count && finite {
        g.count = cube::Cycle::compile(&g)
            .map(Counting::Cycle)
            .or_else(|| rectangles::Rectangle::compile(&g).map(Counting::Rectangle))
            .or_else(|| posets::Relations::compile(&g).map(Counting::Relations));
    }
    if s.len() > 16384 || g.rows.len() > 512 {
        match task {
            Goal::Measure => return Err(LIMIT.into()),
            Goal::Count if g.count.is_none() => {
                g.count = Some(Counting::Choices(
                    implications::Choices::compile(&g).ok_or(LIMIT)?,
                ))
            }
            _ => {}
        }
    }
    if g.measure.is_none() {
        g.compress();
    }
    // A count needs no arithmetic objective. Plain comparisons alone can
    // form a frontier, even when the small finite reader ran out of axes.
    if finite
        && !g.witness
        && (task != Goal::Count || g.rows.is_empty())
        && g.count.is_none()
        && g.measure.is_none()
        && g.distinct.is_empty()
        && !g
            .rows
            .iter()
            .flat_map(|&(a, _, b)| [a, b])
            .chain((task != Goal::Count).then_some(g.target))
            .any(|id| !matches!(g.nodes[id], Node::Var(_) | Node::Num(_)))
    {
        return Err(LIMIT.into());
    }
    if task == Goal::Minimum && g.domains.iter().all(|d| *d == Domain::Natural) {
        g.search = sublevel::Search::compile(&g);
        if g.search.is_none() {
            g.images = images::Images::compile(&g);
        }
    }
    let mut p = Problem::observation(task, names);
    p.space = Some(space::Plan::Factored(Box::new(g)));
    Ok(p)
}

const OVERFLOW: &str = "integer evaluation limit";
const EXHAUSTED: &str = "budget exhausted";

// A topological program. All intermediates are exact or the whole trial
// abstains, including when overflow occurs on an otherwise discarded row.
fn evaluate<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    x: &[i128],
    out: &mut [i128],
) -> Result<()> {
    for (i, node) in nodes.into_iter().enumerate() {
        out[i] = node.value(x, out)?;
    }
    Ok(())
}

impl Node {
    fn value(&self, x: &[i128], out: &[i128]) -> Result<i128> {
        Ok(match *self {
            Node::Var(j) => x[j],
            Node::Num(n) => n,
            Node::Power(a, k) => out[a].checked_pow(k).ok_or(OVERFLOW)?,
            Node::Binary(op, a, b) => match op {
                '+' => out[a].checked_add(out[b]),
                '-' => out[a].checked_sub(out[b]),
                '*' => out[a].checked_mul(out[b]),
                '>' => Some(out[a].max(out[b])),
                '<' => Some(out[a].min(out[b])),
                '%' => out[a].checked_rem(out[b]),
                _ => return Err(OVERFLOW.into()),
            }
            .ok_or(OVERFLOW)?,
            Node::Det(ref ids) => determinant(ids, out)?,
        })
    }
}

fn determinant(ids: &[Id], values: &[i128]) -> Result<i128> {
    minors(ids, 1i128, |value, id, minor, positive| {
        let term = values[id].checked_mul(*minor)?;
        *value = if positive {
            value.checked_add(term)?
        } else {
            value.checked_sub(term)?
        };
        Some(())
    })
    .ok_or_else(|| OVERFLOW.into())
}

// The same signed cofactor recurrence applies to scalars and polynomials.
fn minors<T: Default>(
    ids: &[Id],
    one: T,
    mut accumulate: impl FnMut(&mut T, Id, &T, bool) -> Option<()>,
) -> Option<T> {
    let n = ids.len().isqrt();
    let mut minors = Vec::with_capacity(1 << n);
    minors.push(one);
    for mask in 1usize..1 << n {
        let row = n - mask.count_ones() as usize;
        let mut cols = mask;
        let mut positive = true;
        let mut value = T::default();
        while cols != 0 {
            let j = cols.trailing_zeros() as usize;
            accumulate(
                &mut value,
                ids[row * n + j],
                &minors[mask ^ (1 << j)],
                positive,
            )?;
            cols &= cols - 1;
            positive = !positive;
        }
        minors.push(value);
    }
    minors.pop()
}

fn extremum(p: &Problem, value: i128, x: &[i128]) -> Answer {
    assignment(p, value, x, Some(crate::goal::BoundIdentity::Sublevel))
}

fn assignment(
    p: &Problem,
    value: i128,
    x: &[i128],
    identity: Option<crate::goal::BoundIdentity>,
) -> Answer {
    Answer::Extremum {
        value: value.to_string(),
        example: p
            .vars
            .iter()
            .cloned()
            .zip(x.iter().map(i128::to_string))
            .collect(),
        weights: vec![],
        identity,
    }
}

impl Graph {
    // Re-evaluate the original DAG independently of the projected tables.
    // Reject malformed or infeasible witnesses before expensive replay.
    pub(in crate::goal) fn check_example(&self, p: &Problem, a: &Answer) -> Result<()> {
        // An empty optimizer set has no point to check. Replay still
        // recomputes the complete finite result against the declaration.
        if self.witness && matches!(a, Answer::Empty) {
            return Ok(());
        }
        if !self.witness && self.search.is_none() && self.images.is_none() {
            return Ok(());
        }
        let bad = if self.witness {
            "invalid finite witness"
        } else {
            "invalid sublevel witness"
        };
        let Answer::Extremum {
            value,
            example,
            weights,
            identity,
        } = a
        else {
            return Err(bad.into());
        };
        let expected = (!self.witness).then_some(crate::goal::BoundIdentity::Sublevel);
        if *identity != expected || !weights.is_empty() || example.len() != p.vars.len() {
            return Err(bad.into());
        }
        let x = p
            .vars
            .iter()
            .zip(&self.domains)
            .map(|(name, domain)| {
                let v = example.get(name)?.parse::<i128>().ok()?;
                match domain {
                    Domain::Finite(values) => values.contains(&i32::try_from(v).ok()?).then_some(v),
                    _ => (v >= 0).then_some(v),
                }
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(bad)?;
        let mut out = vec![0; self.nodes.len()];
        evaluate(&self.nodes, &x, &mut out)?;
        if out[self.target].to_string() != *value || !self.holds(&out) {
            return Err(bad.into());
        }
        Ok(())
    }

    fn holds(&self, out: &[i128]) -> bool {
        self.holds_using(out, &mut HashSet::new())
    }

    fn holds_using(&self, out: &[i128], seen: &mut HashSet<i128>) -> bool {
        seen.clear();
        self.rows.iter().all(|&(i, op, j)| {
            let (a, b) = (out[i], out[j]);
            match op {
                "=" => a == b,
                "!=" => a != b,
                ">" => a > b,
                "<" => a < b,
                ">=" => a >= b,
                "<=" => a <= b,
                _ => unreachable!(),
            }
        }) && self.distinct.iter().all(|&i| seen.insert(out[i]))
    }

    fn finite(&self, p: &Problem, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        if let Some(board) = &self.cover {
            return board.minimum(self, left, usage);
        }
        if p.task == Goal::Count {
            match &self.count {
                Some(Counting::Choices(plan)) => return plan.count(left, usage),
                Some(Counting::Cycle(plan)) => return plan.count(left, usage),
                Some(Counting::Rectangle(plan)) => return plan.count(left, usage),
                Some(Counting::Relations(plan)) => return plan.count(left, usage),
                None => {}
            }
            if let Some(plan) = intervals::Plan::discover(self, *left) {
                return plan.count(left, usage);
            }
        }
        if let Some(order) = orders::Order::discover(self, p.task, left, usage)? {
            return order.optimize(p, left, usage);
        }
        if let Some(result) = frontier::solve(self, p, left, usage) {
            // Small frontiers can be far cheaper than enumerating
            // choices. Reuse the remaining work only when the table
            // did not fit. Its storage is already released.
            if p.task == Goal::Count
                && self.distinct.is_empty()
                && result
                    .as_ref()
                    .is_err_and(|e| e == "table budget exhausted")
            {
                if let Some(plan) = implications::Choices::compile(self) {
                    usage.required_table_bytes = None;
                    return plan.count(left, usage);
                }
            }
            return result;
        }
        if self.measure.is_some() {
            return Err(LIMIT.into());
        }
        self.enumerate(p, left, usage)
    }

    fn enumerate(
        &self,
        p: &Problem,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let mut size = 1usize;
        for d in &self.domains {
            let Domain::Finite(values) = d else {
                return Err(SYNTAX.into());
            };
            size = size
                .checked_mul(values.len())
                .filter(|&n| n <= *left)
                .ok_or_else(|| {
                    // Compute the exact admission cost only on rejection.
                    let mut product = crate::Nat::from(1u8);
                    for domain in &self.domains {
                        if let Domain::Finite(values) = domain {
                            product *= values.len();
                        }
                    }
                    usage.required_work = Some(product.to_string());
                    "finite product exceeds budget"
                })?;
        }
        let mut out = vec![0; self.nodes.len()];
        let mut x = vec![0; p.vars.len()];
        let mut count = 0usize;
        let mut best = None;
        let mut point = vec![];
        let mut seen = HashSet::new();
        for mut k in 0..size {
            *left -= 1;
            for (j, d) in self.domains.iter().enumerate() {
                let Domain::Finite(values) = d else {
                    unreachable!()
                };
                x[j] = values[k % values.len()].into();
                k /= values.len();
            }
            evaluate(&self.nodes, &x, &mut out)?;
            if self.holds_using(&out, &mut seen) {
                count += 1;
                let v = out[self.target];
                if p.task != Goal::Count
                    && best.as_ref().is_none_or(|b| {
                        if p.task == Goal::Minimum {
                            v < *b
                        } else {
                            v > *b
                        }
                    })
                {
                    best = Some(v);
                    if self.witness {
                        point.clone_from(&x);
                    }
                }
            }
        }
        if p.task == Goal::Count {
            return Ok(Answer::Count {
                count: count.to_string(),
            });
        }
        if self.witness && count == 0 {
            return Ok(Answer::Empty);
        }
        let value = best.ok_or("empty conditioning space")?;
        if self.witness {
            return Ok(assignment(p, value, &point, None));
        }
        Ok(Answer::Value {
            value: value.to_string(),
        })
    }
}
