//! Eliminate all hidden variables, leaving only the requested observation.
//! Each new equation carries its expression in the original equations.
//! Neither the order of elimination nor the search is trusted by replay.
use super::{roots, Answer, Problem, Q};
use crate::{questions, Int, Result};
use num_integer::Integer;
use num_traits::{One, Zero};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[path = "goal_cofinite.rs"]
pub(super) mod cofinite;
#[path = "goal_correlation.rs"]
mod correlation;
#[path = "goal_quadratic.rs"]
mod quadratic;
#[path = "goal_relations.rs"]
pub(super) mod relations;
pub use quadratic::QuadraticWitness;
type Powers = Vec<usize>;
type Poly = BTreeMap<Powers, Q>;
type Point = BTreeMap<String, String>;
type Sparse = Vec<(Powers, String)>;
const LIMIT: &str = "projection limit";
const MISSING: &str = "missing projection witness";
pub(super) const UNKNOWN: &str = "unresolved observation";
pub(super) const MAX_DEGREE: usize = 64;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// One multiplier per original residual and one for the equation t - target.
    pub multipliers: Vec<Sparse>,
    /// Powers in a covering identity, not solution multiplicities.
    pub powers: Vec<usize>,
    /// Additional factors impossible under a guard on the observation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<(String, usize)>,
    /// Optional monic cofactor, lowest degree first. Its constant term
    /// is positive and all other coefficients are nonnegative.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub positive_factor: Vec<String>,
    /// An exact real witness when rational coordinates cannot be recovered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quadratic: Option<QuadraticWitness>,
    /// Complete, ordered coordinate cover before testing the image conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preimages: Option<Vec<String>>,
}

impl Problem {
    pub(super) fn guarded_image(&self) -> bool {
        self.task == super::Goal::Image && !self.guards.is_empty()
    }
}

// Prove completeness on the coordinate, where each witness is unique. A
// guard on a hidden variable cannot be decided from one projected witness.
fn coordinate_problem(p: &Problem) -> Result<Problem> {
    if p.vars.len() != 1 || p.rows.is_empty() || p.quotient.is_some() {
        return Err(UNKNOWN.into());
    }
    let mut axis = Problem::observation(super::Goal::Image, p.vars.clone());
    // Prove the cover over the reals. Each root still needs a rational witness.
    axis.real_coordinates = true;
    axis.original = p.original.clone();
    axis.rows = p.rows.clone();
    let x = super::input::Expr::Variable(0);
    let (terms, den) = x.compile(1)?;
    axis.target = Some((x, terms, den));
    Ok(axis)
}

// On a nonnegative axis every power is nonnegative. On an unrestricted
// ordered axis only even powers give that guarantee.
fn nonnegative_power(p: &Problem, degree: usize) -> bool {
    p.nonnegative_target()
        || (p.task == super::Goal::Image && p.real_coordinates && degree % 2 == 0)
}

fn filter_image(p: &Problem, roots: &[String], left: &mut usize) -> Result<Answer> {
    let (_, terms, den) = p.target.as_ref().ok_or(UNKNOWN)?;
    let mut image = BTreeMap::new();
    for r in roots {
        let x = number(r)?;
        // The cover checked the equations. Charge and bound the remaining
        // substitutions by the same width times degree rule.
        let bits = x.numer().bits().max(x.denom().bits()) as usize;
        if bits > 128 {
            for ts in p.guards.iter().map(|g| g.finite().0).chain([terms]) {
                if !fits_powers(bits, ts.iter().map(|(m, _)| m), left)? {
                    return Err(LIMIT.into());
                }
            }
        }
        let point = [x];
        if p.admissible(&point, left)? {
            spend(left, terms.len() + 1)?;
            let y = Problem::evaluate_terms(terms, &point) / den;
            if y.numer().bits().max(y.denom().bits()) > 1024 {
                return Err(LIMIT.into());
            }
            image
                .entry(y)
                .or_insert_with(|| Point::from([(p.vars[0].clone(), r.clone())]));
        }
    }
    let (values, examples) = image.into_iter().map(|(y, x)| (y.to_string(), x)).unzip();
    Ok(Answer::Image { values, examples })
}

fn spend(left: &mut usize, amount: usize) -> Result<()> {
    *left = left.checked_sub(amount).ok_or("budget exhausted")?;
    Ok(())
}

fn add(p: &mut Poly, m: Powers, c: Q) -> Result<()> {
    let v = if let Some(old) = p.get(&m) {
        old + c
    } else {
        c
    };
    if v.is_zero() {
        p.remove(&m);
    } else if v.numer().bits() > 1024
        || v.denom().bits() > 1024
        || m.iter().sum::<usize>() > MAX_DEGREE
        || (p.len() >= 512 && !p.contains_key(&m))
    {
        return Err(LIMIT.into());
    } else {
        p.insert(m, v);
    }
    Ok(())
}

