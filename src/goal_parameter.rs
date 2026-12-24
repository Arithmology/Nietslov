//! Reduce an extremum to one free parameter. Each equation that is linear
//! in a coordinate gives that coordinate as a quotient of polynomials in
//! the others. The extremum over the last one is then found exactly.
use super::{
    critical::{Kind, Optimum, Quotient, Rule},
    feasible::charge,
    real::{shared, without, Real},
    sparse::{self, Sparse},
    Answer, Expr, Goal, Int, Problem, Test, Q,
};
use crate::{
    goal::{AlgebraicNumber, BoundIdentity},
    questions::Poly,
    Result,
};
use num_integer::Integer;
use num_traits::{One, Zero};

#[path = "goal_critical_lean.rs"]
mod lean;

const INVALID: &str = "invalid turning point";
const WIDE: &str = "a rational coordinate is a fraction of higher degree in the free one";
const DEGREE: usize = 64;
const TERMS: usize = 512;

/// The objective and every coordinate as quotients in the parameter,
/// which is itself one of the coordinates.
pub(in crate::goal) struct Parameter {
    axis: usize,
    objective: Quotient,
    coordinates: Vec<Quotient>,
    steps: Vec<Step>,
}

/// One elimination: the equation a*x + b = 0 of the given original row
/// gives the coordinate x as -b/a in the coordinates that remain.
struct Step {
    axis: usize,
    a: Sparse,
    b: Sparse,
    origin: usize,
}

/// A quotient of polynomials. No divisor may vanish on the domain, whether
/// or not it cancels.
#[derive(Clone)]
pub(in crate::goal) struct Objective {
    num: Sparse,
    den: Sparse,
    divisors: Vec<Sparse>,
    expr: Expr,
}

impl Objective {
    pub(super) fn new(e: &Expr, n: usize) -> Result<Self> {
        let compile = |e: &Expr| {
            let (terms, den) = e.compile(n)?;
            Ok(sparse::fraction(&terms, &den))
        };
        let mut divisors = vec![];
        let (num, den) = e.fraction(&mut divisors)?;
        Ok(Self {
            num: compile(&num)?,
            den: compile(&den)?,
            divisors: divisors.iter().map(compile).collect::<Result<_>>()?,
            expr: e.clone(),
        })
    }
}

struct Elimination {
    rows: Vec<Sparse>,
    origins: Vec<usize>,
    steps: Vec<Step>,
    rules: Vec<(Sparse, Rule)>,
    objective: Objective,
    coordinates: Vec<(Sparse, Sparse)>,
    integer: bool,
}

// Put -b/a for a coordinate in a quotient. None if it grows too long.
fn exchange(
    f: &mut (Sparse, Sparse),
    axis: usize,
    a: &Sparse,
    b: &Sparse,
    left: &mut usize,
) -> Result<Option<()>> {
    let num = sparse::replace(&f.0, axis, a, b, left)?;
    let den = sparse::replace(&f.1, axis, a, b, left)?;
    let (Some((mut num, i)), Some((mut den, j))) = (num, den) else {
        return Ok(None);
    };
    for _ in i..j {
        num = sparse::times(&num, a, left)?;
    }
    for _ in j..i {
        den = sparse::times(&den, a, left)?;
    }
    *f = (num, den);
    Ok(Some(()))
}

// Coefficients in one coordinate, with a positive common denominator.
fn dense(p: &Sparse, axis: usize) -> (Poly, Int) {
    let den = p.values().fold(Int::one(), |a, c| a.lcm(c.denom()));
    let degree = p.keys().map(|m| m[axis]).max();
    let mut out = vec![Int::zero(); degree.map_or(0, |k| k + 1)];
    for (m, c) in p {
        out[m[axis]] = (c * &den).to_integer();
    }
    (out, den)
}

fn quotient((num, den): &(Sparse, Sparse), axis: usize) -> Quotient {
    let ((mut num, s), (mut den, t)) = (dense(num, axis), dense(den, axis));
    for x in &mut num {
        *x *= &t;
    }
    for x in &mut den {
        *x *= &s;
    }
    Quotient {
        num,
        den,
        ..Default::default()
    }
}

impl Elimination {
    fn used(&self) -> u64 {
        let rules = self.rules.iter().map(|(p, _)| p);
        let objective = [&self.objective.num, &self.objective.den];
        sparse::occurs(
            (self
                .rows
                .iter()
                .chain(rules)
                .chain(&self.objective.divisors))
            .chain(objective)
            .flat_map(|p| p.keys()),
        )
    }

