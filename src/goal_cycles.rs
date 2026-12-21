//! Cycle index of finite relations. Group elements with the same cycle
//! lengths have the same fixed count, even when stabilizers vary.
use super::{Action, Base, Domain, Int, Measure, Meter, Predicate, Result, INVALID};
use num_integer::Integer;
use num_traits::{One, Zero};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[path = "goal_valency.rs"]
mod valency;

#[derive(Clone, Copy)]
enum Relation {
    Uniform(usize),
    Graph {
        even: bool,
        degree: Option<usize>,
    },
    Arcs,
    Orientation(Option<usize>),
    Bipartite {
        degree: usize,
        exchange: bool,
    },
    Cube {
        axes: bool,
        flips: bool,
        colors: usize,
        values: bool,
    },
}
pub(super) struct Plan {
    n: usize,
    relation: Relation,
    labeled: bool,
    spanning: bool,
    connected: bool,
}

impl Plan {
    pub(super) fn new(m: &Measure) -> Result<Self> {
        use Action::*;
        use Predicate::*;
        let mut group = m.quotient.iter().copied().collect::<BTreeSet<_>>();
        let mut c = m.constraints.iter().copied().collect::<BTreeSet<_>>();
        let mut connected = false;
        let mut spanning = false;
        let mut labeled = false;
        let take_degree = |c: &mut BTreeSet<Predicate>, out: bool| {
            let d = c.iter().find_map(|&p| match p {
                Degree(d) if !out => Some(d),
                Outdegree(d) if out => Some(d),
                _ => None,
            });
            if let Some(d) = d {
                c.remove(&if out { Outdegree(d) } else { Degree(d) });
            }
            d.map(usize::from)
        };
        let (n, relation) = match &m.domain {
            Domain::Families(Base::Subsets { of, size }) => {
                let (of, size) = (*of, *size);
                labeled = !group.remove(&Vertices);
                let d = take_degree(&mut c, false);
                spanning = c.remove(&Spanning);
                if size == 2 {
                    connected = c.remove(&Connected);
                    (
                        of,
                        Relation::Graph {
                            even: c.remove(&EvenDegree),
                            degree: d,
                        },
                    )
                } else if size > 0 && d.is_none() {
                    (of, Relation::Uniform(size.into()))
                } else {
                    return Err(INVALID.into());
                }
            }
            Domain::Families(Base::Injections { length: 2, into }) => {
                let into = *into;
                labeled = !group.remove(&Vertices);
                connected = c.remove(&StronglyConnected);
                (into, Relation::Arcs)
            }
            Domain::Orientations(Base::Subsets { of, size: 2 }) => {
                let of = *of;
                labeled = !group.remove(&Vertices);
                (of, Relation::Orientation(take_degree(&mut c, true)))
            }
            Domain::Families(Base::Product(v))
                if v.len() == 2 && v[0] == v[1] && group.remove(&Factors) =>
            {
                let degree = take_degree(&mut c, false)
                    .filter(|&x| x > 0)
                    .ok_or(INVALID)?;
                connected = c.remove(&Connected);
                (
                    v[0],
                    Relation::Bipartite {
                        degree,
                        exchange: group.remove(&Exchange),
                    },
                )
            }
            Domain::Functions {
                domain: Base::Product(v),
                codomain,
            } if v.iter().all(|&x| x == 2) && *codomain > 0 => {
                let n = u8::try_from(v.len()).map_err(|_| INVALID)?;
                (
                    n,
                    Relation::Cube {
                        axes: group.remove(&Axes),
                        flips: group.remove(&Factors),
                        colors: (*codomain).into(),
                        values: group.remove(&Values),
                    },
                )
            }
            _ => return Err(INVALID.into()),
        };
        if n == 0 || !c.is_empty() || !group.is_empty() {
            return Err(INVALID.into());
        }
        Ok(Self {
            n: n.into(),
            labeled,
            relation,
            spanning,
            connected,
        })
    }
    pub(super) fn count(&self, m: &mut Meter) -> Result<Int> {
        use Relation::*;
        let n = self.n;
        m.spend(1)?;
        if let Uniform(k) = self.relation {
            // The retained accumulator has up to one bit per possible edge
            // plus the size of the acting group before exact division.
            let width = usize::try_from(choose(n, k)).map_err(|_| TOO_WIDE)?;
            m.reserve(width.div_ceil(8) + n)?;
        }
        match self.relation {
            Cube {
                axes,
                flips,
                colors,
                values,
            } => return cube(n, axes, flips, colors, values, m),
            Bipartite { degree, exchange } => {
                return valency::bipartite(n, degree, exchange, self.connected, m)
            }
            Orientation(Some(k)) if k * 2 + 1 != n => return Ok(Int::zero()),
            Graph {
                degree: Some(k),
                even,
                ..
            } if k >= n || k % 2 != 0 && (n % 2 != 0 || even) || k == 0 && self.spanning => {
                return Ok(Int::zero())
            }
            _ => (),
        }
        let mut engine = valency::Counter::default();
        let mut directed = HashMap::from([(vec![], Int::one())]);
        let mut total = |size: usize, meter: &mut Meter| -> Result<Int> {
            let mut sum = Int::zero();
            let denominator = classes(size, self.labeled, meter, |a, w, m| {
                let fixed = match self.relation {
                    Graph { even, degree } => match degree {
                        Some(k) => engine.fixed(a, k, valency::Kind::Undirected, m)?,
                        None => {
                            // A degree equation per vertex cycle, over F2.
                            // Diameters pivot on even cycles. Between odd cycles
                            // each orbit toggles both endpoints, spanning the
                            // even-weight subspace on those cycles.
                            let rank = if even {
                                a.len() - usize::from(a.iter().any(|x| x % 2 == 1))
                            } else {
                                0
                            };
                            Int::one() << (pairs(a) - rank)
                        }
                    },
                    Uniform(k) => Int::one() << subset_orbits(a, k, m)?,
                    Arcs if self.connected => signed_sources(a, &mut directed, m)?,
                    Arcs => Int::one() << arcs(a),
                    Orientation(k) => {
                        if a.iter().any(|x| x % 2 == 0) {
                            return Ok(());
                        }
                        if let Some(k) = k {
                            engine.fixed(a, k, valency::Kind::Oriented, m)?
                        } else {
                            Int::one() << pairs(a)
                        }
                    }
                    _ => unreachable!(),
                };
                sum += w * fixed;
                Ok(())
            })?;
            exact(sum, &denominator)
        };
        if self.connected {
            // A connected graph of order >1 spans all vertices.
            if self.spanning && n == 1 {
                return Ok(Int::zero());
            }
            let mut series = vec![Int::one()];
            for i in 1..=n {
                let value = total(i, m)?;
                m.reserve(32 + value.bits() as usize / 8)?;
                series.push(value);
            }
            let sign = if matches!(self.relation, Arcs) { -1 } else { 1 };
            return Ok(components(&series, self.labeled, sign)?.pop().unwrap());
        }
        let mut value = total(n, m)?;
        if self.spanning
            && !matches!(
                self.relation,
                Graph {
                    degree: Some(_),
                    ..
                }
            )
        {
            if self.labeled {
                for i in 1..=n {
                    let x = choose(n, i) * total(n - i, m)?;
                    if i % 2 == 0 {
                        value += x;
                    } else {
                        value -= x;
                    }
                }
            } else {
                value -= total(n - 1, m)?;
            }
        }
        Ok(value)
    }
}

