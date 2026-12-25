//! Decide or count the integer points of a polynomial system. Completed
//! squares, sums and factors bound the coordinates where they can. Without
//! a finite range, a modulus can still exclude every point, and a search in
//! growing shells can still find one. Arithmetic on numbers of more than a
//! few hundred digits is charged by their length.
use super::{
    feasible::charge,
    real::roots,
    sparse::{self, Sparse},
    Answer, Expr, Goal, Int, Problem, Terms, Test, Q,
};
use crate::{
    goal::{
        coordinate,
        finite::{Domain, NO_BOUND},
        CompositionPlan,
    },
    Result,
};
use num_integer::{Integer, Roots};
use num_traits::{One, Signed, ToPrimitive, Zero};

const EXHAUSTED: &str = "budget exhausted";
const INVALID: &str = "invalid integer proof";
const MODULI: u64 = 1 << 14;
/// The work of the first attempt at each way to decide a system.
const SHARE: usize = 1 << 10;
/// Residue classes to try in a round, relative to its share of work.
const CLASSES: usize = 8;
/// Longer ends of a range are treated as absent, which only widens it.
const BITS: u64 = 1 << 14;

#[path = "goal_integer_lean.rs"]
mod lean;

/// Conditions on integer coordinates, with integer coefficients.
struct System {
    n: usize,
    /// Each is zero.
    zero: Vec<Terms>,
    /// Each is at least zero.
    least: Vec<Terms>,
    /// None is zero.
    nonzero: Vec<Terms>,
    /// Each is a multiple of the integer.
    multiple: Vec<(Terms, Int)>,
}

enum Verdict {
    Point(Vec<Int>),
    Bounded,
    Modulus(u64),
}

// Lower and upper end. An absent end is infinite.
type Span = (Option<Int>, Option<Int>);

#[derive(Clone, Debug, Default, PartialEq)]
struct Range(Option<Int>, Option<Int>);

impl Range {
    fn none() -> Self {
        Self(Some(Int::one()), Some(Int::zero()))
    }

    // Whether the other range removed anything.
    fn meet(&mut self, other: Self) -> bool {
        let up = |x: &Int| self.0.as_ref().is_none_or(|a| x > a);
        let first = other.0.filter(up);
        let down = |x: &Int| self.1.as_ref().is_none_or(|b| x < b);
        let last = other.1.filter(down);
        let changed = first.is_some() || last.is_some();
        self.0 = first.or(self.0.take());
        self.1 = last.or(self.1.take());
        changed
    }

    fn size(&self) -> Option<Int> {
        Some(self.1.as_ref()? - self.0.as_ref()?)
    }

    // The distance to the further end.
    fn reach(&self, x: &Int) -> Option<Int> {
        Some((x - self.0.as_ref()?).max(self.1.as_ref()? - x))
    }

    fn empty(&self) -> bool {
        self.size().is_some_and(|n| n.is_negative())
    }

    fn contains(&self, x: &Int) -> bool {
        self.0.as_ref().is_none_or(|a| a <= x) && self.1.as_ref().is_none_or(|b| x <= b)
    }

    // The least and greatest value of the power.
    fn power(&self, k: usize) -> Span {
        let short = |x: &&Int| x.bits().saturating_mul(k as u64) <= BITS;
        let raise = |x: &Option<Int>| x.as_ref().filter(short).map(|x| x.pow(k as u32));
        let [a, b] = [&self.0, &self.1].map(raise);
        if k % 2 == 1 {
            return (a, b);
        }
        let high = a.as_ref().zip(b.as_ref()).map(|(a, b)| a.max(b).clone());
        let low = if self.contains(&Int::zero()) {
            Int::zero()
        } else {
            // The end nearer to zero is present, unless it is too long.
            let low = [a, b].into_iter().flatten().min();
            low.unwrap_or_else(Int::zero)
        };
        (Some(low), high)
    }
}

// The work of a product of this many bits, nothing below 512 words.
fn long(bits: u64) -> usize {
    let words = (bits / 64) as usize;
    words.saturating_mul(words) >> 18
}

// A monomial at a point, except for one coordinate. The work is charged
// before the powers are formed.
fn monomial_at(
    (m, c): (&Vec<usize>, &Int),
    x: &[Int],
    skip: Option<usize>,
    left: &mut usize,
) -> Result<Int> {
    let factors = || {
        let all = m.iter().zip(x).enumerate();
        all.filter(|(j, (k, _))| **k != 0 && Some(*j) != skip)
    };
    let bits = factors().fold(c.bits(), |b, (_, (k, x))| {
        b.saturating_add((*k as u64).saturating_mul(x.bits()))
    });
    charge(left, long(bits))?;
    Ok(factors().fold(c.clone(), |v, (_, (k, x))| v * x.pow(*k as u32)))
}

fn evaluate(p: &Terms, x: &[Int], left: &mut usize) -> Result<Int> {
    let mut sum = Int::zero();
    for (m, c) in p {
        sum += monomial_at((m, c), x, None, left)?;
    }
    Ok(sum)
}

fn mask(p: &Terms) -> u64 {
    sparse::occurs(p.iter().map(|(m, _)| m))
}