fn accumulate(p: &mut Poly, b: &Poly, shift: &[usize], c: &Q, left: &mut usize) -> Result<()> {
    spend(left, b.len())?;
    for (m, k) in b {
        add(p, m.iter().zip(shift).map(|(i, j)| i + j).collect(), k * c)?;
    }
    Ok(())
}

fn generators(p: &Problem) -> Result<Vec<Poly>> {
    let (_, terms, den) = p.target.as_ref().ok_or(UNKNOWN)?;
    let lift = |terms: &crate::polynomial::Terms, den: &Int| -> Result<Poly> {
        let mut a = Poly::new();
        for (m, c) in terms {
            let mut k = m.clone();
            k.push(0);
            add(&mut a, k, Q::new(c.clone(), den.clone()))?;
        }
        Ok(a)
    };
    let mut system = p
        .rows
        .iter()
        .map(|(s, d)| lift(s, d))
        .collect::<Result<Vec<_>>>()?;
    let mut target = lift(terms, &-den)?;
    if let Some(q) = &p.quotient {
        let (ts, d) = &q.coefficients;
        for (mut m, k) in lift(ts, d)? {
            *m.last_mut().unwrap() = 1;
            add(&mut target, m, k)?;
        }
    } else {
        add(
            &mut target,
            super::coordinate(p.vars.len() + 1, p.vars.len()),
            Q::one(),
        )?;
    }
    system.push(target);
    Ok(system)
}

// Lexicographic elimination with the observation last. Critical pairs
// manufacture the missing equations only when leading terms overlap.
struct Row {
    f: Poly,
    weights: Vec<Poly>,
}

impl Row {
    fn lead(&self) -> &Powers {
        self.f.last_key_value().unwrap().0
    }
    fn update(&mut self, other: &Row, shift: &[usize], c: &Q, left: &mut usize) -> Result<()> {
        accumulate(&mut self.f, &other.f, shift, c, left)?;
        for (a, b) in self.weights.iter_mut().zip(&other.weights) {
            accumulate(a, b, shift, c, left)?;
        }
        Ok(())
    }

    fn reduce(&mut self, basis: &[Row], left: &mut usize) -> Result<()> {
        while let Some((m, c)) = self.f.last_key_value() {
            spend(left, 1)?;
            let Some(b) = basis
                .iter()
                .rev()
                .find(|b| b.lead().iter().zip(m).all(|(i, j)| i <= j))
            else {
                break;
            };
            let shift: Vec<_> = m.iter().zip(b.lead()).map(|(i, j)| i - j).collect();
            self.update(b, &shift, &-c, left)?;
        }
        if let Some((_, c)) = self.f.last_key_value() {
            let scale = c.recip();
            for a in std::iter::once(&mut self.f).chain(&mut self.weights) {
                for k in a.values_mut() {
                    *k *= &scale;
                    if k.numer().bits() > 1024 || k.denom().bits() > 1024 {
                        return Err(LIMIT.into());
                    }
                }
            }
        }
        Ok(())
    }
}

pub(super) fn discover(p: &Problem, left: &mut usize) -> Result<(Answer, Projection)> {
    if p.guarded_image() {
        let (answer, mut proof) = discover(&coordinate_problem(p)?, left)?;
        let Answer::Image { values, .. } = answer else {
            return Err(UNKNOWN.into());
        };
        let image = filter_image(p, &values, left)?;
        proof.preimages = Some(values);
        return Ok((image, proof));
    }
    let n = p.vars.len();
    let system = generators(p)?;
    let mut deferred = None;
    let mut failure = UNKNOWN.to_string();
    let size = system.len();
    let mut pending = VecDeque::new();
    let mut basis: Vec<Row> = vec![];
    let mut inputs = system.into_iter().enumerate();
    loop {
        let mut row = Row {
            f: Poly::new(),
            weights: vec![Poly::new(); size],
        };
        // Reduce the givens before adding a rational graph. Its leading
        // powers can otherwise obscure smaller relations.
        let defer = p.quotient.is_some() && inputs.len() == 1 && !pending.is_empty();
        if let Some((i, p)) = (!defer).then(|| inputs.next()).flatten() {
            spend(left, p.len() + 1)?;
            row.f = p;
            row.weights[i].insert(vec![0; n + 1], Q::one());
            // Once two reducers can compete, prefer cancellation without
            // multiplication on the original givens. Substituting a linear
            // row first can expand a shared nonlinear term unnecessarily.
            if basis.len() >= 2 && i + 1 < size && !row.f.is_empty() {
                if let Some(b) = basis.iter().find(|b| b.lead() == row.lead()) {
                    spend(left, 1)?;
                    let scale = -row.f.last_key_value().unwrap().1;
                    row.update(b, &vec![0; n + 1], &scale, left)?;
                }
            }
        } else if let Some((i, j)) = pending.pop_front() {
            spend(left, 1)?;
            let a: &Row = &basis[i];
            let b: &Row = &basis[j];
            let diff = |a: &Row, b: &Row| {
                a.lead()
                    .iter()
                    .zip(b.lead())
                    .map(|(x, y)| x.saturating_sub(*y))
                    .collect::<Vec<_>>()
            };
            row.update(a, &diff(b, a), &Q::one(), left)?;
            row.update(b, &diff(a, b), &-Q::one(), left)?;
        } else {
            // Later equations can expose witnesses for an earlier cover.
            if let Some(i) = deferred {
                if basis.len() > i + 1 {
                    return close(p, &basis[i], &basis, left);
                }
            }
            return Err(failure);
        }
        row.reduce(&basis, left)?;
        if row.f.is_empty() {
            continue;
        }
        let m = row.lead();
        if m[..n].iter().all(|&x| x == 0) {
            // A consequence can include unattainable roots. A later one
            // may remove them. Never drop a value for lack of a witness.
            match close(p, &row, &basis, left) {
                Ok(done) => return Ok(done),
                Err(e) if e == "budget exhausted" => return Err(e),
                Err(e) => {
                    deferred = (e == MISSING).then_some(basis.len());
                    failure = e;
                }
            }
        }
        if basis.len() >= 64 {
            return Err(LIMIT.into());
        }
        for (i, a) in basis.iter().enumerate() {
            if a.lead().iter().zip(m).any(|(&x, &y)| x > 0 && y > 0) {
                pending.push_back((i, basis.len()));
            }
        }
        basis.push(row);
    }
}

