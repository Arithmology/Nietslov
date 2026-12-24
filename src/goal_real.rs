//! Exact real algebraic numbers. Sturm's theorem counts the roots of a
//! polynomial between two rationals, so no comparison ever rounds. The work
//! grows with the length of the numbers.
use super::{feasible::charge, Int, Q};
use crate::{
    questions::{divide, primitive, Poly},
    Result,
};
use num_integer::{Integer, Roots};
use num_traits::{One, Signed, Zero};
use std::cmp::Ordering;

const INEXACT: &str = "inexact polynomial division";

pub(super) fn trim(mut p: Poly) -> Poly {
    while p.last().is_some_and(Zero::is_zero) {
        p.pop();
    }
    p
}

pub(super) fn derivative(p: &[Int]) -> Poly {
    let terms = p.iter().enumerate().skip(1);
    terms.map(|(i, c)| c * Int::from(i)).collect()
}

pub(super) fn product(a: &[Int], b: &[Int]) -> Poly {
    let mut out = vec![Int::zero(); (a.len() + b.len()).saturating_sub(1)];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    trim(out)
}

/// x*a - y*b.
pub(super) fn difference(x: &Int, a: &[Int], y: &Int, b: &[Int]) -> Poly {
    let mut out = vec![Int::zero(); a.len().max(b.len())];
    for (o, c) in out.iter_mut().zip(a) {
        *o += x * c;
    }
    for (o, c) in out.iter_mut().zip(b) {
        *o -= y * c;
    }
    trim(out)
}

pub(super) fn words(x: &Int) -> usize {
    1 + x.bits() as usize / 64
}

pub(super) fn longest(p: &[Int]) -> usize {
    p.iter().map(words).max().unwrap_or(1)
}

/// The work of evaluating a polynomial, one unit for short numbers.
pub(super) fn effort(p: &[Int], x: &Q) -> usize {
    let point = words(x.numer()).max(words(x.denom()));
    let steps = p.len().saturating_mul(point);
    1 + steps.saturating_mul(p.len() * (point + longest(p))) / 32768
}

// The value at a/b times the power of b that clears its denominator.
fn scaled(p: &[Int], x: &Q) -> Int {
    let mut power = Int::one();
    p.iter().rev().fold(Int::zero(), |v, c| {
        let v = v * x.numer() + c * &power;
        power *= x.denom();
        v
    })
}

fn clearing(p: &[Int], den: &Int) -> Int {
    den.pow(p.len().saturating_sub(1) as u32)
}

pub(super) fn at(p: &[Int], x: &Q) -> Q {
    Q::new(scaled(p, x), clearing(p, x.denom()))
}

pub(super) fn sign(p: &[Int], x: &Q) -> i8 {
    scaled(p, x).cmp(&Int::zero()) as i8
}

// The remainder of a by b times a positive number, without content. The
// work of a step grows with the lengths of all coefficients.
fn remainder(a: &[Int], b: &[Int], left: &mut usize) -> Result<Poly> {
    let (mut r, top) = (a.to_vec(), b.last().unwrap());
    let size = |p: &[Int]| p.iter().map(words).sum::<usize>();
    while r.len() >= b.len() {
        let long = longest(&r).max(longest(b));
        charge(left, r.len() + (size(&r) + size(b)) * long / 2048)?;
        let shift = r.len() - b.len();
        let lead = r.last().unwrap() * top.signum();
        for x in &mut r {
            *x *= top.abs();
        }
        for (x, y) in r[shift..].iter_mut().zip(b) {
            *x -= &lead * y;
        }
        r = trim(r);
        // Reduce first, because most common divisors are short.
        let mut c = Int::zero();
        for x in &r {
            c = if c.is_zero() {
                x.abs()
            } else {
                c.gcd(&(x % &c))
            };
        }
        if !c.is_one() {
            for x in &mut r {
                *x /= &c;
            }
        }
    }
    Ok(r)
}

/// The greatest common divisor, primitive with a positive leading coefficient.
pub(super) fn shared(a: &[Int], b: &[Int], left: &mut usize) -> Result<Poly> {
    charge(left, a.len() + b.len())?;
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while b.len() > 1 {
        let r = remainder(&a, &b, left)?;
        (a, b) = (b, r);
    }
    Ok(if b.is_empty() {
        primitive(a)
    } else {
        vec![Int::one()]
    })
}