fn degree(p: &Terms) -> usize {
    p.iter().map(|(m, _)| m.iter().sum()).max().unwrap_or(0)
}

fn minus(p: &Terms) -> Terms {
    p.iter().map(|(m, c)| (m.clone(), -c)).collect()
}

// The least value of a quadratic over all real values of the other
// coordinates, as a polynomial in one.
fn shadow(q: Sparse, axis: usize, left: &mut usize) -> Result<Option<[Q; 3]>> {
    completed(q, axis, left, |_, _, _| {})
}

// The same, reporting each completed square c*(y + l/(2c))^2 by the
// coordinate y, its coefficient c and the polynomial l.
fn completed(
    mut q: Sparse,
    axis: usize,
    left: &mut usize,
    mut record: impl FnMut(usize, &Q, &Sparse),
) -> Result<Option<[Q; 3]>> {
    if q.keys().any(|m| m.iter().sum::<usize>() > 2) {
        return Ok(None);
    }
    let others = sparse::occurs(q.keys()) & !(1 << axis);
    for i in (0..64).filter(|i| others >> i & 1 == 1) {
        let mut parts = sparse::powers(&q, i);
        q = parts.remove(&0).unwrap_or_default();
        let line = parts.remove(&1).unwrap_or_default();
        let Some(square) = parts.remove(&2) else {
            if line.is_empty() {
                continue;
            }
            return Ok(None);
        };
        let Some(c) = square.into_values().next().filter(Q::is_positive) else {
            return Ok(None);
        };
        // c*y^2 + l*y = c*(y + l/(2c))^2 - l^2/(4c).
        record(i, &c, &line);
        let mut rest = sparse::times(&line, &line, left)?;
        for x in rest.values_mut() {
            *x /= &c * Int::from(-4);
        }
        sparse::add(&mut q, rest);
    }
    let mut out = [Q::zero(), Q::zero(), Q::zero()];
    for (m, c) in q {
        out[m[axis]] = c;
    }
    Ok(Some(out))
}

// Integers with a*x^2 + b*x + c <= 0, or None without a restriction.
fn quadratic([c, b, a]: [Q; 3]) -> Option<Range> {
    let den = a.denom().lcm(b.denom()).lcm(c.denom());
    let [a, b, c] = [a, b, c].map(|x| (x * &den).to_integer());
    if a.is_negative() {
        return None;
    }
    if a.is_zero() {
        return if b.is_positive() {
            Some(Range(None, Some((-c).div_floor(&b))))
        } else if b.is_negative() {
            Some(Range(Some((-c).div_ceil(&b)), None))
        } else {
            c.is_positive().then(Range::none)
        };
    }
    let square = &b * &b - Int::from(4) * &a * c;
    if square.is_negative() {
        return Some(Range::none());
    }
    let (root, two) = (Roots::sqrt(&square), Int::from(2) * a);
    Some(Range(
        Some((-&b - &root).div_ceil(&two)),
        Some((root - b).div_floor(&two)),
    ))
}

// The greatest integer that a polynomial with positive leading coefficient
// does not exclude from p <= 0. Beyond it, p and all its derivatives are
// nonnegative and p is positive, and that holds for every greater number
// once it holds for one. The steps double from the root of the last
// derivative, so the work grows with the answer.
fn last(p: &[Int], left: &mut usize) -> Result<Int> {
    let n = p.len() - 1;
    let top = &p[n];
    if n == 1 {
        return Ok((-&p[0]).div_floor(top));
    }
    let words = |x: &Int| 1 + x.bits() as usize / 64;
    let longest = p.iter().map(words).max().unwrap_or(1);
    let clear = |x: &Int, left: &mut usize| -> Result<bool> {
        // A Taylor shift of n*n/2 products.
        let size = longest.saturating_add(n.saturating_mul(words(x)));
        charge(
            left,
            (n * n).saturating_mul(size).saturating_mul(words(x)) >> 16,
        )?;
        let mut q = p.to_vec();
        for i in 0..q.len() {
            for j in (i..q.len() - 1).rev() {
                let next = &q[j + 1] * x;
                q[j] += next;
            }
        }
        Ok(q[0].is_positive() && q.iter().all(|c| !c.is_negative()))
    };
    // Below that root the coefficient of the last derivative is negative.
    let mut low = (-&p[n - 1]).div_ceil(&(Int::from(n) * top)) - 1;
    let mut step = Int::one();
    let mut high = loop {
        let next = &low + &step;
        if clear(&next, left)? {
            break next;
        }
        low = next;
        step *= 2;
    };
    while &high - &low > Int::one() {
        let mid: Int = (&high + &low).div_floor(&Int::from(2));
        if clear(&mid, left)? {
            high = mid;
        } else {
            low = mid;
        }
    }
    Ok(low)
}