// Convert a rational univariate to primitive integral coefficients.
pub(super) fn primitive(cs: &[Q]) -> questions::Poly {
    let d = cs.iter().fold(Int::one(), |s, q| s.lcm(q.denom()));
    questions::primitive(cs.iter().map(|q| q.numer() * (&d / q.denom())).collect())
}

pub(super) fn candidates(cs: &[Q], left: &mut usize) -> Result<Vec<Q>> {
    spend(left, cs.len())?;
    match cs.len() {
        2 => Ok(vec![-&cs[0] / &cs[1]]),
        3 if !cs[2].is_zero() => {
            let center = -&cs[1] / (&cs[2] * Int::from(2));
            let Some(d) = super::rational_root(&(&center * &center - &cs[0] / &cs[2])) else {
                return Ok(vec![]);
            };
            if d.is_zero() {
                Ok(vec![center])
            } else {
                Ok(vec![&center - &d, center + d])
            }
        }
        3..=13 => roots::candidates(&primitive(cs), left, &mut None),
        _ => Err(LIMIT.into()),
    }
}

// Specialize a row at a partial assignment. Only a genuine univariate
// constraint may restrict every extension of the current assignment.
fn specialize(
    row: &Poly,
    point: &[Option<Q>],
    left: &mut usize,
) -> Result<Option<(usize, Vec<Q>)>> {
    spend(left, row.len())?;
    let mut column = None;
    let mut cs = vec![Q::zero()];
    for (m, k) in row {
        let mut q = k.clone();
        let mut degree = 0;
        for (j, &d) in m.iter().enumerate().filter(|(_, d)| **d != 0) {
            if let Some(x) = &point[j] {
                q *= x.pow(d as i32);
            } else if column.replace(j).is_some_and(|i| i != j) {
                return Ok(None);
            } else {
                degree = d;
            }
        }
        if cs.len() <= degree {
            cs.resize(degree + 1, Q::zero());
        }
        cs[degree] += q;
    }
    while cs.last().is_some_and(Zero::is_zero) {
        cs.pop();
    }
    Ok((!cs.is_empty()).then(|| (column.unwrap_or(0), cs)))
}

// A two-variable quadratic gives an interval for either coordinate
// through the discriminant of the other. Try integral slices nearest
// its endpoints. This only proposes witnesses, never excludes points.
fn slices(f: &Poly, j: usize) -> Option<[Q; 2]> {
    let mut coefficients: [[Q; 3]; 3] = Default::default();
    let mut other = None;
    for (m, c) in f {
        let degree = m.iter().sum::<usize>();
        if degree > 2 {
            return None;
        }
        for (k, _) in m.iter().enumerate().filter(|(k, e)| *k != j && **e != 0) {
            if other.replace(k).is_some_and(|i| i != k) {
                return None;
            }
        }
        coefficients[m[j]][degree - m[j]] = c.clone();
    }
    let [[c, b, a], [e, d, _], [g, _, _]] = coefficients;
    let four = Int::from(4);
    let poly = primitive(&[
        &b * &b - &a * c * &four,
        &b * &d * Int::from(2) - &a * e * &four,
        &d * &d - a * g * four,
    ]);
    if poly[2].is_zero() {
        return None;
    }
    let disc = &poly[1] * &poly[1] - &poly[0] * &poly[2] * Int::from(4);
    if disc < Int::ZERO {
        return None;
    }
    let r = disc.sqrt();
    let den = &poly[2] * Int::from(2);
    Some([
        Q::from_integer((-&poly[1] - &r).div_ceil(&den)),
        Q::from_integer((-&poly[1] + r).div_floor(&den)),
    ])
}

