//! Discover a representation subject to the requested mathematical conclusion.
//! A linear relaxation can exclude solutions or force coordinates. It cannot
//! establish existence. Check every forced point against the original rows.
use crate::{linear, polynomial::Terms, Int, Rational as Q, Result};
use indexmap::IndexSet;
use num_traits::Zero;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn bits(mut mask: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(i)
    })
}

#[path = "goal_calculus.rs"]
mod calculus;
#[path = "goal_composition.rs"]
mod composition;
pub use composition::{Composition, Plan as CompositionPlan, Reduction, Split as CompositionSplit};
#[path = "goal_finite.rs"]
mod finite;
#[path = "goal_input.rs"]
mod input;
pub(crate) const MODEL_AXES: usize = 128;
pub(crate) use input::{parts, polynomial_terms, series, LIMIT};
#[path = "goal_operator.rs"]
mod identities;
#[path = "goal_measures.rs"]
pub mod measure;
#[path = "goal_projection.rs"]
mod projection;
#[path = "goal_square_forms.rs"]
mod square_forms;
pub(crate) use identities::{coefficients as operator_coefficients, request as operator_request};
pub use projection::{Projection, QuadraticWitness};
#[path = "goal_resources.rs"]
mod resources;
pub use resources::{ResourceUsage, Resources};
#[path = "goal_roots.rs"]
mod roots;
#[path = "goal_sum.rs"]
mod sum;
pub use finite::IndexTrial;
pub use input::{
    draw_reduction, partition_proof, partition_proof_with_resources, BoundDirection, BoundStep,
    DrawReduction, Factorization, PartialBound, PartitionProof, PartitionScope, BOUND_SCHEMA,
    MEASURE_TYPES, MEASURE_UNITS, OBJECT_TYPES, THEORY_TYPES,
};
pub use roots::{LinearFactor, RootSearch};

// The original problem travels with a projection. Admission and the
// expression reader must agree on the envelope for its source text.
pub(crate) fn image_input(text: &str) -> bool {
    text.len() <= 2_097_152 && text.trim_start().starts_with("Image ")
}

/// Read a request without searching.
pub(crate) fn readable(text: &str) -> Result<()> {
    input::parse(text).map(drop)
}

pub const SCHEMA: &str = "nietslov/goal/v1";
pub const DEFAULT_BUDGET: usize = 16_384;
/// Largest representable explicit work request.
pub const MAX_EXTENDED_BUDGET: usize = usize::MAX;
const DEPTH: usize = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    Measure,
    Value,
    Polynomial,
    Solutions,
    IntegerSolutions,
    Impossible,
    Determine,
    Observables,
    Minimum,
    Maximum,
    Image,
    Count,
    Factor,
    Matrix,
    Eigenvalues,
    Sum,
    Derivative,
    Integral,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionBound {
    SignChanges,
    Quartic,
    DiophantineTriple,
    SquareSum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundIdentity {
    Hankel,
    RankFit {
        transpose: bool,
    },
    Linear,
    Contacts,
    Tangent,
    Discriminant,
    SymmetricVertex,
    CubicSupport,
    CenteredTrace,
    SphericalSelection,
    KissingBound {
        dimension: usize,
    },
    SumOfSquares,
    SimplexSquares,
    Separation,
    BalancedProduct,
    FiniteImage,
    Mediants,
    Support {
        fourth_powers: bool,
    },
    CompleteProjection {
        rule: ProjectionBound,
        axis: usize,
        first: u64,
        second: Option<u64>,
    },
    Sublevel,
    Determinant,
    OrderedGaps,
    PrincipalMinors,
    Critical,
    Constant,
    Capacity {
        first: usize,
    },
    RatioSum {
        shapiro: bool,
    },
    Spectral {
        width: usize,
    },
}

/// A real algebraic number. If the ends agree, it is that rational number.
/// Otherwise it is the only root between them of the integer polynomial,
/// whose coefficients ascend.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlgebraicNumber {
    /// The same number in radicals, when a square root suffices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<String>,
    pub polynomial: Vec<String>,
    pub lower: String,
    pub upper: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    PolynomialIdentity {
        value: String,
        coefficients: Vec<String>,
        order: usize,
        weights: Vec<String>,
    },
    Value {
        value: String,
    },
    Polynomial {
        variables: Vec<String>,
        terms: Vec<(Vec<usize>, String)>,
    },
    Unique {
        values: BTreeMap<String, String>,
    },
    /// One admissible point refutes an impossibility claim.
    Witness {
        values: BTreeMap<String, String>,
    },
    /// Each (coefficients, value) is a constant linear observation.
    /// The base point and one displacement per free column witness completeness.
    Observables {
        variables: Vec<String>,
        basis: Vec<(Vec<String>, String)>,
        free_columns: Vec<usize>,
        points: Vec<Vec<String>>,
    },
    Determined {
        value: String,
        example: BTreeMap<String, String>,
    },
    Extremum {
        value: String,
        example: BTreeMap<String, String>,
        weights: Vec<(usize, String)>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        identity: Option<BoundIdentity>,
    },
    /// A bound attained at a point with an irrational coordinate or value.
    AlgebraicExtremum {
        value: AlgebraicNumber,
        example: BTreeMap<String, AlgebraicNumber>,
    },
    /// Normalize direction in the given form. If a companion is present,
    /// first add companion / sqrt(value) to direction.
    NormalizedExtremum {
        value: String,
        direction: BTreeMap<String, String>,
        squared_norm: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        companion: Option<BTreeMap<String, String>>,
    },
    /// The ordered real roots of the monic node polynomial carry
    /// masses numerator(root) / nodes′(root). Coefficients ascend.
    /// Additional (site, mass) slots have zero mass at the left endpoint.
    Quadrature {
        value: String,
        nodes: Vec<String>,
        numerator: Vec<String>,
        slots: Vec<(String, String)>,
    },
    /// Normalized inner products in norm-equation order, up to rotation.
    GramExtremum {
        value: String,
        gram: Vec<Vec<String>>,
    },
    /// Every element of the declared field except these sorted rationals.
    Cofinite {
        excluded: Vec<String>,
    },
    Image {
        values: Vec<String>,
        examples: Vec<BTreeMap<String, String>>,
    },
    Count {
        count: String,
    },
    Points {
        variables: Vec<String>,
        points: Vec<Vec<u32>>,
    },
    /// Distinct integer solutions. Factors also retain nonintegral roots
    /// so that a verifier can establish completeness without a search.
    IntegerRoots {
        variable: String,
        values: Vec<String>,
        factors: Vec<LinearFactor>,
    },
    Roots {
        variable: String,
        roots: Vec<(String, usize)>,
    },
    /// Both signs of center ± sqrt(d) for each positive d, with multiplicity per sign.
    SquarePreimages {
        variable: String,
        center: String,
        squares: Vec<(String, usize)>,
    },
    /// Union of center ± sqrt(square), one pair per real quadratic branch.
    QuadraticBranches {
        variable: String,
        branches: Vec<(String, String)>,
    },
    /// Start at zero and apply y ↦ ±sqrt(offset + y) in order, then add center.
    NestedPreimages {
        variable: String,
        center: String,
        offsets: Vec<String>,
    },
    /// Each (a,d) gives center ± √(a ± √d), both signs independent.
    RadicalPairs {
        variable: String,
        center: String,
        pairs: Vec<(String, String)>,
    },
    Factors {
        variable: String,
        scalar: String,
        factors: Vec<LinearFactor>,
    },
    Sum {
        start: String,
        upper: String,
        coefficients: Vec<String>,
        below_start: String,
        value: Option<String>,
    },
    Derivative {
        variable: String,
        coefficients: Vec<String>,
        at: Option<String>,
        value: Option<String>,
    },
    Antiderivative {
        variable: String,
        coefficients: Vec<String>,
        arbitrary_constant: bool,
    },
    Integral {
        variable: String,
        from: String,
        to: String,
        primitive: Vec<String>,
        value: String,
    },
    Eigenvalues {
        roots: Vec<(String, usize)>,
    },
    Rank {
        rank: usize,
        independent_rows: Vec<usize>,
        weights: Vec<Vec<String>>,
    },
    Inverse {
        entries: Vec<Vec<String>>,
    },
    Singular {
        left_kernel: Vec<String>,
    },
    Nullspace {
        basis: Vec<Vec<String>>,
        free_columns: Vec<usize>,
    },
    Empty,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub schema: String,
    pub problem: String,
    pub depth: usize,
    pub answer: Answer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projection: Option<Projection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<Composition>,
}