    // An equation a*x + b = 0. Prefer a constant a. Otherwise a and b must
    // not vanish together, or x would be free there.
    fn choose(&self, left: &mut usize) -> Result<Option<(usize, usize, Sparse, Sparse)>> {
        let mut found = None;
        for (i, p) in self.rows.iter().enumerate() {
            charge(left, p.len())?;
            let mask = sparse::occurs(p.keys());
            for axis in (0..self.coordinates.len()).filter(|k| mask >> k & 1 == 1) {
                let mut parts = sparse::powers(p, axis);
                if parts.len() > 2 || parts.keys().any(|k| *k > 1) {
                    continue;
                }
                let a = parts.remove(&1).unwrap();
                let mut b = parts.remove(&0).unwrap_or_default();
                let (u, v) = (sparse::occurs(a.keys()), sparse::occurs(b.keys()));
                if u == 0 {
                    let c = a.values().next().unwrap();
                    for x in b.values_mut() {
                        *x /= c;
                    }
                    if !self.integer || b.values().all(Q::is_integer) {
                        let one = sparse::constant(self.coordinates.len(), Q::one());
                        return Ok(Some((i, axis, one, b)));
                    }
                } else if found.is_none() && !self.integer && (u | v).count_ones() == 1 {
                    let k = u.trailing_zeros() as usize;
                    if shared(&dense(&a, k).0, &dense(&b, k).0, left)?.len() == 1 {
                        found = Some((i, axis, a, b));
                    }
                }
            }
        }
        Ok(found)
    }

    fn eliminate(
        &mut self,
        (row, axis, a, b): (usize, usize, Sparse, Sparse),
        left: &mut usize,
    ) -> Result<Option<()>> {
        self.rows.remove(row);
        let origin = self.origins.remove(row);
        self.steps.push(Step {
            axis,
            a: a.clone(),
            b: b.clone(),
            origin,
        });
        let variable = sparse::occurs(a.keys()) != 0;
        for p in self.rows.iter_mut().chain(&mut self.objective.divisors) {
            let Some((q, _)) = sparse::replace(p, axis, &a, &b, left)? else {
                return Ok(None);
            };
            *p = q;
        }
        let mut kept = self
            .rows
            .iter()
            .map(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .into_iter();
        self.origins.retain(|_| kept.next() == Some(true));
        self.rows.retain(|p| !p.is_empty());
        for (p, _) in &mut self.rules {
            let Some((q, k)) = sparse::replace(p, axis, &a, &b, left)? else {
                return Ok(None);
            };
            // Multiply by an even power of a to keep the sign.
            *p = if variable && k % 2 == 1 {
                sparse::times(&q, &a, left)?
            } else {
                q
            };
        }
        if variable {
            self.rules.push((a.clone(), Rule::Nonzero));
        }
        let Objective { num, den, .. } = &mut self.objective;
        let mut f = (std::mem::take(num), std::mem::take(den));
        let done = exchange(&mut f, axis, &a, &b, left)?;
        (*num, *den) = f;
        if done.is_none() {
            return Ok(None);
        }
        for f in &mut self.coordinates {
            if exchange(f, axis, &a, &b, left)?.is_none() {
                return Ok(None);
            }
        }
        let small =
            |p: &Sparse| p.len() <= TERMS && p.keys().all(|m| m.iter().sum::<usize>() <= DEGREE);
        Ok(((self.rows.iter())
            .chain(self.rules.iter().map(|(p, _)| p))
            .chain(&self.objective.divisors)
            .chain([&self.objective.num, &self.objective.den])
            .chain(self.coordinates.iter().flat_map(|(p, q)| [p, q]))
            .all(small))
        .then_some(()))
    }
}

impl Parameter {
    /// None if the equations leave more than one coordinate free.
    pub(super) fn new(p: &Problem, objective: Objective, left: &mut usize) -> Result<Option<Self>> {
        let n = p.vars.len();
        if n == 0 || n > 16 {
            return Ok(None);
        }
        let integer = p.axes(false).0.iter().all(|(integer, _)| *integer);
        let mut rules = vec![];
        for g in &p.guards {
            let rule = match g.test {
                Test::Positive => Rule::Positive,
                Test::Nonnegative => Rule::Nonnegative,
                Test::Nonzero => Rule::Nonzero,
                Test::Integer if integer && matches!(g.expr, Expr::Variable(_)) => continue,
                Test::Integer => return Ok(None),
            };
            rules.push((sparse::read(&g.terms), rule));
        }
        let rows = p.rows.iter().map(|(p, _)| sparse::read(p)).enumerate();
        let (origins, rows) = rows.filter(|(_, p)| !p.is_empty()).unzip();
        let axis = |i: usize| Sparse::from([(crate::goal::coordinate(n, i), Q::one())]);
        let one = || sparse::constant(n, Q::one());
        let mut e = Elimination {
            rows,
            origins,
            steps: vec![],
            rules,
            objective,
            coordinates: (0..n).map(|i| (axis(i), one())).collect(),
            integer,
        };
        while e.used().count_ones() > 1 {
            let Some(next) = e.choose(left)? else {
                return Ok(None);
            };
            if e.eliminate(next, left)?.is_none() {
                return Ok(None);
            }
        }
        // A coordinate outside every condition can be anything.
        let axis = match e.used() {
            0 => 0,
            mask => mask.trailing_zeros() as usize,
        };
        for (num, den) in &mut e.coordinates {
            for p in [num, den] {
                p.retain(|m, _| m.iter().enumerate().all(|(i, k)| i == axis || *k == 0));
            }
        }
        // A rational parameter makes every coordinate rational, and a
        // fraction of degree one is rational exactly at rational numbers.
        // Other fractions of higher degree leave sets this cannot handle.
        let mut kind = if integer { Kind::Integer } else { Kind::Real };
        let mut wide = false;
        for (i, f) in e.coordinates.iter().enumerate() {
            if integer || p.rational >> i & 1 == 0 {
                continue;
            }
            let Quotient { num, den, .. } = quotient(f, axis);
            let g = shared(&num, &den, left)?;
            let (num, den) = (without(num, &g, left)?, without(den, &g, left)?);
            match num.len().max(den.len()) {
                0 | 1 => {}
                2 => kind = Kind::Rational,
                _ => wide = true,
            }
        }
        if wide && kind != Kind::Rational {
            return Err(WIDE.into());
        }
        let mut f = quotient(&(e.objective.num, e.objective.den), axis);
        f.kind = kind;
        f.divisors = (e.objective.divisors.iter())
            .map(|p| dense(p, axis).0)
            .collect();
        f.rules = (e.rules.iter())
            .map(|(p, rule)| (dense(p, axis).0, *rule))
            .chain(e.rows.iter().map(|p| (dense(p, axis).0, Rule::Zero)))
            .collect();
        Ok(Some(Self {
            axis,
            objective: f,
            coordinates: e.coordinates.iter().map(|f| quotient(f, axis)).collect(),
            steps: e.steps,
        }))
    }

