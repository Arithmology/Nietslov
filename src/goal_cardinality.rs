//! An upper bound on the number of positive solutions becomes a complete
//! finite projection once that many distinct solutions have been exhibited.
//! Bound a subsystem first. Lift its roots and only then apply extra filters.
use super::{charge, Answer, Goal, Int, Problem, Result, Terms, Q};
use crate::goal::{BoundIdentity, ProjectionBound, DEFAULT_BUDGET};
use num_integer::{Integer, Roots};
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::BTreeSet;

// b y^degree = a x^power + c, with x and y nonnegative integers.
struct Map {
    y: usize,
    degree: u32,
    power: u32,
    a: Int,
    b: Int,
    c: Int,
}

impl Map {
    fn read(ts: &Terms, x: usize) -> Option<Self> {
        if !(2..=3).contains(&ts.len()) {
            return None;
        }
        let (mut source, mut target, mut offset) = (None, None, None);
        for (m, k) in ts {
            let Some(i) = m.iter().position(|&e| e != 0) else {
                offset = Some(k);
                continue;
            };
            if m[i] != m.iter().sum::<usize>() {
                return None;
            }
            if i == x {
                source = Some((m[i] as u32, k));
            } else {
                target = Some((i, m[i] as u32, k));
            }
        }
        let (power, a) = source?;
        let (y, degree, b) = target?;
        let zero = Int::zero();
        let c = offset.unwrap_or(&zero);
        let scale = -b.signum() * a.gcd(b).gcd(c);
        if scale.is_zero() || b.is_zero() {
            return None;
        }
        Some(Self {
            y,
            degree,
            power,
            a: a / &scale,
            b: -b / &scale,
            c: c / &scale,
        })
    }

    fn lift(&self, x: u64) -> Option<Int> {
        let v = &self.a * Int::from(x).pow(self.power) + &self.c;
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
}

enum Bound<'a> {
    Signs(Vec<(u32, &'a Int)>, usize),
    Quartic(&'a Map),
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
            if m.degree % 2 == 0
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
            .filter(|m| m.degree % 2 == 0 && m.a.is_positive() && m.b.is_one() && m.c.is_one())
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
        None
    }

    fn rule(&self) -> ProjectionBound {
        match self {
            Self::Signs(..) => ProjectionBound::SignChanges,
            Self::Quartic(_) => ProjectionBound::Quartic,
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
            Self::Quartic(_) => 2,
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
                Self::Extension(ms) => ms.iter().all(|m| positive(m)),
            }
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
                Self::Quartic(_) => i,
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
        let candidates: BTreeSet<_> = roots.iter().copied().chain([0, 1]).collect();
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
