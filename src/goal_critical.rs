//! Exact extrema of a quotient of polynomials in one parameter. The real
//! roots of the derivative, the divisors and the conditions cut the line
//! into intervals on which the quotient is monotone. Its values at the cuts
//! decide, once its limits at the open ends are no better. A rational or
//! integer parameter excludes the cuts of the wrong kind.
use super::{
    feasible::charge,
    real::{
        at, derivative, difference, effort, longest, product, range, roots, shared, sign, trim,
        without, words, Real,
    },
    Int, Q,
};
use crate::{
    linear,
    questions::{primitive, Poly},
    Result,
};
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use std::cmp::Ordering;

const POLE: &str = "a divisor vanishes on the domain";
const UNBOUNDED: &str = "the objective is unbounded";
const OPEN: &str = "the bound is approached but not attained";
const IRRATIONAL: &str = "no rational point attains the bound";
const EMPTY: &str = "inconsistent conditions";

/// The numbers that the parameter may take.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Kind {
    #[default]
    Real,
    Rational,
    Integer,
}

impl Kind {
    fn holds(self, x: &Real) -> bool {
        match self {
            Self::Real => true,
            Self::Rational => x.exact().is_some(),
            Self::Integer => x.exact().is_some_and(Q::is_integer),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Rule {
    Positive,
    Nonnegative,
    Nonzero,
    Zero,
}

impl Rule {
    fn admits(self, sign: i8) -> bool {
        match self {
            Self::Positive => sign > 0,
            Self::Nonnegative => sign >= 0,
            Self::Nonzero => sign != 0,
            Self::Zero => sign == 0,
        }
    }
}

/// A quotient with integer coefficients and the conditions on its parameter.
/// No divisor may vanish under the conditions, whether or not it cancels.
#[derive(Clone, Debug, Default)]
pub(super) struct Quotient {
    pub num: Poly,
    pub den: Poly,
    pub divisors: Vec<Poly>,
    pub rules: Vec<(Poly, Rule)>,
    pub kind: Kind,
}

pub(super) struct Optimum {
    pub value: Real,
    pub at: Real,
}

// The cuts in increasing order, each with the polynomials that vanish
// there, and one rational point in every gap around them.
struct Cuts<'a> {
    polys: Vec<&'a [Int]>,
    cuts: Vec<(Real, u128)>,
    samples: Vec<Q>,
}

impl<'a> Cuts<'a> {
    fn new(polys: Vec<&'a [Int]>, left: &mut usize) -> Result<Self> {
        if polys.len() > 128 {
            return Err("condition limit".into());
        }
        let mut cuts: Vec<(Real, u128)> = vec![];
        for (i, p) in polys.iter().enumerate() {
            let mut k = 0;
            for mut x in roots(p, left)? {
                loop {
                    match cuts.get_mut(k) {
                        None => cuts.push((x, 1 << i)),
                        Some((y, mask)) => match x.compare(y, left)? {
                            Ordering::Greater => {
                                k += 1;
                                continue;
                            }
                            Ordering::Equal => *mask |= 1 << i,
                            Ordering::Less => cuts.insert(k, (x, 1 << i)),
                        },
                    }
                    k += 1;
                    break;
                }
            }
        }
        let mut samples = vec![];
        for k in 0..=cuts.len() {
            let (before, after) = cuts.split_at_mut(k);
            samples.push(match (before.last_mut(), after.first_mut()) {
                (Some((a, _)), Some((b, _))) => a.between(b, left)?,
                (Some((a, _)), None) => a.upper.floor() + Q::one(),
                (None, Some((b, _))) => b.lower.ceil() - Q::one(),
                (None, None) => Q::zero(),
            });
        }
        Ok(Self {
            polys,
            cuts,
            samples,
        })
    }

    // A polynomial without a root at a cut keeps its sign around it.
    fn sign(&self, poly: usize, gap: usize, cut: bool) -> i8 {
        if cut && self.cuts[gap].1 >> poly & 1 == 1 {
            return 0;
        }
        sign(self.polys[poly], &self.samples[gap])
    }

    // The conditions come first among the polynomials.
    fn admits(&self, rules: &[(Poly, Rule)], gap: usize, cut: bool) -> bool {
        let mut rules = rules.iter().enumerate();
        rules.all(|(i, (_, rule))| rule.admits(self.sign(i, gap, cut)))
    }

    // The first integer in a gap.
    fn integer(&mut self, gap: usize, left: &mut usize) -> Result<Option<Int>> {
        let next = match gap.checked_sub(1) {
            Some(k) => self.cuts[k].0.floor(left)? + 1,
            None => match self.cuts.first_mut() {
                Some((x, _)) => x.floor(left)? - 1,
                None => Int::zero(),
            },
        };
        let mut x = Real::from(Q::from_integer(next.clone()));
        let inside = match self.cuts.get_mut(gap) {
            Some((end, _)) => x.compare(end, left)?.is_lt(),
            None => true,
        };
        Ok(inside.then_some(next))
    }
}

impl Quotient {
    fn admits(&self, x: &Q) -> bool {
        let mut rules = self.rules.iter();
        let integer = self.kind == Kind::Integer;
        rules.all(|(p, rule)| rule.admits(sign(p, x))) && (!integer || x.is_integer())
    }

    // Whether a number of the right kind meets the conditions.
    fn inhabited(&self, left: &mut usize) -> Result<bool> {
        let polys = self.rules.iter().map(|(p, _)| p.as_slice()).collect();
        let mut line = Cuts::new(polys, left)?;
        for k in 0..=line.cuts.len() {
            if line.admits(&self.rules, k, false)
                && (self.kind != Kind::Integer || line.integer(k, left)?.is_some())
            {
                return Ok(true);
            }
        }
        let mut cuts = 0..line.cuts.len();
        Ok(cuts.any(|k| self.kind.holds(&line.cuts[k].0) && line.admits(&self.rules, k, true)))
    }

    fn at(&self, x: &Q) -> Q {
        at(&self.num, x) / at(&self.den, x)
    }

    // The least relation among the powers of the quotient modulo a
    // squarefree polynomial has each of its values at a root as a root.
    fn relation(&self, w: &Poly, left: &mut usize) -> Result<Poly> {
        let n = w.len() - 1;
        charge(left, n * n * n)?;
        let lead = Q::from_integer(w[n].clone());
        let length = |x: &Q| words(x.numer()) + words(x.denom());
        let longer = |a: &[Q]| a.iter().map(length).max().unwrap_or(1);
        // Products and reductions of long numbers cost more.
        let cost = |a: &[Q], b: &[Int]| {
            let long = longer(a).max(longest(b)).max(longest(w));
            2 * a.len() * (b.len() + n) * long * long / 4096
        };
        let times = |a: &[Q], b: &[Int]| -> Vec<Q> {
            let mut out = vec![Q::zero(); a.len() + b.len()];
            for (i, x) in a.iter().enumerate() {
                for (j, y) in b.iter().enumerate() {
                    out[i + j] += x * y;
                }
            }
            for i in (n..out.len()).rev() {
                let c = std::mem::take(&mut out[i]) / &lead;
                for (j, y) in w[..n].iter().enumerate() {
                    out[i - n + j] -= &c * y;
                }
            }
            out.resize(n, Q::zero());
            out
        };
        // Column k holds num^k * den^(n-k).
        let mut power = vec![Q::zero(); n];
        power[0] = Q::one();
        let mut columns = vec![power.clone()];
        for _ in 0..n {
            for c in &mut columns {
                charge(left, cost(c, &self.den))?;
                *c = times(c, &self.den);
            }
            charge(left, cost(&power, &self.num))?;
            power = times(&power, &self.num);
            columns.push(power.clone());
        }
        let long = columns.iter().map(|c| longer(c)).max().unwrap_or(1);
        charge(left, n * n * n * long * long / 4096)?;
        let rows = (0..n)
            .map(|i| columns.iter().map(|c| c[i].clone()).collect())
            .collect::<Vec<Vec<Q>>>();
        let kernel = linear::nullspace(&rows)?;
        let relation = kernel.basis.first().ok_or("missing relation")?;
        let scale = relation.iter().fold(Int::one(), |a, x| a.lcm(x.denom()));
        Ok(primitive(trim(
            relation.iter().map(|x| (x * &scale).to_integer()).collect(),
        )))
    }

    // The value at a point that is not a pole. Points with one polynomial
    // share their candidates.
    pub fn value(
        &self,
        x: &mut Real,
        known: &mut Vec<(Poly, Vec<Real>)>,
        left: &mut usize,
    ) -> Result<Real> {
        if let Some(x) = x.exact() {
            return Ok(self.at(x).into());
        }
        let k = match known.iter().position(|(p, _)| *p == x.poly) {
            Some(k) => k,
            None => {
                let w = without(x.poly.clone(), &self.den, left)?;
                let values = roots(&self.relation(&w, left)?, left)?;
                known.push((x.poly.clone(), values));
                known.len() - 1
            }
        };
        let values = &known[k].1;
        for v in values {
            if let Some(q) = v.exact() {
                let gap = difference(q.denom(), &self.num, q.numer(), &self.den);
                if gap.is_empty() || x.root_of(&gap, left)? {
                    return Ok(v.clone());
                }
            }
        }
        loop {
            charge(
                left,
                effort(&self.num, &x.lower) + effort(&self.den, &x.lower),
            )?;
            let (a, b) = range(&self.num, &x.lower, &x.upper);
            let (c, d) = range(&self.den, &x.lower, &x.upper);
            if c.is_positive() || d.is_negative() {
                let ends = [&a / &c, &a / &d, &b / &c, &b / &d];
                let (lo, hi) = (ends.iter().min().unwrap(), ends.iter().max().unwrap());
                let mut near = values
                    .iter()
                    .filter(|v| v.exact().is_none() && v.lower < *hi && *lo < v.upper);
                if let (Some(v), None) = (near.next(), near.next()) {
                    return Ok(v.clone());
                }
            }
            x.refine(left)?;
        }
    }

    fn reduced(&self, left: &mut usize) -> Result<Self> {
        let mut out = self.clone();
        if self.num.is_empty() {
            out.den = vec![Int::one()];
        } else {
            // Both lose the same primitive factor, which keeps the ratio.
            let g = shared(&self.num, &self.den, left)?;
            out.num = without(out.num, &g, left)?;
            out.den = without(out.den, &g, left)?;
        }
        Ok(out)
    }

    pub fn maximum(&self, left: &mut usize) -> Result<Optimum> {
        let mut p = self.clone();
        p.num = p.num.into_iter().map(|c| -c).collect();
        let best = p.minimum(left)?;
        Ok(Optimum {
            value: best.value.moved(&-Q::one(), &Q::zero()),
            at: best.at,
        })
    }

    pub fn minimum(&self, left: &mut usize) -> Result<Optimum> {
        // A divisor that is zero everywhere vanishes on every point.
        if self.divisors.iter().any(Vec::is_empty) {
            return Err(if self.inhabited(left)? { POLE } else { EMPTY }.into());
        }
        let f = self.reduced(left)?;
        let one = Int::one();
        // The sign of the derivative.
        let slope = difference(
            &one,
            &product(&derivative(&f.num), &f.den),
            &one,
            &product(&f.num, &derivative(&f.den)),
        );
        let conditions = self.rules.iter().map(|(p, _)| p.as_slice());
        let mut polys = conditions.collect::<Vec<_>>();
        let first = polys.len();
        polys.extend(self.divisors.iter().map(|p| p.as_slice()));
        let poles = polys.len();
        polys.push(&f.den);
        polys.push(&slope);
        let mut line = Cuts::new(polys, left)?;
        let n = line.cuts.len();
        let inside = |line: &Cuts, k: usize, cut: bool| line.admits(&self.rules, k, cut);
        // Values at admissible points, then limits that are not attained.
        // A limit at an admissible point of the wrong kind is marked.
        let mut found: Vec<(Real, Real)> = vec![];
        let mut limits: Vec<(Real, bool)> = vec![];
        let mut known = vec![];
        for k in 0..n {
            if self.kind.holds(&line.cuts[k].0) && inside(&line, k, true) {
                if line.cuts[k].1 >> first & ((1 << (poles - first)) - 1) != 0 {
                    return Err(POLE.into());
                }
                let mut x = line.cuts[k].0.clone();
                found.push((f.value(&mut x, &mut known, left)?, x));
            }
        }
        for k in 0..=n {
            if !inside(&line, k, false) {
                continue;
            }
            if self.kind == Kind::Integer {
                // The extreme integers in the gap.
                let Some(low) = line.integer(k, left)? else {
                    continue;
                };
                let mut ends = vec![low];
                if let Some((x, _)) = line.cuts.get_mut(k) {
                    let high = x.floor(left)?;
                    let whole = x.exact().is_some_and(Q::is_integer);
                    ends.push(high - Int::from(whole));
                }
                for x in ends {
                    let x = Q::from_integer(x);
                    found.push((f.at(&x).into(), x.into()));
                }
            } else if slope.is_empty() {
                let x = line.samples[k].clone();
                found.push((f.at(&x).into(), x.into()));
            }
            let rising = line.sign(poles + 1, k, false) > 0;
            for (end, right) in [
                (k.checked_sub(1), false),
                (Some(k).filter(|&k| k < n), true),
            ] {
                let Some(cut) = end else {
                    match f.limit() {
                        Some(x) => limits.push((x.into(), false)),
                        // A monotone quotient falls without bound on one side.
                        None if rising != right => return Err(UNBOUNDED.into()),
                        None => {}
                    }
                    continue;
                };
                let admitted = inside(&line, cut, true);
                if self.kind == Kind::Integer || admitted && self.kind.holds(&line.cuts[cut].0) {
                    continue;
                }
                if line.cuts[cut].1 >> poles & 1 == 1 {
                    if rising != right {
                        return Err(UNBOUNDED.into());
                    }
                } else {
                    let mut x = line.cuts[cut].0.clone();
                    limits.push((f.value(&mut x, &mut known, left)?, admitted));
                }
            }
        }
        // The least limit, which says why a better value is missing.
        let mut least: Option<(Real, bool)> = None;
        for (mut x, marked) in limits {
            match &mut least {
                Some((y, m)) => match x.compare(y, left)? {
                    Ordering::Less => least = Some((x, marked)),
                    Ordering::Equal => *m |= marked,
                    Ordering::Greater => {}
                },
                None => least = Some((x, marked)),
            }
        }
        let reason = |least: &Option<(Real, bool)>| match least {
            None => EMPTY,
            Some((_, true)) => IRRATIONAL,
            Some((_, false)) => OPEN,
        };
        let mut found = found.into_iter();
        let mut best = found.next().ok_or_else(|| reason(&least))?;
        for mut next in found {
            let order = next.0.compare(&mut best.0, left)?;
            // Among equal values prefer a rational point.
            if order.is_lt()
                || order.is_eq() && next.1.exact().is_some() && best.1.exact().is_none()
            {
                best = next;
            }
        }
        if let Some((x, _)) = &mut least {
            if x.compare(&mut best.0, left)?.is_lt() {
                return Err(reason(&least).into());
            }
        }
        Ok(Optimum {
            value: best.0,
            at: best.1,
        })
    }

    // A common finite limit at both infinities, if there is one.
    fn limit(&self) -> Option<Q> {
        let (n, d) = (self.num.len(), self.den.len());
        match n.cmp(&d) {
            Ordering::Less => Some(Q::zero()),
            Ordering::Equal => Some(Q::new(self.num[n - 1].clone(), self.den[d - 1].clone())),
            Ordering::Greater => None,
        }
    }

    /// Check a rational bound without its derivation: `value` is attained
    /// at the point, and the difference has one sign under the conditions.
    pub fn attains(&self, value: &Q, point: &Q, minimum: bool, left: &mut usize) -> Result<bool> {
        if !self.admits(point) || sign(&self.den, point) == 0 || self.at(point) != *value {
            return Ok(false);
        }
        let gap = difference(value.denom(), &self.num, value.numer(), &self.den);
        let conditions = self.rules.iter().map(|(p, _)| p.as_slice());
        let mut polys = conditions.collect::<Vec<_>>();
        let first = polys.len();
        polys.extend([&*gap, &*self.den]);
        polys.extend(self.divisors.iter().map(|p| p.as_slice()));
        let count = polys.len();
        let mut line = Cuts::new(polys, left)?;
        let good = |line: &Cuts, k: usize, cut: bool| {
            let s = line.sign(first, k, cut) * line.sign(first + 1, k, cut);
            (if minimum { s >= 0 } else { s <= 0 })
                && (first + 1..count).all(|i| line.sign(i, k, cut) != 0)
        };
        for k in 0..=line.cuts.len() {
            if line.admits(&self.rules, k, false)
                && !good(&line, k, false)
                && (self.kind != Kind::Integer || line.integer(k, left)?.is_some())
            {
                return Ok(false);
            }
        }
        Ok((0..line.cuts.len()).all(|k| {
            let whole = self.kind.holds(&line.cuts[k].0);
            !whole || !line.admits(&self.rules, k, true) || good(&line, k, true)
        }))
    }
}
