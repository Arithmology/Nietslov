//! An upper bound on the number of positive solutions becomes a complete
//! finite projection once that many distinct solutions have been exhibited.
//! Bound a subsystem first. Lift its roots and only then apply extra filters.
use super::{charge, Answer, Goal, Int, Problem, Result, Terms, Q};
use crate::goal::{BoundIdentity, ProjectionBound, DEFAULT_BUDGET};
use num_integer::{Integer, Roots};
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::BTreeSet;

// b y^degree = f(x). Keep the first power separately for identities
// on binomials. Every other coefficient participates in a lift.
struct Map {
    y: usize,
    degree: u32,
    power: u32,
    a: Int,
    b: Int,
    c: Int,
    higher: Vec<(u32, Int)>,
}

impl Map {
    fn read(ts: &Terms, x: usize) -> Option<Self> {
        let mut source = vec![];
        let (mut target, mut offset) = (None, Int::zero());
        let mut gcd = Int::zero();
        for (m, k) in ts {
            gcd = gcd.gcd(k);
            let Some(i) = m.iter().position(|&e| e != 0) else {
                offset = k.clone();
                continue;
            };
            if m[i] != m.iter().sum::<usize>() {
                return None;
            }
            if i == x {
                source.push((m[x] as u32, k))
            } else if target.replace((i, m[i] as u32, k)).is_some() {
                return None;
            }
        }
        let (y, degree, b) = target?;
        let scale = -b.signum() * gcd;
        if scale.is_zero() {
            return None;
        }
        source.sort_by_key(|&(e, _)| e);
        let mut terms = source.into_iter().map(|(e, k)| (e, k / &scale));
        let (power, a) = terms.next()?;
        Some(Self {
            y,
            degree,
            power,
            a,
            b: -b / &scale,
            c: offset / &scale,
            higher: terms.collect(),
        })
    }
    fn lift(&self, x: u64) -> Option<Int> {
        let x = Int::from(x);
        let mut v = &self.a * x.pow(self.power) + &self.c;
        for (e, k) in &self.higher {
            v += k * x.pow(*e)
        }
        if v.is_negative() {
            return None;
        }
        let (v, r) = v.div_rem(&self.b);
        if !r.is_zero() {
            return None;
        }
        let y = v.nth_root(self.degree);
        (y.pow(self.degree) == v).then_some(y)
    }

    // With t = h x^p, t(t+1)(2t+1)/6 = hb y^degree/(6a).
    // If the ratio is a rational square the integral left side is a
    // perfect square. Watson bounds the number of positive t by two.
    fn square_sum(&self) -> Option<(u64, u32)> {
        let [(j, s), (l, t)] = self.higher.as_slice() else {
            return None;
        };
        if !self.c.is_zero()
            || !self.a.is_positive()
            || *j != 2 * self.power
            || *l != 3 * self.power
            || self.degree % 2 != 0
        {
            return None;
        }
        let (h, r) = s.div_rem(&(&self.a * 3u8));
        if !h.is_positive() || !r.is_zero() || *t != &self.a * h.pow(2) * 2u8 {
            return None;
        }
        let product = &h * &self.b * &self.a * 6u8;
        (product.sqrt().pow(2) == product).then_some((h.to_u64()?, self.power))
    }
}