fn exact(x: Int, d: &Int) -> Result<Int> {
    let (q, r) = x.div_rem(d);
    if !r.is_zero() {
        return Err("non-integral orbit sum".into());
    }
    Ok(q)
}

pub(super) fn choose(n: usize, k: usize) -> Int {
    if k > n {
        return Int::zero();
    }
    (1..=k.min(n - k)).fold(Int::one(), |v, i| v * (n + 1 - i) / i)
}

fn factorial(n: usize) -> Int {
    (2..=n).fold(Int::one(), |v, i| v * i)
}

// Conjugacy classes as decreasing lists, with exact class sizes.
// For a trivial action only the identity is visited.
fn classes(
    n: usize,
    labeled: bool,
    m: &mut Meter,
    mut visit: impl FnMut(&[usize], &Int, &mut Meter) -> Result<()>,
) -> Result<Int> {
    if labeled || n == 0 {
        m.spend(1)?;
        visit(&vec![1; n], &Int::one(), m)?;
        return Ok(Int::one());
    }
    let size = factorial(n);
    let mut a = vec![n];
    loop {
        m.spend(a.len())?;
        let mut z = Int::one();
        for r in a.chunk_by(|x, y| x == y) {
            z *= factorial(r.len()) * Int::from(r[0]).pow(r.len() as u32);
        }
        visit(&a, &(&size / z), m)?;
        let mut left = 1;
        while a.last() == Some(&1) {
            left += 1;
            a.pop();
        }
        let Some(v) = a.last_mut() else {
            break;
        };
        *v -= 1;
        let part = *v;
        while left >= part {
            a.push(part);
            left -= part;
        }
        if left > 0 {
            a.push(left);
        }
    }
    Ok(size)
}

