//! Factor a homogeneous sum by a prime that isolates one summand.
//! Equal differences and sums meet in disjoint intervals of their value.
use super::{HashMap, Result, Term, EXHAUSTED, OVERFLOW};
use crate::goal::ResourceUsage;

pub(super) struct Split {
    prime: usize,
    exponent: u32,
    modulus: i128,
    weights: [i128; 4],
}

impl Split {
    pub(super) fn new(terms: &[Term], lower: &[i128]) -> Option<Self> {
        let &[t, a, b, c] = terms else { return None };
        let k = t.2;
        if lower[t.0] > 1 || [a, b, c].iter().any(|&(i, _, e)| e != k || lower[i] != 1) {
            return None;
        }
        let weights = [t.1, a.1, b.1, c.1];
        // Nonzero k-th powers are 1 mod p if p-1 divides k. At the
        // minimum some base is a unit (otherwise divide all four by p).
        // With p > 3 the number of units on the left must therefore be 1.
        let prime = (4..=k as usize + 1).rev().find(|&p| {
            let m = p as i128;
            k as usize % (p - 1) == 0
                && (2..=p.isqrt()).all(|i| p % i != 0)
                && t.1 % m != 0
                && weights.iter().all(|w| w % m == t.1 % m)
        })?;
        Some(Self {
            prime,
            exponent: k,
            modulus: (prime as i128).checked_pow(k)?,
            weights,
        })
    }

    pub(super) fn search(
        &self,
        first: i128,
        cap: i128,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Option<[i128; 4]>> {
        if cap < self.prime as i128 {
            // Two positive inputs must be multiples of the prime.
            charge(left, 1)?;
            return Ok(None);
        }
        let n = u32::try_from(cap).map_err(|_| OVERFLOW)? as usize;
        let size = n.checked_add(1).ok_or(OVERFLOW)?;
        let base = size
            .checked_mul(size_of::<i128>() + 2 * size_of::<u32>())
            .ok_or(OVERFLOW)?;
        usage.table(base)?;
        charge(left, n)?;
        cap.checked_pow(self.exponent)
            .and_then(|v| v.checked_mul(*self.weights.iter().max().unwrap()))
            .ok_or(OVERFLOW)?;
        let powers: Vec<_> = (0..=cap).map(|v| v.pow(self.exponent)).collect();
        let mut best = None;
        // For even exponents, mod 4 can independently force an odd target.
        let odd =
            self.weights[0] % 2 != 0 && self.weights.iter().all(|w| w % 4 == self.weights[0] % 4);
        for z in 1..4 {
            if self.weights[1..z].contains(&self.weights[z]) {
                continue;
            }
            let [x, y] = match z {
                1 => [2, 3],
                2 => [1, 3],
                _ => [1, 2],
            };
            let [d, _, b, c] = [0, x, y, z].map(|i| self.weights[i]);
            // With X=p*u and Y=p*v, c*Z^k = d*T^k mod p^k.
            // Each cursor walks only earlier Z in the required class.
            charge(left, n)?;
            let mut prev = vec![0u32; size];
            let mut cursor = vec![0u32; size];
            let mut tables = usage.tables();
            tables.reserve(base)?;
            let mut last = HashMap::new();
            for i in 1..=n {
                if i % self.prime == 0 {
                    continue;
                }
                let v = powers[i];
                if i >= first as usize && (!odd || i % 2 == 1) {
                    cursor[i] = last.get(&(d * v % self.modulus)).copied().unwrap_or(0);
                }
                let head = last.entry(c * v % self.modulus);
                if matches!(head, std::collections::hash_map::Entry::Vacant(_)) {
                    tables.reserve(size_of::<(i128, u32)>())?;
                }
                prev[i] = std::mem::replace(head.or_default(), i as u32);
            }
            drop(last);
            let m = n / self.prime;
            let stored = base
                .checked_add(m.checked_mul(size_of::<i128>()).ok_or(OVERFLOW)?)
                .ok_or(OVERFLOW)?;
            let mut index = Index::new(stored, n, usage)?;
            charge(left, m)?;
            let right: Vec<_> = (1..=m).map(|j| b * powers[j * self.prime]).collect();
            let join = Join {
                split: self,
                powers: &powers,
                right: &right,
                axes: [x, y, z],
            };
            let max = d * powers[n];
            // Estimate pairs per interval from the modulus. A full table
            // merely splits one interval into batches, never discards a row.
            let parts =
                (cap * cap * self.exponent as i128 / 2 / self.modulus / index.limit as i128).max(1);
            let step = (max / parts).saturating_add(1);
            let mut lo = 0i128;
            while lo < max {
                let hi = lo.saturating_add(step).min(max);
                charge(left, n - first as usize + 1)?;
                for t in first as usize..=n {
                    let mut w = cursor[t] as usize;
                    while w != 0 {
                        let delta = d * powers[t] - c * powers[w];
                        if delta > hi {
                            break;
                        }
                        charge(left, 1)?;
                        if delta > lo {
                            index.insert(delta, t as u32, w as u32);
                            if index.rows.len() == index.limit {
                                join.probe(&mut index, lo, hi, left, &mut best)?;
                            }
                        }
                        w = prev[w] as usize;
                    }
                    cursor[t] = w as u32;
                }
                join.probe(&mut index, lo, hi, left, &mut best)?;
                // Every unseen positive difference exceeds hi. No target
                // whose entire value is covered can improve the incumbent.
                if best.is_some_and(|r| d * powers[r[0] as usize] <= hi) {
                    break;
                }
                lo = hi;
            }
        }
        Ok(best.map(|[d, c, a, b]| [d, a, b, c]))
    }
}

struct Join<'a> {
    split: &'a Split,
    powers: &'a [i128],
    right: &'a [i128],
    axes: [usize; 3],
}