fn product((a, b): &Span, (c, d): &Span) -> Span {
    let sign = |x: &Option<Int>, end: i8| {
        x.as_ref()
            .map_or(end, |x| x.signum().to_i8().unwrap_or_default())
    };
    let (mut below, mut above) = (false, false);
    let mut values = vec![];
    for (u, s) in [(a, -1), (b, 1)] {
        for (v, t) in [(c, -1), (d, 1)] {
            match (u, v, sign(u, s) * sign(v, t)) {
                (Some(u), Some(v), _) => values.push(u * v),
                (_, _, -1) => below = true,
                (_, _, 1) => above = true,
                _ => values.push(Int::zero()),
            }
        }
    }
    let low = values.iter().min().filter(|_| !below).cloned();
    (low, values.into_iter().max().filter(|_| !above))
}

fn monomial((m, c): &(Vec<usize>, Int), ranges: &[Range]) -> Span {
    let short = |x: Option<Int>| x.filter(|x| x.bits() <= BITS);
    let factors = m.iter().zip(ranges).filter(|(k, _)| **k != 0);
    factors.fold((Some(c.clone()), Some(c.clone())), |s, (k, r)| {
        let (a, b) = product(&s, &r.power(*k));
        (short(a), short(b))
    })
}

// Bounds on x from p(x) + rest <= 0, given the least value of the rest.
fn propagate(p: &Terms, axis: usize, ranges: &[Range], left: &mut usize) -> Result<Option<Range>> {
    let mut own = vec![Int::zero()];
    for term @ (m, c) in p {
        let k = m[axis];
        if m.iter().sum::<usize>() == k {
            if own.len() <= k {
                own.resize(k + 1, Int::zero());
            }
            own[k] += c;
        } else {
            let Some(low) = monomial(term, ranges).0 else {
                return Ok(None);
            };
            own[0] += low;
        }
    }
    let k = own.len() - 1;
    if k == 0 {
        return Ok(own[0].is_positive().then(Range::none));
    }
    let mut out = Range::default();
    if own[k].is_positive() {
        out.1 = Some(last(&own, left)?);
    }
    for c in own.iter_mut().skip(1).step_by(2) {
        *c = -&*c;
    }
    if own[k].is_positive() {
        out.0 = Some(-last(&own, left)?);
    }
    Ok((out != Range::default()).then_some(out))
}

type Points = (usize, usize, Vec<(Int, Int)>);

// A quadratic curve in the coordinates i and j on which the product of the
// forms u and v in [x, y, 1] is total / scale. Each form is reduced by its
// content, and scale is the product of the contents.
struct Split {
    i: usize,
    j: usize,
    u: [Int; 3],
    v: [Int; 3],
    scale: Int,
    total: Int,
}

impl Split {
    // The product of the forms, unless the curve has no integer point.
    fn n(&self) -> Option<Int> {
        let (q, r) = self.total.div_rem(&self.scale);
        r.is_zero().then_some(q)
    }
}

fn split(p: &Terms) -> Option<Split> {
    let mask = mask(p);
    if degree(p) != 2 || mask.count_ones() != 2 {
        return None;
    }
    let i = mask.trailing_zeros() as usize;
    let j = (mask & (mask - 1)).trailing_zeros() as usize;
    let coefficient = |k: usize, l: usize| {
        let term = p.iter().find(|(m, _)| m[i] == k && m[j] == l);
        term.map_or_else(Int::zero, |(_, c)| c.clone())
    };
    let (a, b, c) = (coefficient(2, 0), coefficient(1, 1), coefficient(0, 2));
    let (d, e, f) = (coefficient(1, 0), coefficient(0, 1), coefficient(0, 0));
    let four = Int::from(4);
    let square = &b * &b - &four * &a * &c;
    if !square.is_positive() {
        return None;
    }
    let s = Roots::sqrt(&square);
    if &s * &s != square {
        return None;
    }
    // Two forms [x, y, 1] whose product is n on the curve.
    let split = |a: &Int, d: &Int, e: &Int| {
        let shift = &b * d - Int::from(2) * a * e;
        let line = [Int::from(2) * a * &s, &b * &s, d * &s];
        (
            [line[0].clone(), &line[1] - &square, &line[2] - &shift],
            [line[0].clone(), &line[1] + &square, &line[2] + &shift],
            &square * (d * d - &four * a * &f) - &shift * &shift,
        )
    };
    let (mut u, mut v, n) = if !a.is_zero() {
        split(&a, &d, &e)
    } else if !c.is_zero() {
        let (mut u, mut v, n) = split(&c, &e, &d);
        u.swap(0, 1);
        v.swap(0, 1);
        (u, v, n)
    } else {
        (
            [b.clone(), Int::zero(), e.clone()],
            [Int::zero(), b.clone(), d.clone()],
            &d * &e - &b * &f,
        )
    };
    if n.is_zero() {
        return None;
    }
    let mut scale = Int::one();
    for line in [&mut u, &mut v] {
        let g = line.iter().fold(Int::zero(), |a, b| a.gcd(b));
        for x in line.iter_mut() {
            *x /= &g;
        }
        scale *= g;
    }
    let total = n;
    Some(Split {
        i,
        j,
        u,
        v,
        scale,
        total,
    })
}