/// Drop every factor that the second polynomial has too.
pub(super) fn without(p: Poly, q: &[Int], left: &mut usize) -> Result<Poly> {
    let g = shared(&p, q, left)?;
    if g.len() < 2 {
        return Ok(p);
    }
    divide(&p, &g).ok_or_else(|| INEXACT.into())
}

// Sturm's chain of a squarefree polynomial. Positive factors of the
// remainders do not change the signs.
struct Chain(Vec<Poly>);

impl Chain {
    fn new(p: &Poly, left: &mut usize) -> Result<Self> {
        let mut chain = vec![p.clone(), derivative(p)];
        while let [.., a, b] = chain.as_slice() {
            if b.len() < 2 {
                break;
            }
            let r = remainder(a, b, left)?;
            chain.push(r.into_iter().map(|x| -x).collect());
        }
        Ok(Self(chain))
    }

    fn changes(&self, x: &Q, left: &mut usize) -> Result<usize> {
        charge(left, self.0.iter().map(|p| effort(p, x)).sum())?;
        let signs = self.0.iter().map(|p| sign(p, x));
        let signs = signs.filter(|s| *s != 0).collect::<Vec<_>>();
        Ok(signs.windows(2).filter(|w| w[0] != w[1]).count())
    }
}

// Whether a squarefree polynomial has a root strictly between two numbers.
fn contains(p: &Poly, lo: &Q, hi: &Q, left: &mut usize) -> Result<bool> {
    let chain = Chain::new(p, left)?;
    let end = usize::from(sign(p, hi) == 0);
    Ok(chain.changes(lo, left)? > chain.changes(hi, left)? + end)
}

/// `lower` itself if both ends agree. Otherwise an irrational number, the
/// only root of the squarefree polynomial strictly between the ends.
#[derive(Clone, Debug)]
pub(super) struct Real {
    pub poly: Poly,
    pub lower: Q,
    pub upper: Q,
}

impl From<Q> for Real {
    fn from(x: Q) -> Self {
        Self {
            poly: vec![-x.numer(), x.denom().clone()],
            lower: x.clone(),
            upper: x,
        }
    }
}

impl Real {
    pub fn exact(&self) -> Option<&Q> {
        (self.lower == self.upper).then_some(&self.lower)
    }

    pub fn refine(&mut self, left: &mut usize) -> Result<()> {
        if self.exact().is_some() {
            return Ok(());
        }
        let mid = (&self.lower + &self.upper) / Int::from(2);
        charge(left, effort(&self.poly, &mid))?;
        // The sign just above the lower end, which can be another root.
        let first = match sign(&self.poly, &self.lower) {
            0 => sign(&derivative(&self.poly), &self.lower),
            s => s,
        };
        match sign(&self.poly, &mid) {
            0 => *self = mid.into(),
            s if s == first => self.lower = mid,
            _ => self.upper = mid,
        }
        Ok(())
    }

    pub fn compare(&mut self, other: &mut Self, left: &mut usize) -> Result<Ordering> {
        if let (Some(a), Some(b)) = (self.exact(), other.exact()) {
            return Ok(a.cmp(b));
        }
        let mut distinct = false;
        loop {
            if self.upper <= other.lower {
                return Ok(Ordering::Less);
            }
            if other.upper <= self.lower {
                return Ok(Ordering::Greater);
            }
            if !distinct {
                // Each interval has one root of its polynomial. A root of
                // both in the overlap is therefore both numbers.
                if self.root_of(&other.poly, left)? {
                    let g = shared(&self.poly, &other.poly, left)?;
                    let lo = (&self.lower).max(&other.lower);
                    let hi = (&self.upper).min(&other.upper);
                    if contains(&g, lo, hi, left)? {
                        return Ok(Ordering::Equal);
                    }
                }
                distinct = true;
            }
            self.refine(left)?;
            other.refine(left)?;
        }
    }

    /// Whether the number is a root of the polynomial.
    pub fn root_of(&self, p: &[Int], left: &mut usize) -> Result<bool> {
        if let Some(x) = self.exact() {
            return Ok(sign(p, x) == 0);
        }
        let g = shared(&self.poly, p, left)?;
        Ok(g.len() > 1 && contains(&g, &self.lower, &self.upper, left)?)
    }