// A degree-64 monomial on 128-bit coordinates has at most 8192 bits
// per component before the coefficient. Keep that same product bound
// for low-degree images, charging the additional limbs on both paths.
fn fits_powers<'a>(
    bits: usize,
    mut powers: impl ExactSizeIterator<Item = &'a Powers>,
    left: &mut usize,
) -> Result<bool> {
    spend(left, powers.len() * (bits.div_ceil(128) - 1))?;
    Ok(!powers.any(|m| m.iter().sum::<usize>() * bits > MAX_DEGREE * 128))
}

fn fits_witness<'a>(
    p: &Problem,
    x: &Q,
    rows: impl Iterator<Item = &'a Poly>,
    left: &mut usize,
) -> Result<bool> {
    let bits = x.numer().bits().max(x.denom().bits());
    if bits <= 128 {
        return Ok(true);
    }
    if bits > 1024 || p.task != super::Goal::Image || !p.guards.is_empty() || p.quotient.is_some() {
        return Ok(false);
    }
    for row in rows {
        if !fits_powers(bits as usize, row.keys(), left)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn witness(p: &Problem, basis: &[Row], point: &mut [Option<Q>], left: &mut usize) -> Result<bool> {
    let mut best: Option<(usize, Vec<Q>)> = None;
    for row in basis {
        let Some((j, cs)) = specialize(&row.f, point, left)? else {
            continue;
        };
        if cs.len() == 1 {
            return Ok(false);
        }
        if best.as_ref().is_none_or(|(_, bs)| cs.len() < bs.len()) {
            best = Some((j, cs));
        }
    }
    let (j, values) = if let Some((j, cs)) = best {
        let xs = match candidates(&cs, left) {
            Ok(xs) => xs,
            Err(e) if e == "budget exhausted" => return Err(e),
            // Failure to solve a specialization says nothing about
            // another branch. No negative conclusion depends on this.
            Err(_) => return Ok(false),
        };
        (j, xs)
    } else if let Some(j) = (0..point.len())
        .filter(|&j| point[j].is_none())
        .max_by_key(|&j| {
            // Specialize nonlinear coordinates first, leaving linear ones for recovery.
            basis
                .iter()
                .flat_map(|row| row.f.keys())
                .map(|m| m[j])
                .max()
                .unwrap_or(0)
        })
    {
        // Heuristic values can witness existence only. Coverage always
        // follows from the separately verified polynomial identity.
        let mut seeds = vec![Q::zero(), Q::one(), -Q::one()];
        for row in basis {
            if let Some(pair) = slices(&row.f, j) {
                for x in pair {
                    if !seeds.contains(&x) {
                        seeds.push(x)
                    }
                }
                break;
            }
        }
        (j, seeds)
    } else {
        return p.admits_optional(point, left);
    };
    for x in values {
        if !fits_witness(p, &x, basis.iter().map(|row| &row.f), left)? {
            continue;
        }
        point[j] = Some(x);
        if witness(p, basis, point, left)? {
            return Ok(true);
        }
        point[j] = None;
    }
    Ok(false)
}

/// Reuse specialization on the original equations without an observation.
/// A missed candidate says nothing about emptiness.
pub(super) fn model_point(p: &Problem, left: &mut usize) -> Result<Option<Vec<Q>>> {
    let mut basis = Vec::new();
    for (terms, _) in &p.rows {
        spend(left, terms.len() + 1)?;
        let mut f = Poly::new();
        for (powers, c) in terms {
            add(&mut f, powers.clone(), Q::from_integer(c.clone()))?;
        }
        basis.push(Row { f, weights: vec![] });
    }
    let mut point = vec![None; p.vars.len()];
    if !witness(p, &basis, &mut point, left)? {
        return Ok(None);
    }
    let values = point
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or(MISSING)?;
    Ok(p.satisfies(&values).then_some(values))
}

// Look for disagreement on small integral slices. The remaining coordinates
// can be rational. A missed slice is never a proof of an empty fibre.
pub(super) fn probes(p: &Problem, left: &mut usize) -> Result<Vec<Vec<Q>>> {
    let n = p.vars.len();
    let mut system = generators(p)?;
    system.pop(); // no condition on the answer
    let basis = system
        .into_iter()
        .map(|f| Row { f, weights: vec![] })
        .collect::<Vec<_>>();
    let mut points = vec![];
    let mut seen = std::collections::BTreeSet::new();
    // Reserve work for proving hypotheses. Expand the integer radius with
    // the remaining work, sharing it between slice count and witness cost.
    let allowance = *left / 2;
    let radius = allowance.isqrt() as i64;
    let mut probes = allowance;
    'slices: for seed in std::iter::once(0).chain((1..=radius).flat_map(|x| [x, -x])) {
        for j in 0..n {
            if spend(&mut probes, 1).is_err() {
                break 'slices;
            }
            let mut point = vec![None; n];
            point[j] = Some(Q::from_integer(seed.into()));
            point.push(Some(Q::zero()));
            match witness(p, &basis, &mut point, &mut probes) {
                Ok(true) => {
                    let x = point.into_iter().take(n).flatten().collect::<Vec<_>>();
                    if seen.insert(x.clone()) {
                        points.push(x)
                    }
                }
                Ok(false) => (),
                Err(_) => break 'slices,
            }
        }
    }
    spend(left, allowance - probes)?;
    Ok(points)
}

// A projected optimum can lie outside the original variety. Try to lift
// its value by triangular reduction. Only a checked point proves attainment.
pub(super) fn attain(p: &Problem, value: &Q, left: &mut usize) -> Result<Point> {
    let mut basis = vec![];
    for f in generators(p)? {
        let mut row = Row { f, weights: vec![] };
        row.reduce(&basis, left)?;
        if !row.f.is_empty() {
            basis.push(row)
        }
    }
    let mut point = vec![None; p.vars.len()];
    point.push(Some(value.clone()));
    if !witness(p, &basis, &mut point, left)? {
        return Err(MISSING.into());
    }
    Ok(p.vars
        .iter()
        .cloned()
        .zip(point.into_iter().map(|x| x.unwrap().to_string()))
        .collect())
}

fn close(
    p: &Problem,
    cover: &Row,
    basis: &[Row],
    left: &mut usize,
) -> Result<(Answer, Projection)> {
    let n = p.vars.len();
    let mut cs = vec![Q::zero(); cover.lead()[n] + 1];
    for (m, c) in &cover.f {
        cs[m[n]] = c.clone();
    }
    let mut residual = primitive(&cs);

    let roots = if cs.len() == 1 {
        vec![]
    } else {
        candidates(&cs, left)?
    };
    // An unrestricted determination cannot discard any candidates.
    // Reject a nonsingleton before spending work on its factors.
    if p.task == super::Goal::Determine && roots.len() != 1 && p.guards.is_empty() {
        return Err(UNKNOWN.into());
    }
    let mut excluded = vec![];
    let mut possible = vec![];
    let mut powers = vec![];
    let range = (p.task == super::Goal::Determine
        && roots.iter().filter(|x| !p.excluded(x)).take(2).count() == 2)
        .then(|| p.range_filter(left))
        .transpose()?;
    for x in &roots {
        let mut power = 0;
        while residual.len() > 1 {
            spend(left, 1)?;
            let Some(d) = questions::divide(&residual, &[-x.numer(), x.denom().clone()]) else {
                break;
            };
            residual = d;
            power += 1;
        }
        if p.excluded(x) || range.as_ref().is_some_and(|reject| reject(x)) {
            excluded.push((x.to_string(), power))
        } else {
            powers.push(power);
            possible.push(x.clone())
        }
    }
    let mut positive_factor = vec![];
    if residual.len() != 1 {
        // A positive constant plus nonnegative terms has no zero.
        let leading = residual.last().ok_or(UNKNOWN)?;
        if residual[0].is_zero()
            || residual
                .iter()
                .enumerate()
                .any(|(i, x)| *x < Int::zero() || !x.is_zero() && !nonnegative_power(p, i))
        {
            return Err("unresolved projection factor".into());
        }
        positive_factor = residual
            .iter()
            .map(|x| Q::new(x.clone(), leading.clone()).to_string())
            .collect();
    }
    let roots = possible;
    if p.task == super::Goal::Determine && roots.len() != 1 {
        return Err(UNKNOWN.into());
    }
    let mut examples = vec![];
    let mut quadratic = None;
    for x in &roots {
        let mut point = vec![None; n];
        point.push(Some(x.clone()));
        if !witness(p, basis, &mut point, left)? {
            let q = QuadraticWitness::recover(p, basis, left)?;
            examples.push(q.example(p));
            quadratic = Some(q);
            continue;
        }
        examples.push(
            p.vars
                .iter()
                .cloned()
                .zip(point.iter().map(|q| q.as_ref().unwrap().to_string()))
                .collect::<Point>(),
        );
    }
    let answer = if p.task == super::Goal::Determine {
        Answer::Determined {
            value: roots[0].to_string(),
            example: examples.remove(0),
        }
    } else {
        Answer::Image {
            values: roots.iter().map(ToString::to_string).collect(),
            examples,
        }
    };
    let multipliers = cover
        .weights
        .iter()
        .map(|p| p.iter().map(|(m, c)| (m.clone(), c.to_string())).collect())
        .collect();
    let proof = Projection {
        multipliers,
        powers,
        excluded,
        positive_factor,
        quadratic,
        preimages: None,
    };
    proof.check(p, &answer, left)?;
    Ok((answer, proof))
}

pub(super) fn number(s: &str) -> Result<Q> {
    if s.len() > 640
        || !s
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'-' | b'/'))
    {
        return Err(LIMIT.into());
    }
    let q: Q = s.parse().map_err(|_| LIMIT)?;
    if q.numer().bits() > 1024 || q.denom().bits() > 1024 || q.to_string() != s {
        return Err(LIMIT.into());
    }
    Ok(q)
}