#[derive(Debug, Serialize)]
pub struct Trial {
    pub depth: usize,
    pub equations: usize,
    pub coordinates: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<IndexTrial>,
}

/// A recovered premise or target, indexed by a half-open UTF-8 byte range
/// in the original problem. The model statements are in dependency order.
#[derive(Clone, Debug, Serialize)]
pub struct Clause {
    pub start: usize,
    pub end: usize,
    pub statements: Vec<String>,
}

/// Diagnostic evidence only. Both assignments satisfy the original model.
#[derive(Debug, Serialize)]
pub struct Counterexample {
    pub points: [BTreeMap<String, String>; 2],
    pub values: [String; 2],
    /// A proposed feature on which the assignments agree, when found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_on: Option<Vec<(Vec<usize>, String)>>,
}

#[derive(Debug, Default, Serialize)]
pub struct ReductionSearch {
    pub samples: usize,
    pub candidates: usize,
    pub refuted: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterexample: Option<Counterexample>,
}

#[derive(Debug, Default, Serialize)]
pub struct Discovery {
    /// A one-sided deduction when the original question remains open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<PartialBound>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduction_search: Option<ReductionSearch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<ResourceUsage>,
    /// Structural reductions of a model beyond dense expansion limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factorization: Option<Factorization>,
    pub goal: Option<Goal>,
    /// Equivalent request after lowering a formal object or relation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interpretation: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clauses: Vec<Clause>,
    /// Requested or inferred output unit for a physical measurement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub work: usize,
    pub trials: Vec<Trial>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_search: Option<RootSearch>,
    pub reason: Option<String>,
    pub certificate: Option<Certificate>,
}

struct Problem {
    real_coordinates: bool,
    // The coordinates that must be rational, as a set of bits.
    rational: u64,
    space: Option<input::Space>,
    periodic: Option<input::Periodic>,
    clauses: Vec<Clause>,
    unit: Option<String>,
    interpretation: Option<String>,
    guards: Vec<input::Guard>,
    checks: Vec<input::Check>,
    task: Goal,
    sum: Option<sum::Range>,
    matrix: Option<input::Matrix>,
    calculus: Option<calculus::Operation>,
    finite: Option<finite::Domain>,
    // Cleared residuals on successor coordinates, only for positive counts.
    positive_rows: Option<Box<[input::Expr]>>,
    quotient: Option<Box<input::Quotient>>,
    target: Option<(input::Expr, Terms, Int)>,
    // An extremum of a quotient has this in place of a polynomial target.
    objective: Option<Box<input::Objective>>,
    vars: Vec<String>,
    original: Vec<input::Expr>,
    rows: Vec<(Terms, Int)>,
}

fn rational_root(q: &Q) -> Option<Q> {
    if num_traits::Signed::is_negative(q) {
        return None;
    }
    let s = Q::new(q.numer().sqrt(), q.denom().sqrt());
    (&s * &s == *q).then_some(s)
}

fn coordinate(n: usize, i: usize) -> Vec<usize> {
    let mut m = vec![0; n];
    m[i] = 1;
    m
}

impl Problem {
    fn observation(task: Goal, vars: Vec<String>) -> Self {
        Self {
            task,
            vars,
            real_coordinates: false,
            rational: 0,
            periodic: None,
            space: None,
            clauses: vec![],
            unit: None,
            interpretation: None,
            guards: vec![],
            checks: vec![],
            sum: None,
            matrix: None,
            calculus: None,
            finite: None,
            positive_rows: None,
            quotient: None,
            target: None,
            objective: None,
            original: vec![],
            rows: vec![],
        }
    }

    // Dense rational coordinates shared by finite differences and calculus.
    fn coefficients(&self) -> Result<Vec<Q>> {
        let (terms, den) = &self.rows[0];
        let degree = terms.last().map_or(0, |(m, _)| m[0]);
        if degree > 12 || den.bits() > 1024 || terms.iter().any(|(_, c)| c.bits() > 1024) {
            return Err("polynomial degree or coefficient limit".into());
        }
        let mut a = vec![Q::zero(); degree + 1];
        for (m, c) in terms {
            a[m[0]] = Q::new(c.clone(), den.clone());
        }
        Ok(a)
    }

    fn affine(&self) -> bool {
        self.rows
            .iter()
            .all(|(row, _)| row.iter().all(|(m, _)| m.iter().sum::<usize>() <= 1))
    }

    fn normalized(&self) -> Answer {
        let (terms, den) = &self.rows[0];
        let exact = |c: &Int| Q::new(c.clone(), den.clone()).to_string();
        if self.vars.is_empty() {
            return Answer::Value {
                value: terms.first().map_or_else(|| "0".into(), |(_, c)| exact(c)),
            };
        }
        Answer::Polynomial {
            variables: self.vars.clone(),
            terms: terms.iter().map(|(m, c)| (m.clone(), exact(c))).collect(),
        }
    }

    fn evaluate_terms(terms: &Terms, point: &[Q]) -> Q {
        terms
            .iter()
            .map(|(m, c)| {
                m.iter()
                    .zip(point)
                    .filter(|(d, _)| **d != 0)
                    .fold(Q::from_integer(c.clone()), |v, (&d, q)| v * q.pow(d as i32))
            })
            .sum()
    }

    // Whether the values are exactly one admissible point.
    fn witnessed(&self, values: &BTreeMap<String, String>, left: &mut usize) -> Result<bool> {
        let read = |key: &String| values.get(key)?.parse::<Q>().ok();
        let point = self.vars.iter().map(read).collect::<Option<Vec<_>>>();
        let point = point.filter(|p| p.len() == values.len() && self.satisfies(p));
        point.map_or(Ok(false), |p| self.admissible(&p, left))
    }

    fn satisfies(&self, point: &[Q]) -> bool {
        self.rows
            .iter()
            .all(|(ts, _)| Self::evaluate_terms(ts, point).is_zero())
    }