    /// A rational strictly between two numbers in increasing order.
    pub fn between(&mut self, other: &mut Self, left: &mut usize) -> Result<Q> {
        loop {
            if self.upper < other.lower {
                return Ok((&self.upper + &other.lower) / Int::from(2));
            }
            if self.upper == other.lower && self.exact().is_none() && other.exact().is_none() {
                return Ok(self.upper.clone());
            }
            self.refine(left)?;
            other.refine(left)?;
        }
    }

    /// The greatest integer that is not greater.
    pub fn floor(&mut self, left: &mut usize) -> Result<Int> {
        while self.exact().is_none() && self.lower.floor() + Q::one() < self.upper {
            self.refine(left)?;
        }
        Ok(self.lower.floor().to_integer())
    }

    /// scale*x + shift for a nonzero scale.
    pub fn moved(&self, scale: &Q, shift: &Q) -> Self {
        let ends = [&self.lower, &self.upper].map(|x| x * scale + shift);
        if self.exact().is_some() {
            return ends[0].clone().into();
        }
        // Horner in (y - shift)/scale, cleared of denominators.
        let mut p: Vec<Q> = vec![];
        for c in self.poly.iter().rev() {
            let mut next = vec![Q::zero(); p.len() + 1];
            for (i, x) in p.iter().enumerate() {
                next[i + 1] += x / scale;
                next[i] -= x * shift / scale;
            }
            next[0] += c;
            p = next;
        }
        let den = p.iter().fold(Int::one(), |a, x| a.lcm(x.denom()));
        let [a, b] = ends;
        Self {
            poly: primitive(p.iter().map(|x| (x * &den).to_integer()).collect()),
            lower: a.clone().min(b.clone()),
            upper: a.max(b),
        }
    }

    /// Refine the interval enough to read off six decimals.
    pub fn narrow(mut self, left: &mut usize) -> Result<Self> {
        while &self.upper - &self.lower > Q::new(Int::one(), Int::from(1_000_000)) {
            self.refine(left)?;
        }
        Ok(self)
    }

    /// Closed text for a rational number or a quadratic irrational.
    pub fn text(&self) -> Option<String> {
        if let Some(x) = self.exact() {
            return Some(x.to_string());
        }
        let [c, b, a] = self.poly.as_slice() else {
            return None;
        };
        // (-b ± s√r)/(2a) with a squarefree r as far as small primes tell.
        let mut r = b * b - Int::from(4) * a * c;
        let mut s = Int::one();
        for q in (2..1000).map(Int::from) {
            let square = &q * &q;
            while r.is_multiple_of(&square) {
                r /= &square;
                s *= &q;
            }
        }
        let root = Roots::sqrt(&r);
        if &root * &root == r {
            return None;
        }
        let (mut shift, mut den) = (-b, Int::from(2) * a);
        let g = shift.gcd(&den).gcd(&s);
        shift /= &g;
        den /= &g;
        s /= &g;
        // The center separates the two roots.
        let center = Q::new(shift.clone(), den.clone());
        let mut x = self.clone();
        let mut left = 1 << 12;
        while x.lower < center && center < x.upper {
            x.refine(&mut left).ok()?;
        }
        let minus = x.upper <= center;
        let radical = if s.is_one() {
            format!("sqrt({r})")
        } else {
            format!("{s}*sqrt({r})")
        };
        let sum = match (shift.is_zero(), minus) {
            (true, false) => radical,
            (true, true) => format!("-{radical}"),
            (false, false) => format!("{shift}+{radical}"),
            (false, true) => format!("{shift}-{radical}"),
        };
        Some(if den.is_one() {
            sum
        } else if shift.is_zero() {
            format!("{sum}/{den}")
        } else {
            format!("({sum})/{den}")
        })
    }
}