impl Projection {
    fn factors<'a>(
        &'a self,
        values: &'a [String],
    ) -> impl Iterator<Item = (&'a String, &'a usize)> {
        values
            .iter()
            .zip(&self.powers)
            .chain(self.excluded.iter().map(|(x, k)| (x, k)))
    }
    fn parts<'a>(&self, p: &Problem, a: &'a Answer) -> Result<(&'a [String], &'a [Point])> {
        use std::slice::from_ref;
        match (p.task, a) {
            (super::Goal::Determine, Answer::Determined { value, example })
                if p.finite.is_none() =>
            {
                Ok((from_ref(value), from_ref(example)))
            }
            (super::Goal::Image, Answer::Image { values, examples }) => Ok((values, examples)),
            _ => Err(UNKNOWN.into()),
        }
    }

    // Multiply the original generators by the supplied polynomials.
    // The result must be exactly the monic product, with no residual.
    pub(super) fn check(&self, p: &Problem, a: &Answer, left: &mut usize) -> Result<()> {
        if p.guarded_image() {
            let roots = self.preimages.as_ref().ok_or(MISSING)?;
            if roots.len() > 12 || self.quadratic.is_some() || !self.excluded.is_empty() {
                return Err(UNKNOWN.into());
            }
            let axis = coordinate_problem(p)?;
            let points = roots
                .iter()
                .map(|r| Point::from([(p.vars[0].clone(), r.clone())]))
                .collect::<Vec<_>>();
            self.verify_cover(&axis, roots, &points, left)?;
            if &filter_image(p, roots, left)? != a {
                return Err("invalid guarded image".into());
            }
            return Ok(());
        }
        let (values, examples) = self.parts(p, a)?;
        self.check_cover(p, values, examples, left)
    }

    pub(super) fn check_cover(
        &self,
        p: &Problem,
        values: &[String],
        examples: &[Point],
        left: &mut usize,
    ) -> Result<()> {
        if self.preimages.is_some() || p.guarded_image() {
            return Err(UNKNOWN.into());
        }
        self.verify_cover(p, values, examples, left)
    }

    fn verify_cover(
        &self,
        p: &Problem,
        values: &[String],
        examples: &[Point],
        left: &mut usize,
    ) -> Result<()> {
        let n = p.vars.len();
        let sys = generators(p)?;
        if self.quadratic.is_some() && values.len() != 1 {
            return Err(MISSING.into());
        }
        if values.len() != examples.len()
            || values.len() != self.powers.len()
            || self.positive_factor.len() > 13
            || values.len() + self.excluded.len() > 12
            || self.excluded.iter().any(|(_, k)| !(1..=12).contains(k))
            || self.powers.iter().any(|k| !(1..=12).contains(k))
            || self.powers.iter().sum::<usize>()
                + self.excluded.iter().map(|(_, k)| *k).sum::<usize>()
                + self.positive_factor.len().saturating_sub(1)
                > 12
            || self.multipliers.len() != sys.len()
        {
            return Err(LIMIT.into());
        }
        let mut sum = Poly::new();
        for (f, w) in sys.iter().zip(&self.multipliers) {
            if w.len() > 512
                || (!w.is_empty() && f.is_empty())
                || w.windows(2).any(|p| p[0].0 >= p[1].0)
            {
                return Err(LIMIT.into());
            }
            spend(left, w.len())?;
            for (shift, c) in w {
                if shift.len() != n + 1
                    || shift.iter().any(|&d| d > MAX_DEGREE)
                    || shift.iter().sum::<usize>() > MAX_DEGREE
                    || c == "0"
                {
                    return Err(LIMIT.into());
                }
                accumulate(&mut sum, f, shift, &number(c)?, left)?;
            }
        }
        let one = vec![0; n + 1];
        let t = super::coordinate(n + 1, n);
        let mut prod = Poly::new();
        if self.positive_factor.is_empty() {
            prod.insert(one.clone(), Q::one());
        } else {
            if self.positive_factor.len() < 2 || self.positive_factor.last().unwrap() != "1" {
                return Err("invalid positive factor".into());
            }
            spend(left, self.positive_factor.len())?;
            for (i, c) in self.positive_factor.iter().enumerate() {
                let q = number(c)?;
                if q < Q::zero()
                    || (i == 0 && q.is_zero())
                    || !q.is_zero() && !nonnegative_power(p, i)
                {
                    return Err("invalid positive coefficient".into());
                }
                let mut m = one.clone();
                m[n] = i;
                add(&mut prod, m, q)?;
            }
        }
        let mut last = None;
        for (value, x) in values.iter().zip(examples) {
            let root = number(value)?;
            if last.as_ref().is_some_and(|r| r >= &root) || x.len() != n {
                return Err(UNKNOWN.into());
            }
            if let Some(q) = &self.quadratic {
                q.verify(p, x, &root, left)?;
                continue;
            }
            let mut point = p
                .vars
                .iter()
                .map(|v| {
                    let q = number(x.get(v).ok_or(UNKNOWN)?)?;
                    if !fits_witness(p, &q, sys.iter(), left)? {
                        return Err(LIMIT.into());
                    }
                    Ok(Some(q))
                })
                .collect::<Result<Vec<_>>>()?;
            if !p.admits_optional(&point, left)? {
                return Err("invalid model witness".into());
            }
            point.push(Some(root.clone()));
            last = Some(root);
            for f in &sys {
                if specialize(f, &point, left)?.is_some() {
                    return Err("invalid image witness".into());
                }
            }
        }
        let mut last = None;
        let mut range = None;
        for (r, _) in &self.excluded {
            let x = number(r)?;
            if !p.excluded(&x) && range.is_none() {
                range = Some(p.range_filter(left)?);
            }
            if last.as_ref().is_some_and(|q| q >= &x)
                || !(p.excluded(&x) || range.as_ref().is_some_and(|reject| reject(&x)))
            {
                return Err("invalid excluded factor".into());
            }
            last = Some(x);
        }
        for (r, power) in self.factors(values) {
            let root = number(r)?;
            for _ in 0..*power {
                let old = std::mem::take(&mut prod);
                accumulate(&mut prod, &old, &t, &Q::one(), left)?;
                accumulate(&mut prod, &old, &one, &-&root, left)?;
            }
        }
        if sum != prod {
            return Err("invalid projection identity".into());
        }
        Ok(())
    }
}