// Every integer point of a quadratic curve that splits into two lines and
// a nonzero constant. Each divisor of the constant gives one.
fn factors(p: &Terms, left: &mut usize) -> Result<Option<Points>> {
    let Some(split) = split(p) else {
        return Ok(None);
    };
    let Some(n) = split.n() else {
        return Ok(Some((split.i, split.j, vec![])));
    };
    let Split { i, j, u, v, .. } = split;
    // Trial division stops at the square root of the unfactored part. Each
    // divisor is charged before it is formed.
    charge(left, 2)?;
    let mut divisors = vec![Int::one()];
    let mut rest = n.abs();
    let mut q = Int::from(2);
    while !rest.is_one() {
        charge(left, 1)?;
        if &q * &q > rest {
            q = rest.clone();
        }
        let mut power = Int::one();
        let known = divisors.len();
        while rest.is_multiple_of(&q) {
            rest /= &q;
            power *= &q;
            charge(left, 2 * known)?;
            for k in 0..known {
                divisors.push(&divisors[k] * &power);
            }
        }
        q += if q == Int::from(2) { 1 } else { 2 };
    }
    let det = &u[0] * &v[1] - &u[1] * &v[0];
    let mut points = vec![];
    for x in divisors {
        for x in [x.clone(), -x] {
            let (r, t) = (&x - &u[2], &n / &x - &v[2]);
            let (x, a) = (&r * &v[1] - &t * &u[1]).div_rem(&det);
            let (y, b) = (&u[0] * &t - &v[0] * &r).div_rem(&det);
            if a.is_zero() && b.is_zero() {
                points.push((x, y));
            }
        }
    }
    points.sort_by_key(|(x, y)| (x.abs() + y.abs(), x.clone(), y.clone()));
    Ok(Some((i, j, points)))
}

// Integer roots of a nonzero polynomial.
fn integer_roots(p: &[Int], left: &mut usize) -> Result<Vec<Int>> {
    let low = p.iter().position(|c| !c.is_zero()).unwrap_or(0);
    let top = p.iter().rposition(|c| !c.is_zero()).unwrap_or(0);
    let mut out = vec![];
    if low > 0 {
        out.push(Int::zero());
    }
    let bits = p.iter().map(Int::bits).max().unwrap_or(0);
    charge(left, long(2 * bits))?;
    match &p[low..=top] {
        [_] => {}
        [b, a] => {
            if b.is_multiple_of(a) {
                out.push(-b / a);
            }
        }
        [c, b, a] => {
            let square = b * b - Int::from(4) * a * c;
            if !square.is_negative() {
                let root = Roots::sqrt(&square);
                if &root * &root == square {
                    let two = Int::from(2) * a;
                    for x in [-b - &root, &root - b] {
                        let (x, r) = x.div_rem(&two);
                        if r.is_zero() && !out.contains(&x) {
                            out.push(x);
                        }
                    }
                }
            }
        }
        p => {
            let found = roots(p, left)?;
            let whole = found.iter().filter_map(|x| x.exact());
            out.extend(whole.filter(|x| x.is_integer()).map(Q::to_integer));
        }
    }
    Ok(out)
}

enum Slot {
    /// Solve one of these equations, in which only this coordinate is open.
    Solve(usize, Vec<usize>),
    /// Every integer in the range, starting from the nearest to zero.
    Walk(usize, Int),
    /// The listed values of two coordinates.
    Points(Points),
}

struct Search<'a> {
    system: &'a System,
    ranges: Vec<Range>,
    slots: Vec<Slot>,
    // Conditions to check once each slot is filled.
    checks: Vec<Vec<usize>>,
    shell: u64,
    // Every candidate has been visited.
    complete: bool,
    // Some coordinate was free without a finite range.
    open: bool,
    // More work can still find the factors of a curve.
    cut: bool,
}

impl System {
    fn new(p: &Problem) -> Option<Self> {
        let n = p.vars.len();
        // A set of coordinates is held in one word.
        if n >= u64::BITS as usize {
            return None;
        }
        // Every coordinate of an inferred index starts from zero.
        let natural = matches!(p.finite, Some(Domain::Inferred));
        if !natural && !p.axes(false).0.iter().all(|(integer, _)| *integer) {
            return None;
        }
        let rows = p.rows.iter().map(|(p, _)| p);
        let axes = (0..n).filter(|_| natural);
        let mut out = Self {
            n,
            zero: rows.filter(|p| !p.is_empty()).cloned().collect(),
            least: axes.map(|i| vec![(coordinate(n, i), Int::one())]).collect(),
            nonzero: vec![],
            multiple: vec![],
        };
        for g in &p.guards {
            let mut terms = g.terms.clone();
            match g.test {
                Test::Positive => {
                    // An integer is positive if it is at least one.
                    let origin = vec![0; n];
                    match terms.iter_mut().find(|(m, _)| *m == origin) {
                        Some((_, c)) => *c -= 1,
                        None => terms.push((origin, -Int::one())),
                    }
                    // A constant condition can leave nothing.
                    terms.retain(|(_, c)| !c.is_zero());
                    out.least.push(terms);
                }
                Test::Nonnegative => out.least.push(terms),
                Test::Nonzero => out.nonzero.push(terms),
                Test::Integer if matches!(g.expr, Expr::Variable(_)) => {}
                Test::Integer => out.multiple.push((terms, g.den.clone())),
            }
        }
        Some(out)
    }