/// Every real root in increasing order.
pub(super) fn roots(p: &[Int], left: &mut usize) -> Result<Vec<Real>> {
    let p = primitive(trim(p.to_vec()));
    if p.len() < 2 {
        return Ok(vec![]);
    }
    let mut p = without(p.clone(), &derivative(&p), left)?;
    let chain = Chain::new(&p, left)?;
    let top = p.last().unwrap().clone();
    let bound = Int::from(2) + p.iter().map(Signed::abs).max().unwrap() / &top;
    let ends = (Q::from_integer(-&bound), Q::from_integer(bound));
    let mut out: Vec<Real> = vec![];
    let mut pending = vec![(
        chain.changes(&ends.0, left)?,
        chain.changes(&ends.1, left)?,
        ends,
    )];
    while let Some((a, b, (lo, hi))) = pending.pop() {
        // a - b roots lie in (lo, hi], and a root at hi is already known.
        let n = a - b - usize::from(sign(&p, &hi) == 0);
        if n == 0 {
            continue;
        }
        if n == 1 {
            let mut x = Real {
                poly: p.clone(),
                lower: lo,
                upper: hi,
            };
            // A rational root times the leading coefficient is an integer.
            while x.exact().is_none() && (&x.upper - &x.lower) * &top >= Q::one() {
                x.refine(left)?;
            }
            if x.exact().is_none() {
                let k = Q::new((&x.lower * &top).floor().to_integer() + 1, top.clone());
                if k < x.upper && sign(&p, &k) == 0 {
                    x = k.into();
                }
            }
            out.push(x);
            continue;
        }
        let mid = (&lo + &hi) / Int::from(2);
        let m = chain.changes(&mid, left)?;
        if sign(&p, &mid) == 0 {
            out.push(mid.clone().into());
        }
        pending.push((a, m, (lo, mid.clone())));
        pending.push((m, b, (mid, hi)));
    }
    // An irrational root needs no rational factors.
    for x in out.iter().filter(|x| x.exact().is_some()) {
        p = divide(&p, &x.poly).ok_or(INEXACT)?;
    }
    for x in out.iter_mut().filter(|x| x.exact().is_none()) {
        x.poly = p.clone();
    }
    out.sort_by(|a, b| (&a.lower, &a.upper).cmp(&(&b.lower, &b.upper)));
    conjugates(&mut out, p, left)?;
    Ok(out)
}

// A quadratic number needs only its own quadratic. Two roots x and y are
// conjugate if a*(x + y) and a*x*y are integers for the leading
// coefficient a, so narrow intervals leave one candidate for each.
fn conjugates(xs: &mut [Real], mut p: Poly, left: &mut usize) -> Result<()> {
    for i in 0..xs.len() {
        for j in i + 1..xs.len() {
            let (before, after) = xs.split_at_mut(j);
            let (x, y) = (&mut before[i], &mut after[0]);
            if p.len() < 4 || x.poly != p || y.poly != p {
                continue;
            }
            let top = p.last().unwrap();
            let (sum, product) = loop {
                let ends = [
                    &x.lower * &y.lower,
                    &x.lower * &y.upper,
                    &x.upper * &y.lower,
                    &x.upper * &y.upper,
                ];
                let sum = (&x.lower + &y.lower, &x.upper + &y.upper);
                let product = (ends.iter().min().unwrap(), ends.iter().max().unwrap());
                if (&sum.1 - &sum.0) * top < Q::one() && (product.1 - product.0) * top < Q::one() {
                    break (sum.0 * top, product.0 * top);
                }
                x.refine(left)?;
                y.refine(left)?;
            };
            let [sum, product] = [sum, product].map(|x| x.ceil().to_integer());
            let q = primitive(vec![product, -sum, top.clone()]);
            if x.root_of(&q, left)? && y.root_of(&q, left)? {
                p = divide(&p, &q).ok_or(INEXACT)?;
                x.poly = q.clone();
                y.poly = q;
                for z in xs.iter_mut().filter(|z| z.exact().is_none()) {
                    if z.poly.len() > p.len() {
                        z.poly = p.clone();
                    }
                }
            }
        }
    }
    Ok(())
}

/// The values of a polynomial on an interval lie between these two. Over
/// a common denominator d the steps stay in integers: after k steps the
/// ends are the value times d^(k-1).
pub(super) fn range(p: &[Int], lo: &Q, hi: &Q) -> (Q, Q) {
    let d = lo.denom().lcm(hi.denom());
    let [l, h] = [lo, hi].map(|x| x.numer() * (&d / x.denom()));
    let (mut a, mut b, mut power) = (Int::zero(), Int::zero(), Int::one());
    for c in p.iter().rev() {
        let ends = [&a * &l, &a * &h, &b * &l, &b * &h];
        let shift = c * &power;
        a = ends.iter().min().unwrap() + &shift;
        b = ends.iter().max().unwrap() + &shift;
        power *= &d;
    }
    let scale = clearing(p, &d);
    (Q::new(a, scale.clone()), Q::new(b, scale))
}