    // Multiply zero equations by all monomials up to a small total degree.
    // Order original coordinates first and the unit last. Each monomial
    // occurring anywhere in a round is represented by a single column.
    fn trial(
        &self,
        depth: usize,
        remaining: &mut usize,
        trials: &mut Vec<Trial>,
    ) -> Result<Option<Answer>> {
        let n = self.vars.len();
        let zero = vec![0; n];
        let mut shifts = vec![zero.clone()];
        if depth >= 1 {
            shifts.extend((0..n).map(|i| coordinate(n, i)));
        }
        if depth >= 2 {
            for i in 0..n {
                for j in i..n {
                    let mut m = coordinate(n, i);
                    m[j] += 1;
                    shifts.push(m);
                }
            }
        }
        let mut columns: IndexSet<Vec<usize>> = (0..n).map(|i| coordinate(n, i)).collect();
        // A polynomial observation of an affine space needs no columns for
        // products. Work directly in a basis of its free parameters.
        let parametric = depth == 0
            && self.target.as_ref().is_some_and(|(_, terms, _)| {
                terms.iter().any(|(m, _)| m.iter().sum::<usize>() > 1)
            })
            && self.affine();
        if let Some((_, target, _)) = self.target.as_ref().filter(|_| !parametric) {
            columns.extend(
                target
                    .iter()
                    .filter(|(m, _)| m != &zero)
                    .map(|(m, _)| m.clone()),
            );
            if columns.len() > 128 {
                return Err("coordinate limit".into());
            }
        }
        let mut sparse = vec![];
        for shift in shifts {
            for (terms, _) in &self.rows {
                if terms.is_empty() {
                    continue;
                }
                let mut row = vec![];
                for (powers, c) in terms {
                    let m: Vec<_> = powers.iter().zip(&shift).map(|(a, b)| a + b).collect();
                    let index = if m == zero {
                        None
                    } else {
                        Some(columns.insert_full(m).0)
                    };
                    row.push((index, c));
                    if columns.len() > 128 {
                        return Err("coordinate limit".into());
                    }
                }
                sparse.push(row);
            }
        }
        let width = columns.len() + 1;
        let cost = (width * sparse.len()).max(1);
        *remaining = remaining.checked_sub(cost).ok_or("budget exhausted")?;
        trials.push(Trial {
            depth,
            equations: sparse.len(),
            coordinates: width,
            parameters: None,
            index: None,
        });
        if sparse.is_empty() && self.target.is_none() && self.task != Goal::Impossible {
            return Ok(Some(Answer::All));
        }
        let mut rows = vec![vec![Q::zero(); width]; sparse.len()];
        if rows.is_empty() {
            rows.push(vec![Q::zero(); width]);
        }
        for (out, terms) in rows.iter_mut().zip(sparse) {
            for (j, c) in terms {
                out[j.unwrap_or(width - 1)] = Q::from_integer(c.clone());
            }
        }
        let kernel = linear::nullspace(&rows)?;
        // A genuine solution gives a kernel vector whose last entry is
        // one. If that entry cannot vary, the equations are inconsistent.
        if kernel.free.last() != Some(&(width - 1)) {
            if self.target.is_some() {
                return Err("inconsistent conditions".into());
            }
            return Ok(Some(Answer::Empty));
        }
        let (origin, directions) = kernel.basis.split_last().unwrap();
        let assignment = |point: &[Q]| {
            self.vars
                .iter()
                .cloned()
                .zip(point.iter().map(ToString::to_string))
                .collect()
        };
        if self.task == Goal::Impossible {
            // A free lifted monomial need not move any original coordinate.
            // Only a forced point can prove emptiness by failing a guard.
            let fixed = directions.iter().all(|d| d[..n].iter().all(Zero::is_zero));
            if self.satisfies(&origin[..n]) && self.admissible(&origin[..n], remaining)? {
                return Ok(Some(Answer::Witness {
                    values: assignment(origin),
                }));
            }
            if fixed {
                return Ok(Some(Answer::Empty));
            }
            if depth == 0 {
                if let Some(point) = projection::model_point(self, remaining)? {
                    return Ok(Some(Answer::Witness {
                        values: assignment(&point),
                    }));
                }
            }
            return Ok(None);
        }
        // A requested quantity can be forced even when every input varies.
        if let Some((expr, target, den)) = &self.target {
            if !self.satisfies(&origin[..n]) {
                return Ok(None);
            }
            let admitted = self.admissible(&origin[..n], remaining)?;
            if !admitted && (depth != 0 || directions.is_empty() || !self.affine()) {
                return Ok(None);
            }
            let value = if parametric {
                *remaining = remaining.checked_sub(1).ok_or("budget exhausted")?;
                let Ok(answer) = expr.on_space(&origin[..n], directions) else {
                    return Ok(None);
                };
                trials.last_mut().unwrap().parameters = Some(directions.len());
                let Some(v) = answer else { return Ok(None) };
                v
            } else {
                let mut query = vec![Q::zero(); width];
                for (m, c) in target {
                    query[columns.get_index_of(m).unwrap_or(width - 1)] =
                        Q::new(c.clone(), den.clone());
                }
                if directions
                    .iter()
                    .any(|d| !linear::project(&query, d).is_zero())
                {
                    return Ok(None);
                }
                linear::project(&query, origin)
            };
            // Constancy is independent of which point witnesses existence.
            // Reuse the same free coordinates only if the origin was illegal.
            let example = if admitted {
                assignment(origin)
            } else {
                let Some(point) = self.feasible_point(origin, directions, remaining)? else {
                    return Ok(None);
                };
                assignment(&point)
            };
            return Ok(Some(Answer::Determined {
                value: value.to_string(),
                example,
            }));
        }
        if directions
            .iter()
            .any(|d| d[..n].iter().any(|q| !q.is_zero()))
        {
            return Ok(None);
        }
        if !self.satisfies(&origin[..n]) {
            // No assignment can have both the forced values and the original products.
            return Ok(Some(Answer::Empty));
        }
        Ok(Some(Answer::Unique {
            values: assignment(origin),
        }))
    }

    fn replay_budget(&self) -> usize {
        self.space
            .as_ref()
            .map_or(DEFAULT_BUDGET, input::Space::replay_budget)
    }

    fn at(
        &self,
        depth: usize,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut ResourceUsage,
    ) -> Result<Option<Answer>> {
        if let Some(domain) = self.finite {
            if depth != 0 {
                return Ok(None);
            }
            let answer = finite::solve(self, domain, left, trace, usage);
            // Squares and factors can bound what the signs alone cannot.
            if self.task == Goal::Count && matches!(&answer, Err(e) if e == finite::NO_BOUND) {
                return self.count(left).map(Some);
            }
            return answer.map(Some);
        }
        if self.space.is_none()
            && matches!(
                self.task,
                Goal::Solutions | Goal::Determine | Goal::Impossible
            )
        {
            return self.trial(depth, left, trace);
        }
        if depth != 0 {
            return Ok(None);
        }
        if let Some(periodic) = &self.periodic {
            return periodic.solve(left, trace).map(Some);
        }
        if let Some(space) = &self.space {
            return space.solve(self, left, trace, usage).map(Some);
        }
        if matches!(self.task, Goal::Minimum | Goal::Maximum) {
            return self.extremum(left, trace).map(Some);
        }
        if self.task == Goal::Count {
            return self.count(left).map(Some);
        }
        if let Some(matrix) = &self.matrix {
            return matrix.discover(left, trace).map(Some);
        }
        if let Some(op) = &self.calculus {
            return op.discover(self, left, trace).map(Some);
        }
        if let Some(range) = &self.sum {
            return range.discover(self, left, trace).map(Some);
        }
        *left = left.checked_sub(1).ok_or("budget exhausted")?;
        Ok(Some(self.normalized()))
    }
}

/// A strict expression language. The caller supplies neither an encoding nor
/// an intermediate equation. Work counts matrix entries, index states,
/// addressed points, division attempts, or one normalization.
pub fn discover(problem: &str, budget: usize) -> Discovery {
    automatic(
        problem,
        &mut ResourceUsage::new(Resources::with_work(budget)),
    )
}

pub fn discover_with_resources(problem: &str, limits: Resources) -> Discovery {
    let mut usage = ResourceUsage::new(limits);
    let mut result = automatic(problem, &mut usage);
    result.resources = Some(usage);
    result
}

fn special(problem: &str, usage: &mut ResourceUsage) -> Option<Discovery> {
    measure::discover(problem, usage).or_else(|| identities::discover(problem, usage.limits.work))
}

