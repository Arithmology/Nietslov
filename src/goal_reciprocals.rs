//! Count a symmetric positive reciprocal sum by successive exact sections.
//! The state is a reduced fraction, the last coordinate and its run length.
use super::{Answer, Result};
use crate::goal::resources::{Credit, Pool};
use crate::goal::ResourceUsage;
use num_integer::Integer;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const LIMIT: &str = "reciprocal arithmetic limit";
const EXHAUSTED: &str = "budget exhausted";

#[derive(Clone, Copy)]
struct State {
    m: u64,
    n: u64,
    last: u64,
    run: u64,
    weight: u64,
}

impl State {
    fn append(self, d: u64) -> Result<Self> {
        let p = self.m.checked_mul(d).ok_or(LIMIT)? - self.n;
        let q = self.n.checked_mul(d).ok_or(LIMIT)?;
        let g = p.gcd(&q);
        let run = if d == self.last { self.run + 1 } else { 1 };
        Ok(Self {
            m: p / g,
            n: q / g,
            last: d,
            run,
            weight: self.weight / run,
        })
    }

    // One representative per orbit. Equal runs contribute reciprocal factorials.
    fn weight(self, v: u64) -> u64 {
        let same = self.m as u128 * self.last as u128 == self.n as u128 + v as u128;
        let run = if same { self.run + 1 } else { 1 };
        let weight = self.weight / run;
        if v == self.n {
            weight / (run + 1)
        } else {
            weight
        }
    }
}

#[derive(Default)]
struct Join {
    factors: Vec<(u64, u32)>,
    divisors: [Vec<u128>; 2],
    heads: Vec<usize>,
    links: Vec<(u64, usize)>,
    peak: usize,
    lane: usize,
    workers: usize,
}