macro_rules! ordered_field {
    () => {" {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] [LE K] [LT K] [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]"};
}
pub(super) const ORDERED: &str = ordered_field!();
pub(super) const FIELD: &str = concat!(
    ordered_field!(),
    " (squares : ∀ a : K, 0 ≤ a → ∃ z : K, z^2=a)"
);
pub(super) const HEADER: &str =
    "import Std\nset_option maxHeartbeats 16000000\nset_option maxRecDepth 8192\n";

fn render(poly: &Sparse, n: usize, scale: &Int) -> Result<String> {
    let mut s = String::from("0");
    for (m, c) in poly {
        if scale.is_one() {
            s += &format!(" + ({c} : K)");
        } else {
            s += &format!(" + ({} : K)", number(c)? * scale);
        }
        for (i, d) in m.iter().enumerate() {
            if *d != 0 {
                let x = if i == n { "t".into() } else { format!("v{i}") };
                s += &format!(" * {x} ^ {d}");
            }
        }
    }
    Ok(s)
}

impl Projection {
    pub(super) fn identity(
        &self,
        eq: &[String],
        n: usize,
        values: &[String],
        extra: &str,
    ) -> Result<String> {
        // Clear multiplier denominators once, before Lean expands the
        // identity. Keep the rational form if the common scale is too wide.
        let mut scale = Int::one();
        for (_, c) in self.multipliers.iter().flatten() {
            if c.contains('/') {
                scale = scale.lcm(number(c)?.denom());
                if scale.bits() > 1024 {
                    scale = Int::one();
                    break;
                }
            }
        }
        let sum = eq
            .iter()
            .zip(&self.multipliers)
            .map(|(f, w)| Ok(format!("({}) * ({f})", render(w, n, &scale)?)))
            .collect::<Result<Vec<_>>>()?
            .join(" + ");
        let mut product = format!("({scale} : K)");
        for (r, k) in self.factors(values) {
            product += &format!(" * (t - ({r} : K)) ^ {k}");
        }
        // Long multiplier sums can exhaust grind's default ring limit even
        // when the identity itself was cheap to discover.
        Ok(format!(
            "have ident : {product}{extra} = {sum} := by grind (ringSteps := 500000)"
        ))
    }

