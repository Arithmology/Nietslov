//! Project the admissible region onto the requested observation. A lifted
//! point need not be a point of the original model. Use it for bounds only
//! until an actual assignment attains the endpoint.
use super::{
    feasible::{charge, extend, Constraint},
    Answer, Goal, Int, Problem, Terms, Test, Q,
};
use crate::{
    goal::{coordinate, projection, BoundIdentity, Trial},
    linear, Result,
};
use indexmap::IndexSet;
use num_traits::{One, Signed, Zero};

#[path = "goal_balance.rs"]
mod balance;
#[path = "goal_cardinality.rs"]
mod cardinality;
#[path = "goal_contacts.rs"]
mod contacts;
#[path = "goal_curved.rs"]
pub(in crate::goal::input) mod curved;
#[path = "goal_fibre.rs"]
mod fibre;
#[path = "goal_ordered.rs"]
mod ordered;
#[path = "goal_sections.rs"]
mod sections;
#[path = "goal_separation.rs"]
mod separation;
#[path = "goal_simplex.rs"]
mod simplex;
#[path = "goal_sos.rs"]
mod sos;
#[path = "goal_support.rs"]
mod support;
#[path = "goal_symmetric.rs"]
mod symmetric;

const LIMIT: &str = "bound projection limit";
const INVALID: &str = "invalid observation bound";
const MISSING: &str = "no certified attainable bound";

// Visit each subset as soon as its last row arrives.
fn next_subset(ids: &mut [usize], end: usize) -> bool {
    let Some(j) = (0..ids.len()).find(|&j| ids[j] + 1 < ids.get(j + 1).copied().unwrap_or(end))
    else {
        return false;
    };
    ids[j] += 1;
    for (k, i) in ids[..j].iter_mut().enumerate() {
        *i = k;
    }
    true
}

enum Origin {
    Equation(usize, Option<usize>),
    Guard(usize),
}

struct Source {
    origin: Origin,
    coefficients: Vec<(usize, Q)>,
}

impl Source {
    fn add(&self, row: &mut [Q], scale: &Q) {
        for (i, c) in &self.coefficients {
            row[*i] += scale * c;
        }
    }
}

// Columns 0 and 1 are 1 and t. Other columns are shared monomials.
// For extrema only, carry the combination of premises alongside each row.
struct Frame<'a> {
    p: &'a Problem,
    sources: Vec<Source>,
    query: Vec<Q>,
}

pub(super) fn affine(ts: &Terms) -> bool {
    ts.iter().all(|(m, _)| m.iter().sum::<usize>() <= 1)
}

impl<'a> Frame<'a> {
    fn new(p: &'a Problem, left: &mut usize) -> Result<Self> {
        let (_, target, den) = p.target.as_ref().ok_or(INVALID)?;
        let n = p.vars.len();
        let lift = matches!(p.task, Goal::Minimum | Goal::Maximum);
        let mut columns: IndexSet<_> = (0..n).map(|i| coordinate(n, i)).collect();
        let mut compile =
            |terms: &Terms, den: &Int, shift: Option<usize>| -> Result<Vec<(usize, Q)>> {
                charge(left, terms.len() + 1)?;
                let mut row = Vec::with_capacity(terms.len());
                for (m, c) in terms {
                    let mut m = m.clone();
                    if let Some(j) = shift {
                        m[j] += 1;
                    }
                    let i = if m.iter().any(|d| *d != 0) {
                        columns.insert_full(m).0 + 2
                    } else {
                        0
                    };
                    if columns.len() > 128 {
                        return Err(LIMIT.into());
                    }
                    row.push((i, Q::new(c.clone(), den.clone())));
                }
                Ok(row)
            };
        let mut sources = vec![];
        let mut products = !affine(target);
        for (i, (ts, d)) in p.rows.iter().enumerate() {
            if !ts.is_empty() && (lift || affine(ts)) {
                products |= !affine(ts);
                sources.push(Source {
                    origin: Origin::Equation(i, None),
                    coefficients: compile(ts, d, None)?,
                });
            }
        }
        for (i, g) in p.guards.iter().enumerate() {
            if matches!(g.test, Test::Positive | Test::Nonnegative) && (lift || affine(&g.terms)) {
                products |= !affine(&g.terms);
                sources.push(Source {
                    origin: Origin::Guard(i),
                    coefficients: compile(&g.terms, &g.den, None)?,
                });
            }
        }
        // Lift each affine equality by one degree if products occur.
        if lift && products {
            for (i, (ts, d)) in p.rows.iter().enumerate() {
                if !ts.is_empty() && affine(ts) {
                    for j in 0..n {
                        sources.push(Source {
                            origin: Origin::Equation(i, Some(j)),
                            coefficients: compile(ts, d, Some(j))?,
                        });
                    }
                }
            }
        }
        let target = compile(target, den, None)?;
        let mut query = vec![Q::zero(); columns.len() + 2];
        for (i, c) in target {
            query[i] = c;
        }
        Ok(Self { p, sources, query })
    }