enum Bound<'a> {
    Signs(Vec<(u32, &'a Int)>, usize),
    Quartic(&'a Map),
    SquareSum((u64, u32)),
    Extension([&'a Map; 3]),
}

impl<'a> Bound<'a> {
    fn find(p: &'a Problem, x: usize, maps: &'a [Map]) -> Option<Self> {
        // Descartes' rule bounds the positive roots of a univariate
        // equation, even when its degree is large. Certificates currently
        // carry up to two distinct positive witnesses.
        for (ts, _) in &p.rows {
            if ts.len() < 2 || ts.iter().any(|(m, _)| m[x] != m.iter().sum::<usize>()) {
                continue;
            }
            let mut terms: Vec<_> = ts
                .iter()
                .filter(|(_, c)| !c.is_zero())
                .map(|(m, c)| (m[x] as u32, c))
                .collect();
            terms.sort_by_key(|&(e, _)| e);
            let changes = terms
                .windows(2)
                .filter(|pair| pair[0].1.sign() != pair[1].1.sign())
                .count();
            if (1..=2).contains(&changes) {
                return Some(Self::Signs(terms, changes));
            }
        }

        // Akhtari, Theorem 1.1, and Togbé–Yuan, Lemmas 2.1–2.3.
        for m in maps {
            // Positive integer powers are injective, so passing from
            // x,y to x^(power/4),y^(degree/2) preserves the upper bound.
            if m.higher.is_empty()
                && m.degree % 2 == 0
                && m.power % 4 == 0
                && m.a.is_positive()
                && (m.c == -Int::one() || m.c == Int::from(-2) && m.a.is_odd() && m.b.is_odd())
            {
                return Some(Self::Quartic(m));
            }
        }
        // Dujella, Theorem 1. Recognize a triple in any larger system
        // of simultaneous squares. Only uniqueness is used.
        // A shared positive integral factor h can be absorbed into
        // d = h x^power. Recover h from the first two slopes.
        let mut slopes: Vec<_> = maps
            .iter()
            .filter(|m| {
                m.higher.is_empty()
                    && m.degree % 2 == 0
                    && m.a.is_positive()
                    && m.b.is_one()
                    && m.c.is_one()
            })
            .collect();
        slopes.sort_by_key(|m| &m.a);
        for (i, &m) in slopes.iter().enumerate() {
            for &b in &slopes[i + 1..] {
                let diff = &b.a - &m.a;
                if m.power != b.power
                    || diff.is_zero()
                    || diff.is_odd()
                    || !m.a.is_multiple_of(&(diff / 2u8))
                {
                    continue;
                }
                let c = (&m.a + &b.a) * 2u8;
                if let Some(&last) = slopes.iter().find(|t| t.power == m.power && t.a == c) {
                    return Some(Self::Extension([m, b, last]));
                }
            }
        }
        maps.iter().find_map(Map::square_sum).map(Self::SquareSum)
    }

    fn rule(&self) -> ProjectionBound {
        match self {
            Self::Signs(..) => ProjectionBound::SignChanges,
            Self::Quartic(_) => ProjectionBound::Quartic,
            Self::SquareSum(_) => ProjectionBound::SquareSum,
            Self::Extension(_) => ProjectionBound::DiophantineTriple,
        }
    }

    fn count(&self) -> usize {
        match self {
            Self::Signs(_, count) => *count,
            Self::Extension(_) => 1,
            Self::Quartic(m)
                if m.c == Int::from(-2)
                    || m.b.is_one() && m.a > Int::from(2) && m.a.sqrt().pow(2) != m.a =>
            {
                1
            }
            Self::Quartic(_) | Self::SquareSum(_) => 2,
        }
    }

    fn contains(&self, x: u64) -> bool {
        let positive = |m: &Map| m.lift(x).is_some_and(|v| v.is_positive());
        x > 0
            && match self {
                Self::Signs(ts, _) => ts
                    .iter()
                    .map(|&(e, c)| Int::from(x).pow(e) * c)
                    .sum::<Int>()
                    .is_zero(),
                Self::Quartic(m) => positive(m),
                Self::SquareSum(_) => {
                    let t = Int::from(x);
                    let v = &t * (&t + 1u8) * (&t * 2u8 + 1u8) / 6u8;
                    v.sqrt().pow(2) == v
                }
                Self::Extension(ms) => ms.iter().all(|m| positive(m)),
            }
    }

    // A bound may apply before an injective change of variables.
    // First saturate the bound in that larger space. Only then
    // require a preimage on the original integer coordinate.
    fn preimage(&self, t: u64) -> Option<u64> {
        let Self::SquareSum((h, power)) = self else {
            return Some(t);
        };
        let x = (t / h).nth_root(*power);
        (x.pow(*power) * h == t).then_some(x)
    }

    fn discover(&self, left: &mut usize) -> Result<Option<Vec<u64>>> {
        let count = self.count();
        let mut roots = vec![];
        // Enumerate the quartic base directly, or invert the smallest
        // linear square. The probe limit never supplies completeness.
        for i in 1..=DEFAULT_BUDGET as u64 {
            charge(left, 1)?;
            let x = match self {
                Self::Signs(ts, _) => {
                    // After removing any power of x, a positive integer
                    // root must divide the lowest nonzero coefficient.
                    if ts[0].1.abs() < Int::from(i) {
                        break;
                    }
                    if !(ts[0].1 % i).is_zero() {
                        continue;
                    }
                    i
                }
                Self::Quartic(_) | Self::SquareSum(_) => i,
                Self::Extension([m, ..]) => {
                    let Some(a) = m.a.to_u64() else {
                        return Ok(None);
                    };
                    if (i * i - 1) % a != 0 {
                        continue;
                    }
                    let t = (i * i - 1) / a;
                    let v = t.nth_root(m.power);
                    if v.pow(m.power) != t {
                        continue;
                    }
                    v
                }
            };
            if self.contains(x) {
                roots.push(x);
                if roots.len() == count {
                    return Ok(Some(roots));
                }
            }
        }
        Ok(None)
    }
}

pub(super) fn derive(
    p: &Problem,
    left: &mut usize,
    proof: Option<BoundIdentity>,
) -> Result<Option<Answer>> {
    let n = p.vars.len();
    if n == 0 || p.rows.len() < n - 1 || !p.natural_axes(true).0 {
        return Ok(None);
    }
    for x in 0..n {
        let maps: Vec<_> = p
            .rows
            .iter()
            .filter_map(|(ts, _)| Map::read(ts, x))
            .collect();
        if !(0..n).all(|j| x == j || maps.iter().any(|m| m.y == j)) {
            continue;
        }
        let Some(bound) = Bound::find(p, x, &maps) else {
            continue;
        };
        charge(left, n + p.rows.len() + p.guards.len())?;
        let roots = match proof {
            Some(BoundIdentity::CompleteProjection {
                rule,
                axis,
                first,
                second,
            }) if axis == x && rule == bound.rule() => {
                let roots: Vec<_> = std::iter::once(first).chain(second).collect();
                if roots.len() != bound.count()
                    || second.is_some_and(|v| v <= first)
                    || !roots.iter().all(|&v| bound.contains(v))
                {
                    return Ok(None);
                }
                roots
            }
            Some(_) => continue,
            None => {
                let Some(roots) = bound.discover(left)? else {
                    continue;
                };
                roots
            }
        };
        let Some((_, terms, den)) = &p.target else {
            return Ok(None);
        };
        let mut best: Option<(Q, Vec<Q>)> = None;
        // The theorems count positive solutions. Also test zero and
        // the only possible omitted quartic base for y=0 (x=1).
        let candidates: BTreeSet<_> = roots
            .iter()
            .filter_map(|&t| bound.preimage(t))
            .chain([0, 1])
            .collect();
        'points: for v in candidates {
            charge(
                left,
                maps.len() + terms.len() + p.rows.iter().map(|(ts, _)| ts.len()).sum::<usize>(),
            )?;
            let mut point = vec![Q::zero(); n];
            point[x] = Q::from_integer(v.into());
            for m in &maps {
                let Some(y) = m.lift(v) else { continue 'points };
                point[m.y] = Q::from_integer(y);
            }
            if !p.satisfies(&point) || !p.admissible(&point, left)? {
                continue;
            }
            let value = Problem::evaluate_terms(terms, &point) / den;
            if best.as_ref().is_none_or(|(b, _)| {
                if p.task == Goal::Minimum {
                    value < *b
                } else {
                    value > *b
                }
            }) {
                best = Some((value, point));
            }
        }
        if let Some((value, point)) = best {
            return Ok(Some(Answer::Extremum {
                value: value.to_string(),
                example: p
                    .vars
                    .iter()
                    .cloned()
                    .zip(point.iter().map(ToString::to_string))
                    .collect(),
                weights: vec![],
                identity: Some(BoundIdentity::CompleteProjection {
                    rule: bound.rule(),
                    axis: x,
                    first: roots[0],
                    second: roots.get(1).copied(),
                }),
            }));
        }
    }
    Ok(None)
}

// If A u² - B v² = C with 0 < C² <= AB, every positive solution
// gives a fraction within 1/v² of sqrt(B/A). In a unimodular interval
// any interior integer pair is a positive integer sum of both endpoints.
// Thus the mediant has denominator s <= v. A distinct solution it would
// cut off is at distance >= 1/(sv) from the mediant, impossible.
// We can take a full continued fraction step. On the high side the
// distance is strictly below 1/(2v²), so even the next mediant (whose
// denominator is at most 2v) cannot be on that side. For the low
// side apply the same argument to the reciprocal. Only the last
// mediant of each run can work. No coprimality assumption is needed.
pub(super) fn mediants(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    if p.vars.len() != 2 || !p.natural_axes(true).0 {
        return Ok(None);
    }
    let Some((_, terms, den)) = &p.target else {
        return Ok(None);
    };
    let min = p.task == Goal::Minimum;
    if terms
        .iter()
        .any(|(m, k)| m.iter().any(|&v| v > 0) && !k.is_zero() && k.is_positive() != min)
    {
        return Ok(None);
    }
    let Some(m) = p
        .rows
        .iter()
        .filter_map(|(row, _)| Map::read(row, 1))
        .find(|m| {
            m.higher.is_empty()
                && m.degree % 2 == 0
                && m.power % 2 == 0
                && !m.c.is_zero()
                && m.c.pow(2) <= &m.a * &m.b
        })
    else {
        return Ok(None);
    };
    let root = (&m.a * &m.b).sqrt();
    let mut far = [Int::zero(), Int::one()];
    let mut near = [Int::one(), Int::zero()];
    if m.b > m.a {
        std::mem::swap(&mut far, &mut near)
    }
    let norm = |t: &[Int; 2]| &m.b * t[0].pow(2) - &m.a * t[1].pow(2);
    let mut best: Option<(Q, [Q; 2], [Int; 2])> = None;
    let mut closed = false;
    for step in 0..DEFAULT_BUDGET {
        charge(left, 1)?;
        let pair = match step {
            0 => far.clone(),
            1 => near.clone(),
            _ => {
                // N(far + k near) is quadratic in k. The determinant
                // of the endpoints is ±1, so its discriminant is 4AB.
                // Round the positive root down with integer arithmetic.
                let h = &m.b * &far[0] * &near[0] - &m.a * &far[1] * &near[1];
                let d = norm(&near);
                let k = (&root - d.signum() * h) / d.abs();
                debug_assert!(k.is_positive());
                let next = [&far[0] + &k * &near[0], &far[1] + &k * &near[1]];
                far = std::mem::replace(&mut near, next);
                near.clone()
            }
        };
        // At fixed norm, both coordinates increase together. Every
        // future solution dominates the mediant before lifting.
        if step >= 2
            && best
                .as_ref()
                .is_some_and(|(_, _, b)| pair[0] >= b[0] || pair[1] >= b[1])
        {
            closed = true;
            break;
        }
        if pair.iter().any(|v| v.bits() > 1024) {
            return Ok(None);
        }
        let value = norm(&pair);
        if value.is_zero() {
            closed = true;
            break;
        }
        // A ray has at most one scale with this norm. Restore it
        // exactly, including solutions whose coordinates are not coprime.
        let (scale, rem) = m.c.div_rem(&value);
        if !rem.is_zero() || !scale.is_positive() {
            continue;
        }
        let k = scale.sqrt();
        if k.pow(2) != scale {
            continue;
        }
        let powers = pair.map(|x| x * &k);
        let point = [
            powers[0].nth_root(m.degree / 2),
            powers[1].nth_root(m.power / 2),
        ];
        if point[0].pow(m.degree / 2) != powers[0] || point[1].pow(m.power / 2) != powers[1] {
            continue;
        }
        let point = point.map(Q::from_integer);
        charge(
            left,
            terms.len() + p.rows.iter().map(|(r, _)| r.len()).sum::<usize>(),
        )?;
        if !p.satisfies(&point) || !p.admissible(&point, left)? {
            continue;
        }
        let value = Problem::evaluate_terms(terms, &point) / den;
        if best
            .as_ref()
            .is_none_or(|(b, _, _)| if min { value < *b } else { value > *b })
        {
            best = Some((value, point, powers))
        }
    }
    if !closed {
        return Ok(None);
    }
    Ok(best.map(|(value, point, _)| Answer::Extremum {
        value: value.to_string(),
        example: p
            .vars
            .iter()
            .cloned()
            .zip(point.iter().map(ToString::to_string))
            .collect(),
        weights: vec![],
        identity: Some(BoundIdentity::Mediants),
    }))
}