fn automatic(problem: &str, usage: &mut ResourceUsage) -> Discovery {
    if let Some(result) = special(problem, usage) {
        return result;
    }
    let mut result = search_all(problem, usage);
    // Keep existing dense proofs. An unresolved small model may have
    // lost its pair structure when the polynomial reader expanded it.
    if result.certificate.is_none()
        && result.factorization.is_none()
        && matches!(result.goal, Some(Goal::Minimum | Goal::Maximum))
        && result.work < usage.limits.work
        && problem.trim_start().starts_with("Model ")
    {
        if let Ok(p) = input::factored_model(problem.trim()) {
            if matches!(&p.space, Some(input::Space::Factored(g)) if g.retry_extremum(p.task)) {
                let mut next =
                    direct_search(problem, &mut Ok(p), usage.limits.work - result.work, usage);
                next.work += result.work;
                result.trials.append(&mut next.trials);
                if next.certificate.is_some() {
                    next.trials = result.trials;
                    return next;
                }
                result.work = next.work;
            }
        }
    }
    let extremum = matches!(result.goal, Some(Goal::Minimum | Goal::Maximum));
    if extremum && result.certificate.is_none() && result.work < usage.limits.work {
        turning_point(problem, &mut result, usage.limits.work);
    }
    result
}

// Every other method of proof comes first.
fn turning_point(problem: &str, result: &mut Discovery, budget: usize) {
    let Ok(p) = input::parse(problem) else { return };
    if p.space.is_some() || p.objective.is_some() {
        return;
    }
    let mut left = budget - result.work;
    match p.turning_point(&mut left) {
        Ok(None) => {}
        Ok(Some(answer)) => {
            result.reason = None;
            result.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                depth: 0,
                answer,
                projection: None,
                composition: None,
            });
        }
        // An interrupted attempt does not hide the limit that stopped an
        // earlier one.
        Err(e)
            if e == "budget exhausted"
                && (result.reason.as_ref()).is_some_and(|r| r.ends_with(&e)) => {}
        Err(e) => result.reason = Some(e),
    }
    result.work = budget - left;
}

fn search_all(problem: &str, usage: &mut ResourceUsage) -> Discovery {
    let budget = usage.limits.work;
    let mut deferred = input::Deferred::default();
    let (mut parsed, reading) = prepare_observation(problem, &mut deferred);
    let mut result = search(problem, &mut parsed, reading, deferred, usage);
    if result.certificate.is_none() && result.work < budget {
        if let Ok(p) = &parsed {
            if let Some(input::Space::Factored(g)) = &p.space {
                let mut left = budget - result.work;
                result.partial = g.consequence(problem, p.task, &mut left);
                result.work = budget - left;
            }
        }
    }
    // A dense relaxation can miss a bounded integer search or the geometry
    // of a distance objective. Keep the work from both attempts.
    if result.certificate.is_none()
        && result.work < budget
        && problem.trim_start().starts_with("Model ")
    {
        let alternative = parsed
            .as_ref()
            .ok()
            .filter(|p| p.space.is_none() && p.objective.is_none())
            .and_then(|p| match p.task {
                Goal::Minimum => input::sublevel(problem).ok(),
                Goal::Maximum if p.real_coordinates && problem.contains("det(") => {
                    input::factored_model(problem.trim()).ok()
                }
                Goal::Maximum
                    if p.real_coordinates
                        && p.original.len() >= 2
                        && p.vars.len() > p.original.len()
                        && p.target
                            .as_ref()
                            .is_some_and(|(x, _, _)| matches!(x, input::Expr::Variable(_))) =>
                {
                    input::factored_model(problem.trim()).ok()
                }
                _ => None,
            });
        if let Some(p) = alternative {
            let minimum = p.task == Goal::Minimum;
            let mut next = direct_search(problem, &mut Ok(p), budget - result.work, usage);
            next.work += result.work;
            result.trials.append(&mut next.trials);
            if minimum
                || next
                    .certificate
                    .as_ref()
                    .is_some_and(|c| matches!(c.answer, Answer::GramExtremum { .. }))
            {
                next.trials = result.trials;
                return next;
            }
            result.work = next.work;
        }
    }
    // Constancy plus an example proves both extrema. Only this stronger
    // conclusion transfers. Two differing values never rule out a bound.
    let extremum = parsed.as_ref().is_ok_and(|p| {
        matches!(p.task, Goal::Minimum | Goal::Maximum)
            && p.space.is_none()
            && p.objective.is_none()
            && !p.guards.is_empty()
    });
    if result.certificate.is_some()
        || result.work >= budget
        || (!extremum && result.reason.as_deref() != Some(projection::UNKNOWN))
    {
        return result;
    }
    let Ok(mut p) = parsed else { return result };
    let mut left = budget - result.work;
    let mut plan = CompositionPlan::Bounds;
    let mut attempt = if extremum {
        Err(projection::UNKNOWN.to_owned())
    } else {
        p.determine_by_bounds(&mut left, &mut result.trials, false)
    };
    if attempt.as_ref().is_err_and(|e| e != "budget exhausted")
        && left > 0
        && !extremum
        && p.needs_observables()
    {
        plan = CompositionPlan::Observables;
        attempt = p.observables(&mut left, &mut result.trials, false);
    }
    let mut reductions = vec![];
    let mut projection = None;
    if attempt.as_ref().is_err_and(|e| e != "budget exhausted") && left > 0 {
        plan = CompositionPlan::Reductions;
        attempt = p
            .reduce_target(&mut left, &mut result.trials, &mut result.reduction_search)
            .map(|(answer, proof, chain)| {
                projection = proof;
                reductions = chain;
                (answer, String::new())
            });
    }
    match attempt {
        Ok((answer, _)) => {
            let answer = match answer {
                Answer::Determined { value, example } if extremum => Answer::Extremum {
                    value,
                    example,
                    weights: vec![],
                    identity: Some(BoundIdentity::Constant),
                },
                other => other,
            };
            result.reason = None;
            result.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                depth: 0,
                answer,
                projection,
                composition: Some(Composition {
                    reductions,
                    plan,
                    steps: vec![],
                }),
            });
        }
        Err(e) if e == "budget exhausted" => result.reason = Some(e),
        Err(_) => (),
    }
    result.work = budget - left;
    result
}

fn search(
    problem: &str,
    parsed: &mut Result<Problem>,
    reading: Option<std::borrow::Cow<'_, str>>,
    deferred: input::Deferred,
    usage: &mut ResourceUsage,
) -> Discovery {
    let budget = usage.limits.work;
    let Some(reading) = reading else {
        return direct_search(problem, parsed, budget, usage);
    };
    if parsed.as_ref().is_ok_and(Problem::guarded_image) {
        return direct_search(problem, parsed, budget, usage);
    }
    // Reserve room for component projections on larger polynomial systems.
    // The integer index and single-equation searches retain the full budget.
    let wide = parsed.as_ref().is_ok_and(|p| {
        p.finite.is_none()
            && p.checks.is_empty()
            && match p.task {
                Goal::Image => p.original.len() >= 2,
                Goal::Determine => p.original.len() >= 3 && !p.affine(),
                _ => false,
            }
    });
    let first = if wide {
        budget.min(3 * (budget.max(DEFAULT_BUDGET) / 16))
    } else {
        budget
    };
    let mut result = direct_search(problem, parsed, first, usage);
    if result.certificate.is_some() || budget == 0 && result.goal.is_some() {
        return result;
    }
    let Ok(observation) = composition::read(&reading) else {
        return result;
    };
    result.goal = Some(observation.task);
    if let std::borrow::Cow::Owned(text) = reading {
        if result.interpretation.is_none() {
            result.interpretation = Some(text);
            result.clauses = deferred.clauses;
        }
    }
    if budget == 0 {
        result.reason = Some("budget exhausted".into());
        return result;
    }
    let spent = if result.reason.as_deref() == Some("budget exhausted") {
        first
    } else {
        result.work
    };
    let mut left = budget - spent;
    if left == 0 {
        return result;
    }
    match composition::discover(observation, &mut left) {
        Ok((answer, proof)) => {
            result.reason = None;
            result.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                depth: 0,
                answer,
                projection: None,
                composition: Some(proof),
            });
        }
        Err(reason) if left < budget - spent => result.reason = Some(reason),
        Err(_) => (),
    }
    result.work = budget - left;
    result
}