    fn constraints(&self, left: &mut usize) -> Result<Vec<Constraint>> {
        let proof = matches!(self.p.task, Goal::Minimum | Goal::Maximum);
        let width = self.query.len();
        let size = width + if proof { self.sources.len() } else { 0 };
        charge(
            left,
            size * (2
                + self.sources.len()
                + self
                    .sources
                    .iter()
                    .filter(|s| matches!(s.origin, Origin::Equation(..)))
                    .count()),
        )?;
        let mut rows = vec![];
        for (i, s) in self.sources.iter().enumerate() {
            let mut row = vec![Q::zero(); size];
            s.add(&mut row, &Q::one());
            if proof {
                row[width + i] = Q::one()
            }
            let strict = match s.origin {
                Origin::Equation(..) => {
                    rows.push(Constraint {
                        row: row.iter().map(|x| -x).collect(),
                        strict: false,
                    });
                    false
                }
                Origin::Guard(j) => matches!(self.p.guards[j].test, Test::Positive),
            };
            rows.push(Constraint { row, strict });
        }
        let mut row = self.query.clone();
        row[1] = -Q::one();
        row.resize(size, Q::zero());
        rows.push(Constraint {
            row: row.iter().map(|x| -x).collect(),
            strict: false,
        });
        rows.push(Constraint { row, strict: false });
        Ok(rows)
    }

    // When elimination would generate too many pairs, use a small active
    // basis. Factor its normals once for both the primal and dual problems.
    fn vertex(&self, left: &mut usize) -> Result<Option<Answer>> {
        let n = self.p.vars.len();
        if n == 0 || self.query.len() != n + 2 || self.sources.len() < n {
            return Ok(None);
        }
        let mut normals = vec![];
        let mut rhs = vec![];
        for source in &self.sources {
            let mut row = vec![Q::zero(); n + 2];
            source.add(&mut row, &Q::one());
            rhs.push(-&row[0]);
            normals.push(row.split_off(2));
        }
        let mut queries = vec![self.query[2..].to_vec()];
        if self.p.task == Goal::Maximum {
            for c in &mut queries[0] {
                *c = -&*c;
            }
        }
        for j in 0..n {
            let mut unit = vec![Q::zero(); n];
            unit[j] = Q::one();
            queries.push(unit);
        }
        let mut ids: Vec<_> = (0..n).collect();
        loop {
            charge(left, n * n)?;
            let rows: Vec<_> = ids.iter().map(|&j| normals[j].clone()).collect();
            let basis = linear::factor(&rows, &queries)?;
            if basis.ports.len() == n {
                let mut inverse = basis.queries.into_iter().flatten();
                let dual = inverse.next().ok_or(INVALID)?;
                if ids.iter().zip(&dual).all(|(&j, x)| {
                    !x.is_negative() || matches!(self.sources[j].origin, Origin::Equation(..))
                }) {
                    let b: Vec<_> = ids.iter().map(|&j| rhs[j].clone()).collect();
                    let point: Vec<_> = inverse.map(|row| linear::project(&row, &b)).collect();
                    if normals
                        .iter()
                        .zip(&rhs)
                        .all(|(a, b)| linear::project(a, &point) >= *b)
                        && self.p.satisfies(&point)
                        && self.p.admissible(&point, left)?
                    {
                        let weights: Vec<_> = ids
                            .into_iter()
                            .zip(dual)
                            .filter(|(_, w)| !w.is_zero())
                            .map(|(i, w)| (i, w.to_string()))
                            .collect();
                        let answer = Answer::Extremum {
                            value: self.at(&point).to_string(),
                            example: self
                                .p
                                .vars
                                .iter()
                                .cloned()
                                .zip(point.iter().map(ToString::to_string))
                                .collect(),
                            weights,
                            identity: None,
                        };
                        self.check(&answer, left)?;
                        return Ok(Some(answer));
                    }
                }
            }
            if !next_subset(&mut ids, normals.len()) {
                return Ok(None);
            }
        }
    }