    fn conditions(&self) -> impl Iterator<Item = &Terms> {
        let multiples = self.multiple.iter().map(|(p, _)| p);
        (self.zero.iter())
            .chain(&self.least)
            .chain(&self.nonzero)
            .chain(multiples)
    }

    // The conditions are numbered in the order above.
    fn holds(&self, k: usize, x: &[Int], left: &mut usize) -> Result<bool> {
        let (a, b, c) = (self.zero.len(), self.least.len(), self.nonzero.len());
        Ok(if k < a {
            evaluate(&self.zero[k], x, left)?.is_zero()
        } else if k < a + b {
            !evaluate(&self.least[k - a], x, left)?.is_negative()
        } else if k < a + b + c {
            !evaluate(&self.nonzero[k - a - b], x, left)?.is_zero()
        } else {
            let (p, m) = &self.multiple[k - a - b - c];
            evaluate(p, x, left)?.is_multiple_of(m)
        })
    }

    // The equations and bounds with their consequences after eliminating
    // coordinates through affine equations. Each bound means p <= 0. A
    // consequence that grows too long is dropped, which only loses facts.
    fn facts(&self, left: &mut usize) -> Result<(Vec<Terms>, Vec<Terms>)> {
        let read = |p: &Terms| Some(sparse::read(p));
        let mut rows = self.zero.iter().map(read).collect::<Vec<_>>();
        let least = self.least.iter().map(|p| read(&minus(p)));
        let mut bounds = least.collect::<Vec<_>>();
        let mut curves = self.zero.clone();
        let mut out = (bounds.iter().flatten())
            .map(sparse::integral)
            .collect::<Vec<_>>();
        let one = sparse::constant(self.n, Q::one());
        let mut used = vec![false; rows.len()];
        let affine = |p: &Option<Sparse>| {
            p.as_ref()
                .is_some_and(|p| p.keys().all(|m| m.iter().sum::<usize>() <= 1))
        };
        fn short(p: &Option<Sparse>) -> Option<&Sparse> {
            p.as_ref().filter(|p| p.len() <= 256 && !p.is_empty())
        }
        while let Some(i) = (0..rows.len()).find(|&i| !used[i] && affine(&rows[i])) {
            used[i] = true;
            let Some(row) = rows[i].clone() else {
                continue;
            };
            // Prefer a unit coefficient, which keeps the others integral.
            let unit =
                |(m, c): (&Vec<usize>, &Q)| Some((m.iter().position(|&k| k == 1)?, c.clone()));
            let axis = row.iter().filter_map(unit).min_by_key(|(_, c)| c.abs());
            let Some((axis, c)) = axis else {
                continue;
            };
            let mut line = row;
            line.retain(|m, _| m[axis] == 0);
            for x in line.values_mut() {
                *x /= &c;
            }
            let contains = |p: &&Sparse| p.keys().any(|m| m[axis] != 0);
            for (j, slot) in rows.iter_mut().enumerate().filter(|(j, _)| *j != i) {
                let Some(p) = slot.as_ref().filter(contains) else {
                    continue;
                };
                let next = sparse::replace(p, axis, &one, &line, left)?.map(|(p, _)| p);
                if let Some(p) = short(&next) {
                    curves.push(sparse::integral(p));
                }
                used[j] |= next.as_ref().is_none_or(Sparse::is_empty);
                *slot = next;
            }
            for slot in &mut bounds {
                let Some(p) = slot.as_ref().filter(contains) else {
                    continue;
                };
                let next = sparse::replace(p, axis, &one, &line, left)?.map(|(p, _)| p);
                if let Some(p) = short(&next) {
                    out.push(sparse::integral(p));
                }
                *slot = next;
            }
        }
        for p in &curves {
            out.extend([p.clone(), minus(p)]);
        }
        Ok((curves, out))
    }

    fn ranges(&self, facts: &[Terms], left: &mut usize) -> Result<Vec<Range>> {
        let mut ranges = vec![Range::default(); self.n];
        for round in 0..4 + 2 * self.n {
            let mut changed = false;
            for p in facts {
                let mask = mask(p).max(1);
                for i in (0..self.n).filter(|i| mask >> i & 1 == 1) {
                    charge(left, p.len())?;
                    let mut q = Sparse::new();
                    for term @ (m, c) in p {
                        // Replace what is already bounded by its least value.
                        let low = (round > 0 && m[i] == 0)
                            .then(|| monomial(term, &ranges).0)
                            .flatten();
                        let (m, c) = match low {
                            Some(c) => (vec![0; self.n], c),
                            None => (m.clone(), c.clone()),
                        };
                        *q.entry(m).or_default() += Q::from_integer(c);
                    }
                    q.retain(|_, c| !c.is_zero());
                    let square = shadow(q, i, left)?.and_then(quadratic);
                    let found = [square, propagate(p, i, &ranges, left)?];
                    for r in found.into_iter().flatten() {
                        changed |= ranges[i].meet(r);
                    }
                    if ranges[i].empty() {
                        return Ok(ranges);
                    }
                }
            }
            if !changed {
                break;
            }
        }
        Ok(ranges)
    }