/// Run the original solver without searching for intermediate observations.
pub fn discover_direct(problem: &str, budget: usize) -> Discovery {
    let mut usage = ResourceUsage::new(Resources::with_work(budget));
    if let Some(result) = special(problem, &mut usage) {
        return result;
    }
    direct_search(problem, &mut input::parse(problem), budget, &mut usage)
}

pub fn discover_direct_with_resources(problem: &str, limits: Resources) -> Discovery {
    let mut usage = ResourceUsage::new(limits);
    let mut result = special(problem, &mut usage).unwrap_or_else(|| {
        direct_search(problem, &mut input::parse(problem), limits.work, &mut usage)
    });
    result.resources = Some(usage);
    result
}

fn direct_search(
    problem: &str,
    parsed: &mut Result<Problem>,
    initial: usize,
    usage: &mut ResourceUsage,
) -> Discovery {
    let mut result = Discovery::default();
    let p = match parsed {
        Ok(p) => p,
        Err(e) => {
            result.reason = Some(std::mem::take(e));
            return result;
        }
    };
    result.goal = Some(p.task);
    if let Some(input::Space::Factored(g)) = &p.space {
        result.factorization = Some(g.summary());
    }
    result.interpretation = p.interpretation.take();
    result.unit = p.unit.take();
    result.clauses = std::mem::take(&mut p.clauses);
    let mut left = initial;
    // Preserve the original pairing before dense elimination can
    // consume the budget on a distance system or a moment sequence.
    if p.space.is_none()
        && p.real_coordinates
        && (p.task == Goal::Maximum || p.task == Goal::Minimum && p.rows.len() >= 2)
        && p.guards.len() >= 3
        && problem.trim_start().starts_with("Model ")
    {
        if let Ok(q) = input::factored_model(problem.trim()) {
            if let Some(input::Space::Factored(g)) = &q.space {
                let proposal = if g.moment_candidate(p.task) {
                    g.quadrature(&q, &mut left)
                } else if p.task == Goal::Maximum {
                    g.projector(p.task, &mut left)
                } else {
                    Ok(None)
                };
                if let Ok(Some(answer)) = proposal {
                    result.factorization = Some(g.summary());
                    result.work = initial - left;
                    result.certificate = Some(Certificate {
                        schema: SCHEMA.into(),
                        problem: problem.into(),
                        answer,
                        depth: 0,
                        projection: None,
                        composition: None,
                    });
                    return result;
                }
            }
        }
    }
    if p.task == Goal::Observables || roots::applies(p) {
        let attempt = if p.task == Goal::Observables {
            p.observables(&mut left, &mut result.trials, false)
                .map(|(answer, _)| answer)
        } else {
            roots::discover(p, &mut left, &mut result.root_search)
        };
        result.work = initial - left;
        match attempt {
            Ok(answer) => {
                result.certificate = Some(Certificate {
                    schema: SCHEMA.into(),
                    composition: (p.task == Goal::Observables).then_some(Composition {
                        reductions: vec![],
                        plan: CompositionPlan::Observables,
                        steps: vec![],
                    }),
                    projection: None,
                    problem: problem.into(),
                    depth: 0,
                    answer,
                })
            }
            Err(reason) => result.reason = Some(reason),
        }
        return result;
    }
    // A nonlinear observation may have a finite image even when no
    // hidden coordinate is fixed. Keep the unlifted fast path, then
    // eliminate for the observation before any dense expansion.
    let project = p.quotient.is_some()
        || p.task == Goal::Image
        || (p.task == Goal::Determine
            && p.finite.is_none()
            && (!p.guards.is_empty() || !p.affine()));
    let rounds = if p.quotient.is_some() || p.task == Goal::Image {
        0
    } else if project {
        1
    } else {
        DEPTH + 1
    };
    for depth in 0..rounds {
        let attempt = match p.eliminate_ratios(problem, &mut left) {
            Ok(None) => p.at(depth, &mut left, &mut result.trials, usage),
            other => other,
        };
        result.work = initial - left;
        match attempt {
            Ok(Some(answer)) => {
                result.certificate = Some(Certificate {
                    schema: SCHEMA.to_string(),
                    composition: None,
                    projection: None,
                    problem: problem.to_string(),
                    depth,
                    answer,
                });
                return result;
            }
            Err(e) if (project || p.task == Goal::Impossible) && e == "coordinate limit" => {
                result.reason = Some(e);
                break;
            }
            Err(e) => {
                result.reason = Some(e);
                return result;
            }
            Ok(None) => {}
        }
        // Multiplying a consistent underdetermined affine system cannot
        // remove any of its actual solutions.
        if result.trials.last().is_some_and(|t| t.parameters.is_some())
            || (p.target.is_none() && p.affine())
        {
            break;
        }
    }

    if project {
        // A factor that is nonzero on the domain can be cancelled before
        // projection. Likewise a full autocorrelation can split an image
        // without ever introducing the target as another variable.
        let mut plan = None;
        if p.task == Goal::Image
            || (p.rows.len() >= 2
                && p.guards.iter().any(|g| g.cancellable().is_some())
                && !p.affine())
        {
            plan = projection::relations::reduce(p, &mut left, false)
                .ok()
                .map(|(a, _)| (a, CompositionPlan::Relations));
        }
        if plan.is_none()
            && p.target
                .as_ref()
                .is_some_and(|(_, ts, _)| ts.iter().any(|(m, _)| m.iter().sum::<usize>() > 2))
        {
            plan = square_forms::reduce(p, &mut left, false)
                .map(|(a, _)| (a, CompositionPlan::SquareForms))
                .or_else(|_| {
                    square_forms::products::reduce(p, &mut left, false)
                        .map(|(a, _)| (a, CompositionPlan::Products))
                })
                .ok();
        }
        if let Some((answer, plan)) = plan {
            result.work = initial - left;
            result.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                depth: 0,
                answer,
                projection: None,
                composition: Some(Composition {
                    reductions: vec![],
                    plan,
                    steps: vec![],
                }),
            });
            return result;
        }
        // Preserve the work budget of every existing projection. Only a
        // remaining, fully natural model may use the inferred integer box.
        let projected = match projection::discover(p, &mut left) {
            Ok((answer, proof)) => Ok((answer, Some(proof))),
            Err(reason) if reason != "budget exhausted" && p.natural_domain() => finite::solve(
                p,
                finite::Domain::Inferred,
                &mut left,
                &mut result.trials,
                usage,
            )
            .map(|answer| (answer, None)),
            Err(reason) if p.task == Goal::Image && reason == projection::UNKNOWN => {
                projection::cofinite::image(p, &mut left).map(|answer| (answer, None))
            }
            Err(reason) => Err(reason),
        };
        result.work = initial - left;
        match projected {
            Ok((answer, proof)) => {
                result.certificate = Some(Certificate {
                    schema: SCHEMA.into(),
                    problem: problem.to_string(),
                    depth: 0,
                    answer,
                    composition: None,
                    projection: proof,
                })
            }
            Err(e) => result.reason = Some(e),
        }
        return result;
    }
    // Integer coordinates allow a finite search where elimination fails.
    let settled = if p.task == Goal::Impossible {
        p.settle(&mut left)
    } else {
        Ok(None)
    };
    result.work = initial - left;
    match settled {
        Ok(Some((answer, plan))) => {
            result.reason = None;
            result.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                depth: 0,
                answer,
                projection: None,
                composition: plan.map(|plan| Composition {
                    reductions: vec![],
                    plan,
                    steps: vec![],
                }),
            })
        }
        Ok(None) => {
            (result.reason).get_or_insert_with(|| "coordinates not determined".into());
        }
        Err(e) => result.reason = Some(e),
    }
    result
}