    fn at(&self, point: &[Q]) -> Q {
        let (_, target, den) = self.p.target.as_ref().unwrap();
        Problem::evaluate_terms(target, point) / den
    }

    // Replay a weighted identity, never the elimination that found it.
    fn check(&self, a: &Answer, left: &mut usize) -> Result<()> {
        let Answer::Extremum {
            value,
            example,
            weights,
            identity: None,
        } = a
        else {
            return Err(INVALID.into());
        };
        let p = self.p;
        if example.len() != p.vars.len()
            || weights.len() > self.sources.len()
            || weights.windows(2).any(|w| w[0].0 >= w[1].0)
        {
            return Err(INVALID.into());
        }
        let value = projection::number(value)?;
        let point = p
            .vars
            .iter()
            .map(|v| {
                let x = projection::number(example.get(v).ok_or(INVALID)?)?;
                if x.numer().bits() > 128 || x.denom().bits() > 128 {
                    return Err(LIMIT.into());
                }
                Ok(x)
            })
            .collect::<Result<Vec<_>>>()?;
        if !p.satisfies(&point) || !p.admissible(&point, left)? || self.at(&point) != value {
            return Err(INVALID.into());
        }
        let mut identity = vec![Q::zero(); self.query.len()];
        for (i, w) in weights {
            let s = self.sources.get(*i).ok_or(INVALID)?;
            charge(left, s.coefficients.len() + 1)?;
            let w = projection::number(w)?;
            if w.is_zero() || matches!(s.origin, Origin::Guard(_)) && w.is_negative() {
                return Err(INVALID.into());
            }
            s.add(&mut identity, &w);
        }
        if p.task == Goal::Maximum {
            for c in &mut identity {
                *c = -&*c;
            }
        }
        identity[0] += value;
        if identity != self.query {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

impl Problem {
    // Only the terminal projected rows can refute a root. Hitting a cap
    // or failing to construct a point supplies no evidence of exclusion.
    pub(in crate::goal) fn range_filter(&self, left: &mut usize) -> Result<impl Fn(&Q) -> bool> {
        let mut limits = vec![];
        if !self.guards.is_empty() && self.target.as_ref().is_some_and(|(_, ts, _)| affine(ts)) {
            let frame = Frame::new(self, left)?;
            let rows = frame.constraints(left)?;
            let mut point = vec![Q::zero(); frame.query.len()];
            extend(rows, &mut point, left, 2, &mut |rows, _| {
                limits.extend(
                    rows.iter()
                        .map(|r| (r.row[0].clone(), r.row[1].clone(), r.strict)),
                );
                false
            })?;
        }
        Ok(move |x: &Q| {
            limits.iter().any(|(b, m, strict)| {
                let v = b + m * x;
                v.is_negative() || (*strict && v.is_zero())
            })
        })
    }

    pub(in crate::goal) fn order_claim(&self) -> String {
        let mut guards = self
            .guards
            .iter()
            .filter(|g| !matches!(g.test, Test::Integer))
            .map(|g| g.claim().replace("Rat", "K"))
            .collect::<Vec<_>>();
        if guards.is_empty() {
            guards.push("True".into())
        }
        guards.join(" ∧ ")
    }

    /// The exact extremum if the equations leave one coordinate free. An
    /// error says why no value is attained.
    pub(in crate::goal) fn turning_point(&self, left: &mut usize) -> Result<Option<Answer>> {
        let parameter = self.parameter(left)?;
        parameter.map(|p| p.answer(self, left)).transpose()
    }

    pub(in crate::goal) fn extremum(
        &self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
    ) -> Result<Answer> {
        if self.objective.is_some() {
            let answer = self.turning_point(left)?;
            return answer.ok_or_else(|| "a quotient needs a single free coordinate".into());
        }
        if let Some(bound) = simplex::derive(self, left)? {
            return Ok(bound.answer(self));
        }
        if let Some(a) = contacts::derive(self, left)? {
            return Ok(a);
        }
        // Avoid lifting every product into the linear relaxation when
        // the equations are already affine and a tangent proves the bound.
        if self.real_coordinates
            && self.affine()
            && self.target.as_ref().is_some_and(|(_, terms, _)| {
                terms
                    .iter()
                    .filter(|(m, c)| {
                        m.contains(&2) && c.is_positive() == (self.task == Goal::Minimum)
                    })
                    .count()
                    == self.vars.len()
                    && terms.iter().all(|(m, _)| m.iter().sum::<usize>() <= 2)
            })
        {
            let bound = if self.guards.is_empty() {
                curved::derive(self, left)
            } else {
                curved::faces(self, left, None)
            };
            match bound.and_then(|b| b.answer(self, left)) {
                Ok(a) => return Ok(a),
                Err(e) if e == "budget exhausted" => return Err(e),
                _ => (),
            }
        }
        // Preserve existing proofs for quartics, including Lean square
        // identities. For quadratic forms project before lifting products.
        let quadratic = self
            .target
            .as_ref()
            .is_some_and(|(_, t, _)| t.iter().all(|(m, _)| m.iter().sum::<usize>() == 2));
        if quadratic {
            if let Some(a) = sections::derive(self, left)? {
                return Ok(a);
            }
        }
        match self.endpoint(left, trace, None) {
            Err(e) if e != "budget exhausted" => {
                if let Some(answer) = ordered::derive(self, left, None)? {
                    return Ok(answer);
                }
                if !quadratic {
                    if let Some(a) = sections::derive(self, left)? {
                        return Ok(a);
                    }
                }
                if let Some(answer) = cardinality::mediants(self, left)? {
                    return Ok(answer);
                }
                if let Some(a) = cardinality::derive(self, left, None)? {
                    return Ok(a);
                }
                support::derive(self, left)?.ok_or(e)
            }
            result => result,
        }
    }

    // A projected interval can give both identities in one elimination.
    // Keep an opposite tight row only when establishing constancy.
    fn endpoint(
        &self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        opposite: Option<&mut Vec<(usize, String)>>,
    ) -> Result<Answer> {
        if let Some(v) = separation::derive(self, left)? {
            return Ok(v.answer(self));
        }
        let f = Frame::new(self, left)?;
        let rows = f.constraints(left)?;
        let n = f.query.len();
        trace.push(Trial {
            depth: 0,
            equations: rows.len(),
            coordinates: n,
            parameters: None,
            index: None,
        });
        let mut point = vec![Q::zero(); n];
        point[0] = Q::one();
        let minimum = self.task == Goal::Minimum;
        let mut weights = vec![];
        let mut tight = None;
        let found = extend(rows, &mut point, left, 2, &mut |rows, t| {
            let Some((x, row)) = rows
                .iter()
                .filter(|r| !r.row[1].is_zero() && r.row[1].is_positive() == minimum)
                .map(|r| (-&r.row[0] / &r.row[1], r))
                .max_by(|a, b| {
                    if minimum {
                        a.0.cmp(&b.0)
                    } else {
                        b.0.cmp(&a.0)
                    }
                })
            else {
                return false;
            };
            t[1] = x;
            let weights_of = |r: &Constraint| {
                let scale = r.row[1].abs();
                r.row[n..]
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| !w.is_zero())
                    .map(|(i, w)| (i, (w / &scale).to_string()))
                    .collect()
            };
            for r in rows {
                let v = linear::project(&r.row, &t[..2]);
                if v.is_negative() || r.strict && v.is_zero() {
                    return false;
                }
                if opposite.is_some() && tight.is_none() && v.is_zero() && r.row[1].is_negative() {
                    tight = Some(weights_of(r));
                }
            }
            weights = weights_of(row);
            true
        })?;
        if !found {
            if let Some(answer) = f.vertex(left)? {
                return Ok(answer);
            }
            if let Some(v) = fibre::derive(self, left)? {
                return Ok(v.answer(self));
            }
            if let Some(v) = balance::derive(self, left)? {
                return Ok(v.answer(self));
            }
            if let Some(v) = symmetric::vertex(self, left)? {
                return Ok(v.answer(self));
            }
            if let Some(v) = sos::derive(self, left)? {
                return Ok(v.answer(self));
            }
            return curved::derive(self, left)?.answer(self, left);
        }
        let value = &point[1];
        let xs = &point[2..2 + self.vars.len()];
        let example = if self.satisfies(xs) && self.admissible(xs, left)? && f.at(xs) == *value {
            self.vars
                .iter()
                .cloned()
                .zip(xs.iter().map(ToString::to_string))
                .collect()
        } else {
            match projection::attain(self, value, left) {
                Ok(point) => point,
                // A loose relaxation can hide a genuine stationary point.
                Err(e)
                    if e != "budget exhausted"
                        && self.affine()
                        && !affine(&self.target.as_ref().ok_or(INVALID)?.1) =>
                {
                    return curved::derive(self, left)?.answer(self, left);
                }
                Err(e) => return Err(e),
            }
        };
        let a = Answer::Extremum {
            value: value.to_string(),
            example,
            weights,
            identity: None,
        };
        f.check(&a, left)?;
        // A later row, back substitution or the original domain can reject
        // this endpoint. Only its checked proof can supply the other bound.
        if let (Some(out), Some(weights)) = (opposite, tight) {
            *out = weights;
        }
        Ok(a)
    }

    pub(in crate::goal) fn check_bound(&self, a: &Answer, left: &mut usize) -> Result<()> {
        if let Answer::AlgebraicExtremum { .. }
        | Answer::Extremum {
            identity: Some(BoundIdentity::Critical),
            ..
        } = a
        {
            return self.parameter(left)?.ok_or(INVALID)?.check(self, a, left);
        }
        // A quotient has no other proof.
        if self.objective.is_some() {
            return Err(INVALID.into());
        }
        if matches!(a, Answer::NormalizedExtremum { .. }) {
            return sections::check(self, a, left);
        }
        let Answer::Extremum {
            identity: Some(id),
            weights,
            ..
        } = a
        else {
            return Frame::new(self, left)?.check(a, left);
        };
        let expected = match id {
            BoundIdentity::Contacts => return contacts::check(self, a, left).map(drop),
            BoundIdentity::Constant
            | BoundIdentity::Critical
            | BoundIdentity::Hankel
            | BoundIdentity::RankFit { .. }
            | BoundIdentity::CenteredTrace
            | BoundIdentity::SphericalSelection
            | BoundIdentity::KissingBound { .. }
            | BoundIdentity::CubicSupport
            | BoundIdentity::Linear
            | BoundIdentity::Determinant
            | BoundIdentity::Sublevel
            | BoundIdentity::RatioSum { .. }
            | BoundIdentity::Capacity { .. }
            | BoundIdentity::Spectral { .. } => return Err(INVALID.into()),
            BoundIdentity::OrderedGaps | BoundIdentity::PrincipalMinors => {
                ordered::derive(self, left, Some(a))?.ok_or(INVALID)?
            }
            BoundIdentity::Separation => {
                separation::derive(self, left)?.ok_or(INVALID)?.answer(self)
            }
            BoundIdentity::SimplexSquares => {
                simplex::derive(self, left)?.ok_or(INVALID)?.answer(self)
            }
            BoundIdentity::SumOfSquares => sos::derive(self, left)?.ok_or(INVALID)?.answer(self),
            BoundIdentity::Support { .. } => support::derive(self, left)?.ok_or(INVALID)?,
            BoundIdentity::Mediants => cardinality::mediants(self, left)?.ok_or(INVALID)?,
            BoundIdentity::CompleteProjection { .. } => {
                cardinality::derive(self, left, Some(*id))?.ok_or(INVALID)?
            }
            BoundIdentity::FiniteImage => fibre::derive(self, left)?.ok_or(INVALID)?.answer(self),
            BoundIdentity::BalancedProduct => {
                balance::derive(self, left)?.ok_or(INVALID)?.answer(self)
            }
            BoundIdentity::SymmetricVertex => {
                symmetric::vertex(self, left)?.ok_or(INVALID)?.answer(self)
            }
            BoundIdentity::Tangent if !weights.is_empty() => {
                curved::faces(self, left, Some(weights))?.answer(self, left)?
            }
            BoundIdentity::Tangent | BoundIdentity::Discriminant => {
                curved::derive(self, left)?.answer(self, left)?
            }
        };
        if &expected != a {
            return Err(INVALID.into());
        }
        Ok(())
    }

    pub(in crate::goal) fn determine_by_bounds(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        emit: bool,
    ) -> Result<(Answer, String)> {
        let (answer, steps) = self.bound_equality(left, trace, emit)?;
        if !emit {
            return Ok((answer, steps));
        }
        let Answer::Determined { value, .. } = &answer else {
            return Err(INVALID.into());
        };
        let (params, claim, intro) = self.bound_context();
        let target = self.target.as_ref().ok_or(INVALID)?.0.lean();
        let claim = format!("{claim} → {target} = ({value} : K)");
        let proof = format!("by\n  intro guard{intro}\n{steps}");
        let theorem = self.guarded_theorem(&answer, &params, &claim, &proof)?;
        Ok((
            answer,
            format!("{}{theorem}\n#print axioms certified\n", projection::HEADER),
        ))
    }

    pub(super) fn bound_equality(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        emit: bool,
    ) -> Result<(Answer, String)> {
        if self.task != Goal::Determine
            || self.target.is_none()
            || self.finite.is_some()
            || self.quotient.is_some()
            || !self
                .guards
                .iter()
                .any(|g| matches!(g.test, Test::Nonnegative))
        {
            return Err(MISSING.into());
        }
        let result = self.match_bounds(left, trace, emit);
        self.task = Goal::Determine;
        result
    }

    fn match_bounds(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        emit: bool,
    ) -> Result<(Answer, String)> {
        self.task = Goal::Minimum;
        let mut opposite = vec![];
        let lower = self.endpoint(left, trace, Some(&mut opposite))?;
        let Answer::Extremum {
            value,
            example,
            identity,
            ..
        } = &lower
        else {
            return Err(INVALID.into());
        };
        self.task = Goal::Maximum;
        let upper = if identity.is_none() && !opposite.is_empty() {
            let bound = Answer::Extremum {
                value: value.clone(),
                example: example.clone(),
                weights: opposite,
                identity: None,
            };
            self.check_bound(&bound, left)?;
            bound
        } else {
            self.extremum(left, trace)?
        };
        // Only identities with a proof over the same ordered field and a
        // rational witness can share one implication and existence check.
        let compatible = |bound: &Answer| match bound {
            Answer::Extremum {
                value: v, identity, ..
            } => {
                v == value
                    && matches!(
                        identity,
                        None | Some(
                            BoundIdentity::Tangent
                                | BoundIdentity::Discriminant
                                | BoundIdentity::SumOfSquares
                        )
                    )
            }
            _ => false,
        };
        if !compatible(&lower) || !compatible(&upper) {
            return Err(MISSING.into());
        }
        let answer = Answer::Determined {
            value: value.clone(),
            example: example.clone(),
        };
        if !emit {
            return Ok((answer, String::new()));
        }
        let (hi, upper_steps) = self.bound_steps(&upper, *left)?;
        self.task = Goal::Minimum;
        let (lo, lower_steps) = self.bound_steps(&lower, *left)?;
        self.task = Goal::Determine;
        let indent = |s: String| s.replace('\n', "\n  ");
        let steps = format!(
            "  have lo : 0 ≤ {lo} := by\n  {}\n  have hi : 0 ≤ {hi} := by\n  {}\n  grind",
            indent(lower_steps),
            indent(upper_steps)
        );
        Ok((answer, steps))
    }

    pub(in crate::goal) fn bound_lean(&self, a: &Answer, mut left: usize) -> Result<String> {
        if matches!(a, Answer::NormalizedExtremum { .. }) {
            return Err("normalized extremum has no Lean export".into());
        }
        if let Answer::AlgebraicExtremum { .. } = a {
            return Err("turning point has no Lean export".into());
        }
        if let Answer::Extremum {
            identity: Some(BoundIdentity::Critical),
            ..
        } = a
        {
            let parameter = self.parameter(&mut left)?.ok_or(INVALID)?;
            return parameter.lean(self, a, &mut left);
        }
        let Answer::Extremum { identity, .. } = a else {
            return Err(INVALID.into());
        };
        if self.objective.is_some() {
            return Err(INVALID.into());
        }
        if matches!(
            identity,
            Some(BoundIdentity::OrderedGaps | BoundIdentity::PrincipalMinors)
        ) {
            return Err("ordered polynomial bound has no Lean export".into());
        }
        if matches!(identity, Some(BoundIdentity::Separation)) {
            return Ok(separation::derive(self, &mut left)?
                .ok_or(INVALID)?
                .proof(self));
        }
        if matches!(
            identity,
            Some(
                BoundIdentity::CompleteProjection { .. }
                    | BoundIdentity::Mediants
                    | BoundIdentity::Support { .. }
            )
        ) {
            return Err("integer projection has no Lean export".into());
        }
        if matches!(identity, Some(BoundIdentity::FiniteImage)) {
            return Ok(fibre::derive(self, &mut left)?.ok_or(INVALID)?.proof(self));
        }
        if matches!(identity, Some(BoundIdentity::BalancedProduct)) {
            return Ok(balance::derive(self, &mut left)?
                .ok_or(INVALID)?
                .proof(self));
        }
        if matches!(identity, Some(BoundIdentity::SymmetricVertex)) {
            return Ok(symmetric::vertex(self, &mut left)?
                .ok_or(INVALID)?
                .proof(self));
        }
        let (params, mut claim, intro) = self.bound_context();
        let (diff, steps) = self.bound_steps(a, left)?;
        claim += &format!(" → 0 ≤ {diff}");
        let proof = format!("by\n  intro guard{intro}\n{steps}");
        let theorem = self.guarded_theorem(a, &params, &claim, &proof)?;
        Ok(format!(
            "{}{theorem}\n#print axioms certified\n",
            projection::HEADER
        ))
    }

    pub(super) fn bound_context(&self) -> (String, String, String) {
        let vars = (0..self.vars.len())
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let params = format!("{} ({vars} : K)", projection::ORDERED);
        let mut claim = self.order_claim();
        let mut intro = String::new();
        for (i, e) in self.original.iter().enumerate() {
            claim += &format!(" → {} = 0", e.lean());
            intro += &format!(" h{i}");
        }
        (params, claim, intro)
    }

    pub(super) fn bound_steps(&self, a: &Answer, mut left: usize) -> Result<(String, String)> {
        let Answer::Extremum {
            value,
            weights,
            identity,
            ..
        } = a
        else {
            return Err(INVALID.into());
        };
        let target = self.target.as_ref().unwrap().0.lean();
        let diff = if self.task == Goal::Minimum {
            format!("{target} - ({value} : K)")
        } else {
            format!("({value} : K) - {target}")
        };
        if let Some(id) = identity {
            let steps = match id {
                BoundIdentity::Contacts => {
                    contacts::check(self, a, &mut left)?.proof(self, weights)
                }
                BoundIdentity::SimplexSquares => simplex::derive(self, &mut left)?
                    .ok_or(INVALID)?
                    .proof(&diff),
                BoundIdentity::SumOfSquares => sos::derive(self, &mut left)?
                    .ok_or(INVALID)?
                    .proof(self, &diff),
                BoundIdentity::Tangent if !weights.is_empty() => {
                    curved::faces(self, &mut left, Some(weights))?.proof(self, &diff)
                }
                _ => curved::derive(self, &mut left)?.proof(self, &diff),
            };
            return Ok((diff, steps));
        }
        let f = Frame::new(self, &mut left)?;
        let mut rhs = "(0 : K)".to_string();
        let mut replacements = vec![];
        for (id, w) in weights {
            let expr = match f.sources[*id].origin {
                Origin::Guard(i) => self.guards[i].expr.lean(),
                Origin::Equation(i, shift) => {
                    let mut e = self.original[i].lean();
                    if !replacements.contains(&i) {
                        replacements.push(i);
                    }
                    if let Some(j) = shift {
                        e = format!("({e} * v{j})")
                    }
                    e
                }
            };
            rhs += &format!(" + ({w} : K) * {expr}");
        }
        let mut proof =
            format!("  have ident : {diff} = {rhs} := by grind (ringSteps := 500000)\n");
        for i in replacements {
            proof += &format!("  rw [h{i}] at ident\n");
        }
        proof += "  grind";
        Ok((diff, proof))
    }
}

#[cfg(test)]
mod tests {
    use crate::goal::{input::parse, DEFAULT_BUDGET};

    #[test]
    fn rejected_endpoint_leaves_no_opposite_bound() {
        for q in [
            "Model real x; x>=1; x<=1; x<1; minimum x",
            "Model real x; x>=1; x<=1; x!=1; minimum x",
        ] {
            let p = parse(q).unwrap();
            let mut opposite = vec![];
            let mut left = DEFAULT_BUDGET;
            assert!(p
                .endpoint(&mut left, &mut vec![], Some(&mut opposite))
                .is_err());
            assert!(opposite.is_empty());
        }
    }
}