    // Factoring a curve can take as much work as the limit.
    fn search(&self, limit: usize, left: &mut usize) -> Result<Search<'_>> {
        let (curves, facts) = self.facts(left)?;
        let ranges = self.ranges(&facts, left)?;
        let mut search = Search {
            system: self,
            complete: ranges.iter().any(Range::empty),
            ranges,
            slots: vec![],
            checks: vec![],
            shell: 0,
            open: false,
            cut: false,
        };
        if search.complete {
            return Ok(search);
        }
        let ranges = &search.ranges;
        // The shortest list of points on a factored curve.
        let mut points: Option<Points> = None;
        for p in &curves {
            // In a short range it is cheaper to try every value.
            let mask = mask(p);
            let axes = (0..self.n).filter(|i| mask >> i & 1 == 1);
            let size = axes.filter_map(|i| ranges[i].size()).min();
            let size = size.map_or(usize::MAX, |n| n.to_usize().unwrap_or(usize::MAX));
            let Some(found) = attempt(left, limit.min(size), |left| factors(p, left))? else {
                search.cut |= limit < size;
                continue;
            };
            if let Some((i, j, mut xs)) = found {
                xs.retain(|(x, y)| ranges[i].contains(x) && ranges[j].contains(y));
                if points.as_ref().is_none_or(|(.., ys)| xs.len() < ys.len()) {
                    points = Some((i, j, xs));
                }
            }
        }
        let masks = self.conditions().map(mask).collect::<Vec<_>>();
        let all = (1u64 << self.n) - 1;
        let mut filled = 0u64;
        while filled != all {
            // Prefer the equation of lowest degree in its open coordinate.
            let single = |(p, mask): (&Terms, &u64)| {
                let open = mask & !filled;
                let i = open.trailing_zeros() as usize;
                (open.count_ones() == 1).then(|| (p.iter().map(|(m, _)| m[i]).max(), i))
            };
            let solve = self.zero.iter().zip(&masks).filter_map(single).min();
            let shorter = |(i, j, xs): &mut Points| {
                [*i, *j].iter().all(|&k| {
                    let size = ranges[k].size();
                    filled >> k & 1 == 0 && size.is_none_or(|n| Int::from(xs.len()) <= n)
                })
            };
            let before = filled;
            search.slots.push(if let Some((_, i)) = solve {
                filled |= 1 << i;
                let ready = |k: &usize| masks[*k] & !filled == 0 && masks[*k] >> i & 1 == 1;
                Slot::Solve(i, (0..self.zero.len()).filter(ready).collect())
            } else if let Some(list) = points.take_if(shorter) {
                filled |= 1 << list.0 | 1 << list.1;
                Slot::Points(list)
            } else {
                let open = (0..self.n).filter(|i| filled >> i & 1 == 0);
                let size = |i: &usize| (ranges[*i].size().is_none(), ranges[*i].size());
                let i = open.min_by_key(size).unwrap();
                filled |= 1 << i;
                let nearest = match &ranges[i] {
                    Range(Some(a), _) if a.is_positive() => a.clone(),
                    Range(_, Some(b)) if b.is_negative() => b.clone(),
                    _ => Int::zero(),
                };
                Slot::Walk(i, nearest)
            });
            // A constant condition belongs to the first slot.
            let due = |m: u64| m & !filled == 0 && (m & !before != 0 || before == 0);
            search
                .checks
                .push((0..masks.len()).filter(|&k| due(masks[k])).collect());
        }
        Ok(search)
    }

    /// A modulus for which the equations and congruences have no solution
    /// at all. The number of residue classes lies above low and up to high.
    fn modulus(&self, low: usize, high: usize, left: &mut usize) -> Result<Option<u64>> {
        let mut large = vec![];
        for (_, c) in self.zero.iter().flatten() {
            let mut c = c.abs();
            for q in 2..128u32 {
                while !c.is_zero() && c.is_multiple_of(&Int::from(q)) {
                    c /= q;
                    if q > 37 {
                        large.push(u64::from(q));
                    }
                }
            }
            large.extend(c.to_u64().filter(|c| (128..MODULI).contains(c)));
        }
        large.sort_unstable();
        large.dedup();
        for m in (2..=37).chain(large).filter(|&m| prime_power(m)) {
            if self.excluded(m, low, high, left)? {
                return Ok(Some(m));
            }
        }
        Ok(None)
    }

    // Whether no residues satisfy the equations and congruences. Without a
    // number of classes between the limits, there is no answer.
    fn excluded(&self, m: u64, low: usize, high: usize, left: &mut usize) -> Result<bool> {
        let reduce = |p: &Terms, m: &Int| -> Vec<(Vec<usize>, i64)> {
            p.iter()
                .map(|(k, c)| (k.clone(), c.mod_floor(m).to_i64().unwrap()))
                .filter(|(_, c)| *c != 0)
                .collect()
        };
        let modulus = Int::from(m);
        let zero = self.zero.iter().map(|p| (reduce(p, &modulus), m as i64));
        let mut rows = zero.collect::<Vec<_>>();
        for (p, d) in &self.multiple {
            let g = d.gcd(&modulus);
            if !g.is_one() {
                rows.push((reduce(p, &g), g.to_i64().unwrap()));
            }
        }
        let used = sparse::occurs(rows.iter().flat_map(|(p, _)| p.iter().map(|(k, _)| k)));
        let axes = (0..self.n).filter(|i| used >> i & 1 == 1);
        let axes = axes.collect::<Vec<_>>();
        let total = (axes.iter()).try_fold(1usize, |n, _| n.checked_mul(m as usize));
        let Some(total) = total.filter(|n| (low + 1..=high).contains(n)) else {
            return Ok(false);
        };
        let mut x = vec![0i64; self.n];
        for index in 0..total {
            charge(left, 1)?;
            let mut rest = index as u64;
            for &i in &axes {
                x[i] = (rest % m) as i64;
                rest /= m;
            }
            let zero = |(p, m): &(Vec<(Vec<usize>, i64)>, i64)| {
                let sum = p.iter().fold(0, |sum, (k, c)| {
                    let powers = k.iter().zip(&x);
                    let factors = powers.flat_map(|(&k, &x)| std::iter::repeat_n(x, k));
                    (sum + factors.fold(*c, |v, x| v * x % m)) % m
                });
                sum == 0
            };
            if rows.iter().all(zero) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn count(&self, left: &mut usize) -> Result<Int> {
        let mut search = self.search(usize::MAX, left)?;
        let mut n = Int::zero();
        while !search.complete && !search.open {
            search.next(left, &mut |_| {
                n += 1;
                false
            })?;
        }
        if search.open && !(n.is_zero() && self.modulus(0, CLASSES * SHARE, left)?.is_some()) {
            return Err(NO_BOUND.into());
        }
        Ok(n)
    }

    // Look at the nearest points, then for a modulus, then further out.
    // The steps do not depend on the budget, so that the work of an answer
    // is also enough to repeat it.
    fn decide(&self, residues: bool, left: &mut usize) -> Result<Option<Verdict>> {
        let mut search = self.search(SHARE, left)?;
        let (mut share, mut tried) = (SHARE, 0);
        loop {
            if let Some(Some(x)) = attempt(left, share, |left| search.point(left))? {
                return Ok(Some(Verdict::Point(x)));
            }
            if search.complete && !search.open {
                return Ok(Some(Verdict::Bounded));
            }
            if residues {
                let classes = CLASSES * share;
                if let Some(m) = self.modulus(tried, classes, left)? {
                    return Ok(Some(Verdict::Modulus(m)));
                }
                tried = classes;
            }
            share *= 2;
            if search.cut {
                search = self.search(share, left)?;
            } else if search.complete {
                return Ok(None);
            }
        }
    }
}

// Take a step with a limit on its work, or None if that is not enough. Such
// a step costs as much as the limit.
fn attempt<T>(
    left: &mut usize,
    limit: usize,
    step: impl FnOnce(&mut usize) -> Result<T>,
) -> Result<Option<T>> {
    let enough = limit <= *left;
    let mut share = limit.min(*left);
    *left -= share;
    match step(&mut share) {
        Err(e) if e == EXHAUSTED && enough => Ok(None),
        found => {
            *left += share;
            found.map(Some)
        }
    }
}

fn prime_power(mut m: u64) -> bool {
    let p = (2..=m).find(|p| m % p == 0).unwrap_or(m);
    while m > 1 && m % p == 0 {
        m /= p;
    }
    m == 1
}

impl Search<'_> {
    // The first point in the shells that are still to be visited.
    fn point(&mut self, left: &mut usize) -> Result<Option<Vec<Int>>> {
        let mut found = None;
        while !self.complete && found.is_none() {
            self.next(left, &mut |x| {
                found = Some(x.to_vec());
                true
            })?;
        }
        Ok(found)
    }

    // Visit every candidate whose greatest distance is the current shell.
    fn next(&mut self, left: &mut usize, visit: &mut dyn FnMut(&[Int]) -> bool) -> Result<()> {
        charge(left, 1)?;
        let mut walk = Walk {
            search: self,
            last: (self.slots.iter()).rposition(|s| !matches!(s, Slot::Solve(..))),
            x: vec![Int::zero(); self.system.n],
            more: false,
            open: false,
            left,
            visit,
        };
        let stopped = walk.fill(0, walk.last.is_none())?;
        let (more, open) = (walk.more, walk.open);
        self.complete = !stopped && !more;
        self.open |= open;
        self.shell += 1;
        Ok(())
    }
}