fn cross(a: &[usize], b: &[usize]) -> usize {
    a.iter()
        .map(|x| b.iter().map(|y| x.gcd(y)).sum::<usize>())
        .sum()
}
fn pairs(a: &[usize]) -> usize {
    (cross(a, a) - a.iter().filter(|x| *x % 2 == 1).count()) / 2
}
fn arcs(a: &[usize]) -> usize {
    cross(a, a) - a.len()
}

// Logarithmic derivative of the ordinary multiset product or the
// exponential generating series. Sign -1 denotes its reciprocal.
fn components(all: &[Int], labeled: bool, sign: i32) -> Result<Vec<Int>> {
    let mut c = vec![Int::zero()];
    let mut log = vec![Int::zero()];
    for n in 1..all.len() {
        if labeled {
            let mut v = sign * &all[n];
            for i in 1..n {
                v -= &c[i] * &all[n - i] * choose(n - 1, i - 1);
            }
            c.push(v);
        } else {
            let mut v = &all[n] * n;
            for i in 1..n {
                v -= &log[i] * &all[n - i];
            }
            log.push(v.clone());
            v *= sign;
            for (i, x) in c.iter().enumerate().skip(1) {
                if n % i == 0 {
                    v -= x * i;
                }
            }
            c.push(exact(v, &n.into())?);
        }
    }
    Ok(c)
}

// An invariant union of source components is a union of vertex cycles.
// In a digraph with at least one vertex the signed sum over all such
// unions vanishes. The free outward arcs give one bit per cross orbit.
// This computes the reciprocal SET series before taking components.
fn signed_sources(a: &[usize], memo: &mut HashMap<Vec<usize>, Int>, m: &mut Meter) -> Result<Int> {
    fn split(
        rest: &[usize],
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        memo: &mut HashMap<Vec<usize>, Int>,
        m: &mut Meter,
    ) -> Result<Int> {
        if rest.is_empty() {
            if right.is_empty() {
                return Ok(Int::zero());
            }
            m.spend(1 + right.len() * (right.len() + left.len()))?;
            // Every proper subpartition was evaluated at smaller order.
            let fixed = memo.get(left).ok_or("missing source subpartition")?;
            return Ok(fixed << (arcs(right) + cross(left, right)));
        }
        let count = rest.iter().take_while(|x| **x == rest[0]).count();
        let (l, r) = (left.len(), right.len());
        let mut v = Int::zero();
        for k in 0..=count {
            left.resize(l + k, rest[0]);
            right.resize(r + count - k, rest[0]);
            v += choose(count, k) * split(&rest[count..], left, right, memo, m)?;
        }
        left.truncate(l);
        right.truncate(r);
        Ok(v)
    }
    let v = -split(a, &mut vec![], &mut vec![], memo, m)?;
    m.reserve(64 + 8 * a.len() + v.bits() as usize / 8)?;
    memo.insert(a.to_vec(), v.clone());
    Ok(v)
}