    fn example(&self, at: &Real, left: &mut usize) -> Result<Vec<Real>> {
        (self.coordinates.iter())
            .map(|f| f.value(&mut at.clone(), &mut vec![], left))
            .collect()
    }

    pub(super) fn answer(&self, p: &Problem, left: &mut usize) -> Result<Answer> {
        let Optimum { value, at } = if p.task == Goal::Minimum {
            self.objective.minimum(left)?
        } else {
            self.objective.maximum(left)?
        };
        let example = self.example(&at, left)?;
        if let (Some(value), Some(xs)) = (
            value.exact(),
            example.iter().map(Real::exact).collect::<Option<Vec<_>>>(),
        ) {
            let texts = xs.iter().map(ToString::to_string);
            let a = Answer::Extremum {
                value: value.to_string(),
                example: p.vars.iter().cloned().zip(texts).collect(),
                weights: vec![],
                identity: Some(BoundIdentity::Critical),
            };
            self.check(p, &a, left)?;
            return Ok(a);
        }
        let mut number = |x: Real| -> Result<AlgebraicNumber> {
            let x = x.narrow(left)?;
            Ok(AlgebraicNumber {
                closed: x.text(),
                polynomial: x.poly.iter().map(ToString::to_string).collect(),
                lower: x.lower.to_string(),
                upper: x.upper.to_string(),
            })
        };
        Ok(Answer::AlgebraicExtremum {
            value: number(value)?,
            example: (p.vars.iter().cloned().zip(example))
                .map(|(key, x)| Ok((key, number(x)?)))
                .collect::<Result<_>>()?,
        })
    }

    /// A rational answer needs one sign of the difference from its value.
    /// Any other is derived again.
    pub(super) fn check(&self, p: &Problem, a: &Answer, left: &mut usize) -> Result<()> {
        let valid = match a {
            Answer::Extremum {
                value,
                example,
                weights,
                identity: Some(BoundIdentity::Critical),
            } => {
                let read = |s: &String| s.parse::<Q>().map_err(|_| INVALID);
                let xs = (p.vars.iter())
                    .map(|key| read(example.get(key).ok_or(INVALID)?))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let (value, at) = (read(value)?, &xs[self.axis]);
                example.len() == xs.len()
                    && weights.is_empty()
                    && p.satisfies(&xs)
                    && p.admissible(&xs, left)?
                    && (self.objective).attains(&value, at, p.task == Goal::Minimum, left)?
            }
            Answer::AlgebraicExtremum { .. } => self.answer(p, left)? == *a,
            _ => false,
        };
        valid.then_some(()).ok_or_else(|| INVALID.into())
    }
}

impl Problem {
    /// The objective in one coordinate, if the equations leave no more free.
    pub(super) fn parameter(&self, left: &mut usize) -> Result<Option<Parameter>> {
        let objective = match (&self.objective, &self.target) {
            (Some(objective), _) => objective.as_ref().clone(),
            (None, Some((expr, terms, den))) => Objective {
                num: sparse::fraction(terms, den),
                den: sparse::constant(self.vars.len(), Q::one()),
                divisors: vec![],
                expr: expr.clone(),
            },
            (None, None) => return Ok(None),
        };
        Parameter::new(self, objective, left)
    }
}