impl Join<'_> {
    fn probe(
        &self,
        index: &mut Index,
        lo: i128,
        hi: i128,
        left: &mut usize,
        best: &mut Option<[i128; 4]>,
    ) -> Result<()> {
        if index.rows.is_empty() {
            return Ok(());
        }
        let [x, y, z] = self.axes;
        let weights = self.split.weights;
        let [d, a, b, c] = [0, x, y, z].map(|i| weights[i]);
        let m = self.right.len();
        charge(left, m)?;
        // Both interval endpoints move only down as the first term grows.
        let (mut begin, mut end) = (m, m);
        for i in 1..=m {
            let u = i * self.split.prime;
            let ax = a * self.powers[u];
            if ax >= hi {
                break;
            }
            while end > 0 && self.right[end - 1] > hi - ax {
                end -= 1;
            }
            while begin > 0 && self.right[begin - 1] > lo - ax {
                begin -= 1;
            }
            let start = if a == b { begin.max(i - 1) } else { begin };
            if end <= start {
                continue;
            }
            charge(left, end - start)?;
            for (j, &by) in self.right[start..end].iter().enumerate() {
                let sum = ax + by;
                let (bucket, bit) = index.key(sum);
                if index.bits[bucket] & bit == 0 {
                    continue;
                }
                let mut hit = index.links[bucket];
                while hit != 0 {
                    charge(left, 1)?;
                    let [t, w, next] = index.rows[hit as usize - 1];
                    if d * self.powers[t as usize] - c * self.powers[w as usize] == sum {
                        let mut row = [0i128; 4];
                        row[0] = t as i128;
                        row[x] = u as i128;
                        row[y] = ((start + j + 1) * self.split.prime) as i128;
                        row[z] = w as i128;
                        // The generic product checks the suffix before the
                        // prefix. Canonicalize only interchangeable terms.
                        for (i, j) in [(3, 1), (3, 2), (1, 2)] {
                            if weights[i] == weights[j] && row[i] > row[j] {
                                row.swap(i, j);
                            }
                        }
                        let key = [row[0], row[3], row[1], row[2]];
                        *best = Some(best.map_or(key, |old| old.min(key)));
                    }
                    hit = next;
                }
            }
        }
        index.clear();
        Ok(())
    }
}

#[inline]
fn charge(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    Ok(())
}

// The bitmap is only a negative filter. All collisions retain both
// coordinates and must pass an exact integer comparison before use.
struct Index {
    bits: Vec<u32>,
    links: Vec<u32>,
    rows: Vec<[u32; 3]>,
    limit: usize,
    shift: u32,
}
impl Index {
    fn new(base: usize, n: usize, usage: &mut ResourceUsage) -> Result<Self> {
        let width = size_of::<[u32; 5]>();
        usage.table(base.checked_add(width).ok_or(OVERFLOW)?)?;
        let room = (usage.limits.table_bytes - base) / width;
        // Keep the index linear in the box width. More intervals absorb
        // small allowances, including an index with just one slot.
        let limit = 1usize << room.min(n.saturating_mul(2)).min(u32::MAX as usize).ilog2();
        usage.table(base.checked_add(width * limit).ok_or(OVERFLOW)?)?;
        Ok(Self {
            bits: vec![0; limit],
            links: vec![0; limit],
            rows: Vec::with_capacity(limit),
            limit,
            shift: 64 - 5 - limit.ilog2(),
        })
    }
    #[inline]
    fn key(&self, v: i128) -> (usize, u32) {
        let k = (v as u64).wrapping_mul(0x9e3779b97f4a7c15) >> self.shift;
        ((k >> 5) as usize, 1 << (k & 31))
    }
    fn insert(&mut self, v: i128, t: u32, z: u32) {
        let (i, bit) = self.key(v);
        self.bits[i] |= bit;
        self.rows.push([t, z, self.links[i]]);
        self.links[i] = self.rows.len() as u32;
    }
    fn clear(&mut self) {
        self.rows.clear();
        self.bits.fill(0);
        self.links.fill(0);
    }
}