const TOO_WIDE: &str = "cardinality exceeds exact output envelope";
// A period p divides a cycle length l. Repeating a p-bit word l/p
// times gives all subsets fixed by the p-th power. Subtract shorter
// periods, then combine independent cycles by gcd/lcm.
fn subset_orbits(a: &[usize], k: usize, m: &mut Meter) -> Result<usize> {
    let n = a.iter().sum::<usize>();
    if k > n {
        return Ok(0);
    }
    let k = k.min(n - k);
    type Periods = BTreeMap<usize, usize>;
    let mut dp = vec![Periods::new(); k + 1];
    dp[0].insert(1, 1);
    let start = m.live;
    let mut seen = 0;
    for &l in a {
        let mut next = vec![Periods::new(); k + 1];
        for r in 0..=l.min(k) {
            if r + n - l < k {
                continue;
            }
            let mut exact = Periods::new();
            for p in (1..=l).filter(|p| l % p == 0 && r % (l / p) == 0) {
                let all = usize::try_from(choose(p, r / (l / p))).map_err(|_| TOO_WIDE)?;
                let words = all
                    - exact
                        .iter()
                        .filter(|(d, _)| p % **d == 0)
                        .map(|(_, x)| x)
                        .sum::<usize>();
                if words == 0 {
                    continue;
                }
                exact.insert(p, words);
                for i in 0..=(k - r).min(seen) {
                    if k - i - r > n - seen - l {
                        continue;
                    }
                    for (&t, &count) in &dp[i] {
                        m.spend(1)?;
                        let g = t.gcd(&p);
                        let bin = next[i + r].entry(t / g * p);
                        if matches!(bin, std::collections::btree_map::Entry::Vacant(_)) {
                            m.reserve(32)?;
                        }
                        *bin.or_default() += count * (words / p) * g;
                    }
                }
            }
        }
        dp = next;
        seen += l;
        m.live = start + dp.iter().map(|t| t.len() * 32).sum::<usize>();
    }
    m.live = start;
    Ok(dp[k].values().sum())
}

fn cube(
    n: usize,
    axes: bool,
    flips: bool,
    colors: usize,
    values: bool,
    m: &mut Meter,
) -> Result<Int> {
    let points = 1u32.checked_shl(n as u32).ok_or(TOO_WIDE)? as usize;
    let bits = usize::BITS - (colors - 1).leading_zeros();
    m.reserve(
        points
            .checked_mul(bits as usize)
            .ok_or(TOO_WIDE)?
            .div_ceil(8)
            + n
            + colors,
    )?;
    let mut sum = Int::zero();
    let denom = classes(n, !axes, m, |a, w, m| {
        // For each axis cycle only the parity of its reversals matters.
        let groups = a
            .chunk_by(|x, y| x == y)
            .map(|r| (r[0], r.len()))
            .collect::<Vec<_>>();
        let mut odd = vec![0; groups.len()];
        loop {
            let mut weight = w.clone();
            if flips {
                weight <<= n - a.len();
            }
            let mut order = 1usize;
            for (&(l, r), &j) in groups.iter().zip(&odd) {
                weight *= choose(r, j);
                order = order.lcm(&(if j > 0 { 2 * l } else { l }));
            }
            m.spend(order)?;
            let mut periods: BTreeMap<usize, usize> = BTreeMap::new();
            for d in (1..=order).filter(|d| order % d == 0) {
                let mut fixed = 1usize;
                for (&(l, r), &j) in groups.iter().zip(&odd) {
                    let g = l.gcd(&d);
                    if j > 0 && d / g % 2 != 0 {
                        fixed = 0;
                        break;
                    }
                    fixed <<= g * r;
                }
                let smaller = periods
                    .iter()
                    .filter(|(t, _)| d % **t == 0)
                    .map(|(_, x)| x)
                    .sum::<usize>();
                if fixed > smaller {
                    periods.insert(d, fixed - smaller);
                }
            }
            classes(colors, !values, m, |b, u, m| {
                let mut term = &weight * u;
                for (&p, &points) in &periods {
                    let cycles = points / p;
                    m.spend(b.len() + cycles)?;
                    let choices = b.iter().filter(|l| p % **l == 0).sum::<usize>();
                    term *= Int::from(choices).pow(cycles as u32);
                }
                sum += term;
                Ok(())
            })?;
            let Some(i) = (0..groups.len()).find(|&i| flips && odd[i] < groups[i].1) else {
                break;
            };
            odd[..i].fill(0);
            odd[i] += 1;
        }
        Ok(())
    })?;
    let divisor = (denom << if flips { n } else { 0 })
        * if values {
            factorial(colors)
        } else {
            Int::one()
        };
    exact(sum, &divisor)
}