fn explicit_observation(text: &str) -> bool {
    text.contains(" given ")
        && text
            .split_whitespace()
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("determine") || s.eq_ignore_ascii_case("image"))
}

// Recovery may leave a fully specified target that is not polynomial.
// Prefer a successfully decoded model. Never weaken a domain to obtain
// a solvable alternative. Discovery and certificate replay use one rule.
fn prepare_observation<'a>(
    text: &'a str,
    deferred: &mut input::Deferred,
) -> (Result<Problem>, Option<std::borrow::Cow<'a, str>>) {
    let parsed = input::prepare(text, deferred);
    let reading = if parsed.is_err() && deferred.text.as_deref().is_some_and(|s| s != text) {
        deferred.text.take().map(std::borrow::Cow::Owned)
    } else if let Some(p) = parsed.as_ref().ok().filter(|p| p.filtered_domain()) {
        Some(
            p.interpretation
                .clone()
                .map_or(std::borrow::Cow::Borrowed(text), std::borrow::Cow::Owned),
        )
    } else if text.len() <= 1024
        && (explicit_observation(text) || parsed.is_err() && text.trim().starts_with("Model "))
    {
        Some(std::borrow::Cow::Borrowed(text))
    } else {
        None
    };
    (parsed, reading)
}

// Supply the affine combination explicitly. Direct elimination inside
// the verifier can otherwise produce extremely deep proof terms.
fn affine_identity(p: &Problem, value: &str, example: &BTreeMap<String, String>) -> Option<String> {
    let (expr, ts, den) = p.target.as_ref()?;
    let row = |ts: &Terms, den: &Int| -> Option<Vec<Q>> {
        let mut a = vec![Q::zero(); p.vars.len() + 1];
        for (m, c) in ts {
            if m.iter().sum::<usize>() > 1 {
                return None;
            }
            a[m.iter().position(|&x| x == 1).unwrap_or(p.vars.len())] =
                Q::new(c.clone(), den.clone());
        }
        Some(a)
    };
    let rows = p
        .rows
        .iter()
        .map(|(ts, d)| row(ts, d))
        .collect::<Option<Vec<_>>>()?;
    let Some(mut q) = row(ts, den) else {
        // Keep polynomial evaluation separate from solving for the axes.
        // Each coordinate is a separate, small obligation in the kernel.
        let mut proof = "intro h\n".to_string();
        let mut facts = vec![];
        for (i, key) in p.vars.iter().enumerate() {
            if ts.iter().any(|(m, _)| m[i] != 0) {
                if !example.contains_key(key) || rows.is_empty() {
                    return None;
                }
                proof += &format!("    have axis{i} : v{i}=({}:K) := by grind\n", example[key]);
                facts.push(format!("axis{i}"));
            }
        }
        if facts.is_empty() || crate::linear::nullspace(&rows).ok()?.free.len() != 1 {
            return None;
        }
        return Some(format!(
            "{proof}    clear h\n    rw [{}]\n    grind",
            facts.join(",")
        ));
    };
    *q.last_mut()? -= projection::number(value).ok()?;
    // A constant identity needs no premises. Its rewrite would close
    // the equality before the linear combination is simplified.
    if q.iter().all(Zero::is_zero) {
        return None;
    }
    let f = linear::factor(&rows, &[q]).ok()?;
    let mut sum = "(0:K)".to_string();
    let mut steps = String::new();
    for (&i, w) in f.ports.iter().zip(f.queries[0].as_ref()?) {
        if w.is_zero() {
            continue;
        }
        sum += &format!(" + ({w}:K)*{}", p.original[i].lean());
        steps += &format!("    rw [h{i}]\n");
    }
    let names = (0..rows.len())
        .map(|i| format!("h{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    let split = if rows.len() == 1 {
        "intro h0".into()
    } else {
        format!("rintro ⟨{names}⟩")
    };
    // Rewrite the goal first. Rewriting the identity itself can erase
    // its left side when the requested observation is one of the givens.
    Some(format!("have idn : {} - ({value}:K) = {sum} := by grind (ringSteps := 500000)\n    {split}\n    apply Lean.Grind.AddCommGroup.sub_eq_zero_iff.mp\n    rw [idn]\n    clear idn\n{steps}    clear {}\n    grind",expr.lean(),names.replace(", "," ")))
}

impl Certificate {
    fn composed(&self, proof: &Composition, emit: bool, work: usize) -> Result<String> {
        if self.schema != SCHEMA || self.depth != 0 {
            return Err("invalid composition header".into());
        }
        if proof.plan == CompositionPlan::Reductions && proof.steps.is_empty() {
            return input::parse(&self.problem)?.check_reductions(
                &proof.reductions,
                &self.answer,
                self.projection.as_ref(),
                work,
                emit,
            );
        }
        if self.projection.is_some()
            || !proof.reductions.is_empty()
            || proof.plan == CompositionPlan::Reductions
        {
            return Err("invalid composition header".into());
        }
        if matches!(
            proof.plan,
            CompositionPlan::IntegerRange | CompositionPlan::Residues { .. }
        ) {
            if self.answer != Answer::Empty || !proof.steps.is_empty() {
                return Err("invalid integer proof".into());
            }
            let p = input::parse(&self.problem)?;
            let mut left = work;
            p.check_empty(proof.plan, &mut left)?;
            if emit {
                return p.integer_lean(&self.answer, Some(proof.plan), &mut left);
            }
            return Ok(String::new());
        }
        if matches!(
            proof.plan,
            CompositionPlan::SquareForms
                | CompositionPlan::Products
                | CompositionPlan::Relations
                | CompositionPlan::Bounds
                | CompositionPlan::Observables
        ) {
            let mut p = input::parse(&self.problem)?;
            let mut left = work;
            let (answer, source) = if proof.plan == CompositionPlan::Bounds {
                p.determine_by_bounds(&mut left, &mut vec![], emit)?
            } else if proof.plan == CompositionPlan::Observables {
                p.observables(&mut left, &mut vec![], emit)?
            } else if proof.plan == CompositionPlan::Relations {
                projection::relations::reduce(&p, &mut left, emit)?
            } else if proof.plan == CompositionPlan::Products {
                square_forms::products::reduce(&p, &mut left, emit)?
            } else {
                square_forms::reduce(&p, &mut left, emit)?
            };
            if answer != self.answer || !proof.steps.is_empty() {
                return Err("invalid algebraic decomposition".into());
            }
            return Ok(source);
        }
        let reading = prepare_observation(&self.problem, &mut input::Deferred::default())
            .1
            .ok_or("missing conditional reading")?;
        proof.check(&reading, &self.answer, emit, work)
    }

    fn checked(&self, export: bool, limits: Option<Resources>) -> Result<Problem> {
        if self.schema != SCHEMA || self.depth > DEPTH {
            return Err("invalid goal witness".into());
        }
        let mut p = if matches!(
            self.answer,
            Answer::Extremum {
                identity: Some(BoundIdentity::Sublevel),
                ..
            }
        ) {
            input::sublevel(&self.problem)?
        } else if matches!(
            self.answer,
            Answer::Quadrature { .. }
                | Answer::GramExtremum { .. }
                | Answer::Extremum {
                    identity: Some(
                        BoundIdentity::Hankel
                            | BoundIdentity::RankFit { .. }
                            | BoundIdentity::Spectral { .. }
                            | BoundIdentity::CenteredTrace
                            | BoundIdentity::SphericalSelection
                            | BoundIdentity::KissingBound { .. }
                            | BoundIdentity::CubicSupport
                    ),
                    ..
                }
                | Answer::Extremum {
                    identity: Some(BoundIdentity::RatioSum { .. }),
                    ..
                }
        ) {
            input::factored_model(self.problem.trim())?
        } else {
            input::parse(&self.problem)?
        };
        let limits = limits.unwrap_or_else(|| Resources::with_work(p.replay_budget()));
        let mut limit = limits.work;
        if p.task == Goal::Observables {
            return Err("missing observable basis".into());
        }
        if let Some(proof) = &self.projection {
            if self.depth != 0 || p.space.is_some() || p.periodic.is_some() {
                return Err("invalid projection depth".into());
            }
            proof.check(&p, &self.answer, &mut limit)?;
            return Ok(p);
        }
        if matches!(self.answer, Answer::Cofinite { .. }) {
            if self.depth != 0 || projection::cofinite::image(&p, &mut limit)? != self.answer {
                return Err("invalid cofinite image".into());
            }
            return Ok(p);
        }
        if p.quotient.is_some() || p.task == Goal::Image {
            return Err("missing image identity".into());
        }
        if let Answer::Witness { values } = &self.answer {
            if p.task != Goal::Impossible
                || p.space.is_some()
                || !p.witnessed(values, &mut limit)?
            {
                return Err("invalid model witness".into());
            }
            return Ok(p);
        }
        if p.space.is_none() && matches!(p.task, Goal::Minimum | Goal::Maximum) {
            if self.depth != 0 {
                return Err("invalid bound depth".into());
            }
            p.check_bound(&self.answer, &mut limit)?;
            return Ok(p);
        }
        if let Some(op) = &p.calculus {
            if self.depth != 0 || !op.verify(&p, &self.answer) {
                return Err("invalid calculus identity".into());
            }
            return Ok(p);
        }
        if let Some(range) = &p.sum {
            if self.depth != 0 || !range.verify(&p, &self.answer) {
                return Err("invalid sum identity".into());
            }
            return Ok(p);
        }
        if roots::applies(&p) {
            if self.depth != 0 || !roots::verify(&p, &self.answer, limit)? {
                return Err("invalid product".into());
            }
            return Ok(p);
        }
        if let Some(input::Space::Factored(g)) = &p.space {
            if export {
                // Give the reason for a refusal before a long replay.
                g.table_proof(&p, &self.answer)?;
            }
            if matches!(
                self.answer,
                Answer::Extremum {
                    identity: Some(BoundIdentity::Determinant),
                    ..
                }
            ) {
                if self.depth != 0 {
                    return Err("invalid determinant depth".into());
                }
                g.verify_determinant(
                    &p,
                    &self.answer,
                    &mut limit,
                    &mut ResourceUsage::new(limits),
                )?;
                return Ok(p);
            }
            if matches!(
                self.answer,
                Answer::Extremum {
                    identity: Some(BoundIdentity::Linear),
                    ..
                }
            ) {
                if self.depth != 0 {
                    return Err("invalid affine depth".into());
                }
                g.check_linear(
                    &p,
                    &self.answer,
                    &mut limit,
                    &mut ResourceUsage::new(limits),
                )?;
                return Ok(p);
            }
            if matches!(self.answer, Answer::Quadrature { .. }) {
                if self.depth != 0 {
                    return Err("invalid quadrature depth".into());
                }
                g.check_quadrature(&p, &self.answer, &mut limit)?;
                return Ok(p);
            }
            if matches!(self.answer, Answer::GramExtremum { .. }) {
                let expected = match p.task {
                    Goal::Maximum => g.packing(&mut limit, Some(&self.answer))?,
                    Goal::Minimum => g.energy(&mut limit)?,
                    _ => None,
                };
                let expected = match expected {
                    Some(a) => Some(a),
                    None => g.projector(p.task, &mut limit)?,
                };
                if self.depth != 0 || expected.as_ref() != Some(&self.answer) {
                    return Err("invalid distance bound".into());
                }
                return Ok(p);
            }
            if let Answer::Extremum {
                identity:
                    Some(
                        id @ (BoundIdentity::Hankel
                        | BoundIdentity::RankFit { .. }
                        | BoundIdentity::CenteredTrace
                        | BoundIdentity::SphericalSelection
                        | BoundIdentity::KissingBound { .. }
                        | BoundIdentity::CubicSupport
                        | BoundIdentity::Capacity { .. }
                        | BoundIdentity::RatioSum { .. }
                        | BoundIdentity::Spectral { .. }),
                    ),
                ..
            } = &self.answer
            {
                if self.depth != 0 {
                    return Err("invalid sharp bound depth".into());
                }
                g.check_sharp(&p, &self.answer, *id, &mut limit)?;
                return Ok(p);
            }
            g.check_example(&p, &self.answer)?;
        }
        if export && finite::unexported_sum(&p) {
            return Err("no Lean export for the reciprocal partition".into());
        }
        // Avoid replaying an expensive enumeration that cannot be exported.
        if export {
            match &p.space {
                Some(input::Space::Draw(draw)) => draw.check_export()?,
                Some(
                    s
                    @ (input::Space::Descent(_) | input::Space::Edges(_) | input::Space::Cover(_)),
                ) => {
                    s.proof(&self.problem, &p, &self.answer, 0)?;
                }
                _ => {}
            }
        }
        let mut usage = ResourceUsage::new(limits);
        let mut answer = p.at(self.depth, &mut limit, &mut vec![], &mut usage);
        // Projection certificates were handled above. A direct witness
        // takes precedence over the integer fallback here as in discovery.
        if self.depth == 0 && !matches!(answer, Ok(Some(_))) && p.natural_domain() {
            p.finite = Some(finite::Domain::Inferred);
            answer = p.at(0, &mut limit, &mut vec![], &mut usage);
        }
        let answer = answer?;
        // Earlier finite enumerations recorded just the optimal value.
        if matches!((&self.answer,&answer),(Answer::Value{value},Some(Answer::Extremum{identity:Some(BoundIdentity::Determinant),value:v,..})) if value==v)
        {
            return Ok(p);
        }
        if answer.as_ref() != Some(&self.answer) {
            return Err("answer does not follow".into());
        }
        Ok(p)
    }

    /// Rebuild just the certified representation, with no search over depths.
    pub fn verify(&self) -> bool {
        self.replay(None).is_ok()
    }

    fn replay(&self, limits: Option<Resources>) -> Result<()> {
        if let Some(result) = measure::replay(self, limits.unwrap_or_default()) {
            return result;
        }
        if let Some(c) = self.polynomial_identity()? {
            return c.check_budget(limits.unwrap_or_default().work);
        }
        if let Some(proof) = &self.composition {
            return self
                .composed(proof, false, limits.unwrap_or_default().work)
                .map(drop);
        }
        self.checked(false, limits).map(drop)
    }

    /// An insufficient replay budget is inconclusive, not a refutation.
    pub fn verify_with_resources(&self, limits: Resources) -> Result<bool> {
        self.verify_native(Some(limits))
    }

    pub(crate) fn verify_native(&self, limits: Option<Resources>) -> Result<bool> {
        match self.replay(limits) {
            Ok(()) => Ok(true),
            Err(e)
                if matches!(
                    e.as_str(),
                    "budget exhausted" | "table budget exhausted" | "finite product exceeds budget"
                ) =>
            {
                Err(e)
            }
            Err(_) => Ok(false),
        }
    }

    /// Re-prove the conclusion about the original expressions, independently
    /// of both the discovered feature space and the native elimination.
    pub fn lean_source(&self) -> Result<String> {
        self.export(None)
    }

    pub fn lean_source_with_resources(&self, limits: Resources) -> Result<String> {
        self.export(Some(limits))
    }

    fn export(&self, limits: Option<Resources>) -> Result<String> {
        // Replay recognizes closed measures by name. The expression parser
        // would call them unsupported requests.
        if measure::request(&self.problem).is_some() {
            return Err("closed measure has no Lean export".into());
        }
        let work = limits.unwrap_or_default().work;
        if let Some(c) = self.polynomial_identity()? {
            return c.lean_with_budget(work);
        }
        if let Some(proof) = &self.composition {
            return self.composed(proof, true, work);
        }
        let p = self.checked(true, limits)?;
        if let Some(proof) = &self.projection {
            return proof.lean(&p, &self.answer);
        }
        if p.space.is_none() && matches!(p.task, Goal::Minimum | Goal::Maximum) {
            return p.bound_lean(&self.answer, work);
        }
        if let Some(periodic) = &p.periodic {
            return periodic.proof(&self.answer);
        }
        if let Some(space) = &p.space {
            return space.proof(&self.problem, &p, &self.answer, work);
        }
        if let Some(domain) = p.finite {
            return finite::proof(&p, domain, &self.answer).or_else(|e| {
                if e == finite::NO_BOUND {
                    p.integer_lean(&self.answer, None, &mut { work })
                } else {
                    Err(e)
                }
            });
        }
        if let Some(matrix) = &p.matrix {
            return matrix.proof(&p, &self.answer);
        }
        let n = p.vars.len();
        let params = if n == 0 {
            String::new()
        } else {
            format!(
                "({} : K)",
                (0..n)
                    .map(|i| format!("v{i}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        };
        let mut proof = "grind".to_string();
        let rhs = match &self.answer {
            Answer::PolynomialIdentity { .. } => {
                return Err("unexpected polynomial identity".into())
            }
            Answer::QuadraticBranches { .. }
            | Answer::NestedPreimages { .. }
            | Answer::RadicalPairs { .. } => return roots::branch_proof(&p, &self.answer),
            Answer::SquarePreimages {
                center, squares, ..
            } => return roots::square_proof(&p, center, squares),
            Answer::Extremum { .. }
            | Answer::GramExtremum { .. }
            | Answer::Quadrature { .. }
            | Answer::AlgebraicExtremum { .. }
            | Answer::NormalizedExtremum { .. } => return Err("unexpected extremum".into()),
            Answer::Derivative { .. } | Answer::Antiderivative { .. } | Answer::Integral { .. } => {
                return calculus::proof(&p, &self.answer)
            }
            Answer::Sum {
                coefficients,
                value,
                ..
            } => return sum::proof(&p, coefficients, value.as_deref()),
            Answer::IntegerRoots {
                values, factors, ..
            } => return roots::integer_proof(&p, values, factors),
            Answer::Roots { roots, .. } | Answer::Eigenvalues { roots } => roots
                .iter()
                .map(|(r, _)| format!("v0 = ({r} : K)"))
                .collect::<Vec<_>>()
                .join(" ∨ "),
            Answer::Factors {
                scalar, factors, ..
            } => {
                let mut product = format!("({scalar} : K)");
                for f in factors {
                    product += &format!(
                        " * (({} : K) * v0 + ({} : K)) ^ {}",
                        f.linear, f.constant, f.multiplicity
                    );
                }
                product
            }
            Answer::Rank { .. }
            | Answer::Nullspace { .. }
            | Answer::Inverse { .. }
            | Answer::Singular { .. } => return Err("missing matrix".into()),
            Answer::Observables { .. } => return Err("missing observable basis".into()),
            Answer::Cofinite { .. } => return Err("cofinite image has no Lean export".into()),
            Answer::Image { .. } => return Err("missing projection".into()),
            Answer::Count { .. } => return p.integer_lean(&self.answer, None, &mut { work }),
            Answer::Points { .. } => return Err("missing finite domain".into()),
            Answer::Determined { value, example } => {
                let witness = p
                    .vars
                    .iter()
                    .map(|k| format!("({} : K)", example[k]))
                    .collect::<Vec<_>>()
                    .join(", ");
                let argument =
                    affine_identity(&p, value, example).unwrap_or_else(|| "grind".into());
                proof = format!(
                    "\n  constructor\n  · {argument}\n  · refine ⟨{witness}, ?_⟩\n    grind"
                );
                format!("({value} : K)")
            }
            Answer::Value { value } => format!("({value} : K)"),
            Answer::Polynomial { terms, .. } => {
                let mut sum = vec!["(0 : K)".to_string()];
                for (powers, c) in terms {
                    let mut term = format!("({c} : K)");
                    for (i, power) in powers.iter().enumerate() {
                        if *power != 0 {
                            term += &format!(" * v{i} ^ {power}");
                        }
                    }
                    sum.push(term);
                }
                sum.join(" + ")
            }
            Answer::Unique { values } => p
                .vars
                .iter()
                .enumerate()
                .map(|(i, k)| format!("v{i} = ({} : K)", values[k]))
                .collect::<Vec<_>>()
                .join(" ∧ "),
            Answer::Witness { .. } => return p.integer_lean(&self.answer, None, &mut { work }),
            Answer::Empty if p.task == Goal::Impossible => {
                return p.integer_lean(&self.answer, None, &mut { work })
            }
            Answer::Empty => "False".into(),
            Answer::All => "True".into(),
        };
        let claim = if matches!(
            p.task,
            Goal::Solutions | Goal::Determine | Goal::Eigenvalues
        ) {
            let lhs = p
                .original
                .iter()
                .map(|e| format!("{} = 0", e.lean()))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            if let Some((target, _, _)) = &p.target {
                let binders = (0..n)
                    .map(|i| format!("w{i}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let instance = lhs.replace('v', "w");
                format!(
                    "(({lhs}) → {} = {rhs}) ∧ (∃ {binders} : K, {instance})",
                    target.lean()
                )
            } else if let Answer::Roots { roots, .. } | Answer::Eigenvalues { roots } = &self.answer
            {
                // The equivalence alone would omit the multiplicities.
                let (terms, den) = &p.rows[0];
                let scale = Q::new(terms.last().unwrap().1.clone(), den.clone());
                let mut product = format!("({scale} : K)");
                for (root, multiplicity) in roots {
                    product += &format!(" * (v0 - ({root} : K)) ^ {multiplicity}");
                }
                proof = "\n  constructor\n  · grind\n  · grind".into();
                format!(
                    "({} = {product}) ∧ (({lhs}) ↔ ({rhs}))",
                    p.original[0].lean()
                )
            } else {
                format!("({lhs}) ↔ ({rhs})")
            }
        } else {
            format!("{} = {rhs}", p.original[0].lean())
        };
        let binders =
            format!(" {{K : Type}} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] {params}");
        let theorem = p.guarded_theorem(&self.answer, &binders, &claim, &format!("by {proof}"))?;
        Ok(format!(
            "import Std\nset_option maxHeartbeats 2000000\n{theorem}\n#print axioms certified\n"
        ))
    }
}