    pub(super) fn lean(&self, p: &Problem, a: &Answer) -> Result<String> {
        if self.preimages.is_some() {
            return Err("guarded image has no Lean export".into());
        }
        let (values, examples) = self.parts(p, a)?;
        let n = p.vars.len();
        let vars = (0..n)
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let query = p.target.as_ref().unwrap().0.lean();
        let mut eq = p.original.iter().map(|e| e.lean()).collect::<Vec<_>>();
        let facts = eq
            .iter()
            .map(|e| format!("{e} = 0"))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        if let Some(q) = &p.quotient {
            let r = values.first().ok_or(UNKNOWN)?;
            let scale = q.scale.lean();
            let graph = format!("(t * {scale} - {query})");
            eq.push(graph.clone());
            let identity = self.identity(&eq, n, values, "")?;
            let split = if eq.len() == 2 {
                String::new()
            } else {
                format!(
                    "rcases h with ⟨{}⟩",
                    (0..eq.len() - 1)
                        .map(|i| format!("h{i}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let given = q
                .source
                .iter()
                .map(|e| format!("{} = 0", e.lean()))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            let defined = q
                .guards
                .iter()
                .map(|e| format!("{} ≠ 0", e.lean()))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            let result = q.query.lean();
            let (setup, point) = if let Some(w) = &self.quadratic {
                w.lean(false)
            } else {
                (
                    String::new(),
                    p.vars
                        .iter()
                        .map(|name| format!("({}:K)", examples[0][name]))
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            };
            let mut params=" {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] [LE K] [LT K] [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]".to_owned();
            if self.quadratic.is_some() {
                params.push_str(" (squares : ∀ a : K, 0 ≤ a → ∃ z : K, z^2=a)");
            }
            let claim=format!("(∃ {vars} : K, {facts}) ∧ (∀ {vars} : K, ({facts}) → ({defined}) ∧ ({given}) ∧ {result} = ({r}:K)) ∧ (∀ {vars} : K, ({defined}) → ({given}) → ({facts}))");
            let proof = format!(
                "by
  constructor
  · {setup}refine ⟨{point}, ?_⟩
    grind
  constructor
  · intro {vars} h
    have graph : ∀ t : K, {graph} = 0 → t = ({r}:K) := by
      intro t ht
      {identity}
      {split}
      simp only [*] at ident
      grind
    have outside := graph (({r}:K) + 1)
    have ok : {defined} := by grind (ringSteps := 500000)
    have value := graph {result}
    grind (ringSteps := 500000)
  · intro {vars}
    grind (ringSteps := 500000)"
            );
            let theorem = p.theorem(&params, &claim, &proof);
            return Ok(format!("{HEADER}{theorem}\n#print axioms certified\n"));
        }
        eq.push(format!("(t - {query})"));
        let names = (0..eq.len())
            .map(|i| format!("h{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut extra = String::new();
        let guarded = !self.excluded.is_empty() || !self.positive_factor.is_empty();
        let mut positivity = String::new();
        if !self.positive_factor.is_empty() {
            positivity
                .push_str("  have ht : 0 ≤ t := by grind\n  have pos0 : 0 ≤ (1 : K) := by grind\n");
            let mut factor = "(1 : K)".to_string();
            for (i, c) in self.positive_factor.iter().rev().skip(1).enumerate() {
                factor = format!("(({c} : K) + t * {factor})");
                let op = if i + 2 == self.positive_factor.len() {
                    "<"
                } else {
                    "≤"
                };
                positivity+=&format!("  have mul{i} := Lean.Grind.OrderedRing.mul_nonneg ht pos{i}\n  have pos{} : 0 {op} {factor} := by grind\n", i+1);
            }
            extra = format!(" * {factor}");
        }
        let mut possible = values
            .iter()
            .map(|r| format!("t = ({r} : K)"))
            .collect::<Vec<_>>()
            .join(" ∨ ");
        if possible.is_empty() {
            possible = "False".into();
        }
        let guards = if !guarded {
            String::new()
        } else if !self.excluded.is_empty() {
            format!("({}) → ", p.order_claim())
        } else {
            format!("({}) → ", p.restrictions())
        };
        let mut claim = format!("(({facts} ∧ t - {query} = 0) → {guards}({possible}))");
        let algebraic_guards = self.quadratic.is_some() && !p.guards.is_empty();
        let mut attained = facts;
        if algebraic_guards {
            attained += &format!(" ∧ ({})", p.order_claim());
        }
        let mut proof = String::new();
        for (x, r) in examples.iter().zip(values) {
            let (setup, point) = if let Some(q) = &self.quadratic {
                q.lean(algebraic_guards)
            } else {
                (
                    String::new(),
                    p.vars
                        .iter()
                        .map(|name| format!("({} : K)", x[name]))
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            };
            claim = format!("(∃ {vars} : K, {attained} ∧ {query} = ({r} : K)) ∧ ({claim})");
            proof = format!("  constructor\n  · {setup}refine ⟨{point}, ?_⟩\n    grind\n{proof}");
        }
        let branch = if !guarded {
            String::new()
        } else {
            let cases = self
                .factors(values)
                .map(|(r, _)| format!("t = ({r} : K)"))
                .collect::<Vec<_>>()
                .join(" ∨ ");
            if positivity.is_empty() {
                format!("  have cases : {cases} := by grind\n  intro guard\n")
            } else {
                format!("  intro guard\n{positivity}  have cases : {cases} := by grind\n")
            }
        };
        let identity = self.identity(&eq, n, values, &extra)?;
        let proof = format!("by\n{proof}  {identity}\n  rintro ⟨{names}⟩\n  simp only [*] at ident\n{branch}  grind");
        let order = if !guarded && self.quadratic.is_none() {
            ""
        } else {
            " [LE K] [LT K] [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]"
        };
        let squares = if self.quadratic.is_some() {
            " (squares : ∀ a : K, 0 ≤ a → ∃ z : K, z^2 = a)"
        } else {
            ""
        };
        let params = format!(
            " {{K : Type}} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]{order}{squares} ({vars} t : K)"
        );
        let theorem = if algebraic_guards {
            p.theorem(&params, &claim, &proof)
        } else {
            p.guarded_theorem(a, &params, &claim, &proof)?
        };
        Ok(format!("{HEADER}{theorem}\n#print axioms certified\n"))
    }
}