struct Walk<'a> {
    search: &'a Search<'a>,
    // The last slot with a choice.
    last: Option<usize>,
    x: Vec<Int>,
    // Some choice that was reached has values beyond the shell.
    more: bool,
    open: bool,
    left: &'a mut usize,
    visit: &'a mut dyn FnMut(&[Int]) -> bool,
}

impl Walk<'_> {
    // Fill the slot after k if the conditions that are due hold.
    fn go(&mut self, k: usize, hit: bool) -> Result<bool> {
        charge(self.left, 1)?;
        let Search { system, checks, .. } = self.search;
        for &c in &checks[k] {
            if !system.holds(c, &self.x, self.left)? {
                return Ok(false);
            }
        }
        self.fill(k + 1, hit)
    }

    // Some distance must equal the shell. If no earlier one does, the last
    // slot with a choice starts there. True ends the visit.
    fn fill(&mut self, k: usize, hit: bool) -> Result<bool> {
        let search = self.search;
        let Some(slot) = search.slots.get(k) else {
            return Ok((self.visit)(&self.x));
        };
        let shell = search.shell;
        let first = if hit || Some(k) != self.last {
            0
        } else {
            shell
        };
        match slot {
            Slot::Solve(i, rows) => {
                if let Some(values) = self.solve(*i, rows)? {
                    for v in values {
                        self.x[*i] = v;
                        if search.ranges[*i].contains(&self.x[*i]) && self.go(k, hit)? {
                            return Ok(true);
                        }
                    }
                    return Ok(false);
                }
                // The equations do not restrict this coordinate here.
                let (mut v, end) = match &search.ranges[*i] {
                    Range(Some(a), Some(b)) => (a.clone(), b.clone()),
                    Range(a, b) => {
                        self.open = true;
                        match (a, b) {
                            (Some(a), _) => (a.clone(), a + 4),
                            (_, Some(b)) => (b - 4, b.clone()),
                            _ => (Int::from(-2), Int::from(2)),
                        }
                    }
                };
                while v <= end {
                    self.x[*i] = v.clone();
                    if self.go(k, hit)? {
                        return Ok(true);
                    }
                    v += 1;
                }
            }
            Slot::Walk(i, nearest) => {
                let range = &search.ranges[*i];
                let reach = range.reach(nearest);
                self.open |= reach.is_none();
                let reach = reach.and_then(|n| n.to_u64());
                self.more |= reach.is_none_or(|n| n > shell);
                for t in first..=reach.map_or(shell, |n| n.min(shell)) {
                    let sides = [nearest + t, nearest - t];
                    for v in sides.into_iter().take(if t == 0 { 1 } else { 2 }) {
                        if range.contains(&v) {
                            self.x[*i] = v;
                            if self.go(k, hit || t == shell)? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
            Slot::Points((i, j, xs)) => {
                self.more |= shell + 1 < xs.len() as u64;
                for (t, (a, b)) in (0..=shell).zip(xs).skip(first as usize) {
                    (self.x[*i], self.x[*j]) = (a.clone(), b.clone());
                    if self.go(k, hit || t == shell)? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    // The values of a coordinate, unless the equations vanish here.
    fn solve(&mut self, i: usize, rows: &[usize]) -> Result<Option<Vec<Int>>> {
        charge(self.left, 1)?;
        for &k in rows {
            let mut own = vec![];
            for (m, c) in &self.search.system.zero[k] {
                if own.len() <= m[i] {
                    own.resize(m[i] + 1, Int::zero());
                }
                own[m[i]] += monomial_at((m, c), &self.x, Some(i), self.left)?;
            }
            if own.iter().any(|c| !c.is_zero()) {
                return integer_roots(&own, self.left).map(Some);
            }
        }
        Ok(None)
    }
}

impl Problem {
    /// The number of integer points, if a finite range holds them all.
    pub(in crate::goal) fn count(&self, left: &mut usize) -> Result<Answer> {
        let system = System::new(self).ok_or("count requires integer coordinates")?;
        Ok(Answer::Count {
            count: system.count(left)?.to_string(),
        })
    }

    /// A point of an integer system, or how to show that there is none.
    pub(in crate::goal) fn settle(
        &self,
        left: &mut usize,
    ) -> Result<Option<(Answer, Option<CompositionPlan>)>> {
        let Some(system) = System::new(self) else {
            return Ok(None);
        };
        Ok(system.decide(true, left)?.map(|verdict| match verdict {
            Verdict::Point(x) => {
                let texts = x.iter().map(ToString::to_string);
                let values = self.vars.iter().cloned().zip(texts).collect();
                (Answer::Witness { values }, None)
            }
            Verdict::Bounded => (Answer::Empty, Some(CompositionPlan::IntegerRange)),
            Verdict::Modulus(modulus) => {
                (Answer::Empty, Some(CompositionPlan::Residues { modulus }))
            }
        }))
    }

    pub(in crate::goal) fn check_empty(
        &self,
        plan: CompositionPlan,
        left: &mut usize,
    ) -> Result<()> {
        let system = System::new(self).filter(|_| self.task == Goal::Impossible);
        let system = system.ok_or(INVALID)?;
        let empty = match plan {
            CompositionPlan::Residues { modulus } => {
                (2..MODULI).contains(&modulus) && system.excluded(modulus, 0, usize::MAX, left)?
            }
            CompositionPlan::IntegerRange => {
                matches!(system.decide(false, left)?, Some(Verdict::Bounded))
            }
            _ => false,
        };
        empty.then_some(()).ok_or_else(|| INVALID.into())
    }
}