fn factor(mut x: u64, factors: &mut Vec<(u64, u32)>, left: &mut Credit) -> Result<()> {
    let mut p = 2;
    while p <= x / p {
        left.spend(1)?;
        if x % p == 0 {
            let e = factors.len();
            factors.push((p, 0));
            while x % p == 0 {
                factors[e].1 += 1;
                x /= p;
            }
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if x > 1 {
        factors.push((x, 1));
    }
    Ok(())
}

#[inline]
fn residue(a: u64, b: u128, m: u64) -> u64 {
    if let Ok(b) = u64::try_from(b) {
        if let Some(x) = a.checked_mul(b) {
            return x % m;
        }
    }
    ((a as u128 * (b % m as u128)) % m as u128) as u64
}

impl Join {
    // At m/n = 1/x + 1/y, (mx-n)(my-n) = n². A divisor v of n² is the
    // smaller factor iff v <= n. Coprimality makes one congruence sufficient.
    fn pair(&mut self, s: State, base: u64, left: &mut Credit, bytes: usize) -> Result<u128> {
        let State { m, n, last, .. } = s;
        let lo = (m as u128 * last as u128).saturating_sub(n as u128).max(1);
        if lo > n as u128 {
            return Ok(0);
        }
        let start = (last as u128).max(n as u128 / m as u128 + 1);
        let end = 2 * n as u128 / m as u128;
        if start > end {
            return Ok(0);
        }
        let direct = |left: &mut Credit| -> Result<u128> {
            let steps = usize::try_from(end - start + 1).map_err(|_| EXHAUSTED)?;
            left.spend(steps)?;
            let square = n as u128 * n as u128;
            let mut total = 0;
            for x in start..=end {
                let v = m as u128 * x - n as u128;
                if square % v == 0 {
                    total += s.weight(v as u64) as u128;
                }
            }
            Ok(total)
        };
        // For short sections the original coordinate is cheaper.
        if end - start < n.ilog2() as u128 {
            return direct(left);
        }
        let a = base.gcd(&n);
        self.factors.clear();
        factor(a, &mut self.factors, left)?;
        factor(n / a, &mut self.factors, left)?;
        self.factors.sort_unstable_by_key(|x| x.0);
        let mut sides = [1u64; 2];
        let mut sizes = [1usize; 2];
        let mut groups = 0;
        for i in 0..self.factors.len() {
            let (p, e) = self.factors[i];
            if groups > 0 && self.factors[groups - 1].0 == p {
                self.factors[groups - 1].1 += e;
            } else {
                self.factors[groups] = (p, e);
                groups += 1;
            }
        }
        self.factors.truncate(groups);
        self.factors
            .sort_unstable_by_key(|&(_, e)| std::cmp::Reverse(e));
        let mut mask = 0u64;
        for (i, &(p, e)) in self.factors.iter().enumerate() {
            let k = usize::from(sizes[0] > sizes[1]);
            sides[k] *= p.pow(e);
            sizes[k] *= 2 * e as usize + 1;
            mask |= (k as u64) << i;
        }
        if m == 1 && lo == 1 {
            let all = sizes[0] * sizes[1];
            let mut total = (all / 2) as u128 * s.weight as u128 + s.weight(n) as u128;
            if last.checked_sub(1) == Some(n) && n != 1 {
                total -= (s.weight - s.weight(1)) as u128;
            }
            return Ok(total);
        }
        let work = sizes[0] + sizes[1];
        let k = usize::from(sizes[0] > sizes[1]);
        let slots = sizes[k].next_power_of_two();
        let storage = 16 * work + 8 * slots + 16 * sizes[k];
        if storage > bytes || end - start < work as u128 {
            return direct(left);
        }
        self.peak = self.peak.max(storage);
        left.spend(work)?;
        for v in &mut self.divisors {
            v.clear();
            v.push(1);
        }
        for (i, &(p, e)) in self.factors.iter().enumerate() {
            let out = &mut self.divisors[((mask >> i) & 1) as usize];
            let count = out.len() * 2 * e as usize;
            for j in 0..count {
                out.push(out[j] * p as u128);
            }
        }
        // Split n=P Q into coprime blocks. For v=x*y, x|P² and y|Q²,
        // v = -n mod m iff Q*x = -P*(Q²/y) mod m. The reversed list of
        // divisors gives all complements without division.
        let (p, q) = (sides[k], sides[1 - k]);
        let (xs, ys) = (&self.divisors[k], &self.divisors[1 - k]);
        self.heads.clear();
        self.heads.resize(slots, usize::MAX);
        self.links.clear();
        for (i, &x) in xs.iter().enumerate() {
            let key = residue(q, x, m);
            let slot = key as usize & (slots - 1);
            self.links.push((key, self.heads[slot]));
            self.heads[slot] = i;
        }
        let mut total = 0;
        let neg = m - p % m;
        for (&y, &z) in ys.iter().zip(ys.iter().rev()) {
            let key = residue(neg, z, m);
            let mut i = self.heads[key as usize & (slots - 1)];
            while i != usize::MAX {
                left.spend(1)?;
                let (r, next) = self.links[i];
                if key == r {
                    let v = xs[i] * y;
                    if v >= lo && v <= n as u128 {
                        total += s.weight(v as u64) as u128;
                    }
                }
                i = next;
            }
        }
        Ok(total)
    }

    fn visit(&mut self, s: State, k: usize, left: &mut Credit, bytes: usize) -> Result<u128> {
        let State { m, n, last, .. } = s;
        // For k>1 the least d satisfies 1/d < m/n <= k/d.
        let first = last.max((n / m).checked_add(1).ok_or(LIMIT)?);
        let end = n.checked_mul(k as u64).ok_or(LIMIT)? / m;
        let mut sum = 0u128;
        // Interleave the last free coordinate to balance wide and narrow sections.
        let (offset, stride) = if k == 3 {
            (self.lane, self.workers)
        } else {
            (0, 1)
        };
        for d in (first..=end).skip(offset).step_by(stride) {
            left.spend(1)?;
            let child = s.append(d)?;
            let v = if k == 3 {
                self.pair(child, n, left, bytes)?
            } else {
                self.visit(child, k - 1, left, bytes)?
            };
            sum = sum.checked_add(v).ok_or(LIMIT)?;
        }
        Ok(sum)
    }
}

pub(super) fn count(
    k: usize,
    m: u64,
    n: u64,
    left: &mut usize,
    usage: &mut ResourceUsage,
) -> Result<Answer> {
    let weight = (1..=k as u64)
        .try_fold(1u64, u64::checked_mul)
        .ok_or(LIMIT)?;
    let s = State {
        m,
        n,
        last: 0,
        run: 0,
        weight,
    };
    *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
    let workers = usage.limits.parallelism(*left);
    usage.workers_used = workers;
    let peak = AtomicUsize::new(0);
    let bytes = usage.limits.table_bytes / workers;
    let result = Pool::run(workers, left, |lane, credit| {
        let mut join = Join {
            lane,
            workers,
            ..Join::default()
        };
        let r = join.visit(s, k, credit, bytes);
        peak.fetch_add(join.peak, Relaxed);
        r
    });
    usage.table(peak.into_inner())?;
    Ok(Answer::Count {
        count: result?.to_string(),
    })
}
