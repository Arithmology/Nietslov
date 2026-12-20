//! Evaluate the two independent blocks once. Each retained block supplies
//! the height, shift and interaction for every completion of its mate.
use super::{Answer, Plan, Poly, ResourceUsage, Result, EXHAUSTED, OVERFLOW};
use crate::goal::resources::Pool;
use std::cmp::Ordering;

struct Row {
    height: i64,
    shift: i64,
    feature: i64,
    offset: u32,
    min: u16,
    max: u16,
}
fn eval(p: &Poly, x: &[u16], square: bool) -> Result<i64> {
    let mut total = 0i128;
    for (m, c) in p {
        let mut v = *c;
        for (&a, &k) in x.iter().zip(m) {
            v = v
                .checked_mul(
                    (a as i128)
                        .checked_pow(k as u32 * if square { 2 } else { 1 })
                        .ok_or(OVERFLOW)?,
                )
                .ok_or(OVERFLOW)?;
        }
        total = total.checked_add(v).ok_or(OVERFLOW)?;
    }
    total.try_into().map_err(|_| OVERFLOW.into())
}

struct Kernel {
    constant: i64,
    interaction: i64,
    scale: u64,
    divisor: u64,
    square: bool,
    max: u64,
}

// A floating estimate chooses a nearby candidate only. The adjacent
// integer squares certify both endpoints, including exact tangencies.
#[inline]
fn root(v: u128, estimate: f64) -> u64 {
    let a = estimate.sqrt() as u64;
    let sq = |x: u64| x as u128 * x as u128;
    if sq(a) <= v && sq(a + 1) > v {
        a
    } else {
        v.isqrt() as u64
    }
}

impl Kernel {
    fn new(plan: &Plan, rows: &[Row]) -> Result<Self> {
        // Bound all hot-loop arithmetic once, using absolute values.
        let mut h = 0i128;
        let mut s = 0i128;
        let mut f = 0i128;
        for r in rows {
            h = h.max(r.height as i128);
            s = s.max((r.shift as i128).abs());
            f = f.max((r.feature as i128).abs());
        }
        let max = i64::MAX as i128;
        let disc = h
            .checked_mul(h)
            .and_then(|v| v.checked_mul(plan.scale))
            .ok_or(OVERFLOW)?;
        if disc > max * max {
            return Err(OVERFLOW.into());
        }
        let center = plan
            .interaction
            .checked_abs()
            .and_then(|v| v.checked_mul(f))
            .and_then(|v| v.checked_mul(f))
            .and_then(|v| v.checked_add(2 * s))
            .and_then(|v| v.checked_add(plan.constant.checked_abs()?))
            .ok_or(OVERFLOW)?;
        if center > max - disc.isqrt() {
            return Err(OVERFLOW.into());
        }
        Ok(Self {
            constant: plan.constant.try_into().map_err(|_| OVERFLOW)?,
            interaction: plan.interaction.try_into().map_err(|_| OVERFLOW)?,
            scale: plan.scale.try_into().map_err(|_| OVERFLOW)?,
            divisor: plan.divisor.try_into().map_err(|_| OVERFLOW)?,
            square: plan.square,
            max: plan.max as u64,
        })
    }
    #[inline]
    fn interval(&self, x: &Row, y: &Row) -> (u16, u16) {
        let center = self.constant + x.shift + y.shift + self.interaction * x.feature * y.feature;
        let disc = self.scale as u128 * x.height as u128 * y.height as u128;
        let approx = self.scale as f64 * x.height as f64 * y.height as f64;
        let rad = root(disc - 1, approx - 1.0) as i64;
        let endpoint = |v: i64| {
            let b = (v.max(0) as u64) / self.divisor;
            self.max.min(if self.square {
                root(b as u128, b as f64)
            } else {
                b
            }) as u16
        };
        // Open lower endpoint, closed upper endpoint.
        (
            endpoint(center.saturating_sub(rad).saturating_sub(1)),
            endpoint(center + rad),
        )
    }
}

// Order by descending first coordinate, then ascending remaining
// coordinates. At the first appearance of the final free coordinate,
// only equality can require a look at the rest of the comparison.
fn clip(x: &mut [u16], group: &[Vec<usize>], mut lo: u16, mut hi: u16) -> u16 {
    let z = x.len() - 1;
    'next: for g in group {
        for (i, &j) in g.iter().enumerate() {
            if i == j {
                continue;
            }
            if j == z {
                x[z] = x[i];
                let loses = (i + 1..x.len())
                    .map(|k| x[k].cmp(&x[g[k]]))
                    .find(|o| *o != Ordering::Equal)
                    == Some(Ordering::Greater);
                if i == 0 {
                    hi = hi.min(x[i] - u16::from(loses));
                } else {
                    lo = lo.max(x[i] - u16::from(!loses));
                }
                if lo >= hi {
                    return 0;
                }
                continue 'next;
            }
            if x[i] != x[j] {
                if (x[i] > x[j]) == (i == 0) {
                    continue 'next;
                }
                return 0;
            }
        }
    }
    hi - lo
}

impl Plan {
    pub(in crate::goal::input::factored) fn count(
        &self,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let n = self.group[0].len();
        let k = n / 2 - 1;
        let count = self.max.pow(k as u32);
        *left = left.checked_sub(count + self.setup).ok_or(EXHAUSTED)?;
        let mut rows = Vec::new();
        let mut labels = Vec::new();
        let mut point = vec![0u16; k];
        let mut table = usage.tables();
        for mut i in 0..count {
            for x in &mut point {
                *x = (i % self.max + 1) as u16;
                i /= self.max;
            }
            let height = eval(&self.guard, &point, self.square)?;
            if height <= 0 {
                continue;
            }
            table.reserve(size_of::<Row>() + k * size_of::<u16>())?;
            rows.push(Row {
                height,
                shift: eval(&self.shift, &point, self.square)?,
                feature: eval(&self.feature, &point, self.square)?,
                offset: labels.len().try_into().map_err(|_| OVERFLOW)?,
                min: *point.iter().min().unwrap(),
                max: *point.iter().max().unwrap(),
            });
            labels.extend_from_slice(&point);
        }
        rows.sort_unstable_by_key(|r| r.min);
        let kernel = Kernel::new(self, &rows)?;
        let get = |r: &Row| &labels[r.offset as usize..r.offset as usize + k];
        let tail = |x: &Row| &rows[rows.partition_point(|r| r.min < x.min)..];
        // The stabilizer is transitive on the middle positions. Only
        // prefixes with a smallest middle value first need to be visited.
        let cost: usize = rows
            .iter()
            .filter(|x| get(x)[0] == x.min)
            .map(|x| tail(x).len())
            .try_fold(0usize, usize::checked_add)
            .ok_or(OVERFLOW)?;
        if cost > *left {
            usage.required_work =
                Some((cost as u128 + (usage.limits.work - *left) as u128).to_string());
            return Err(EXHAUSTED.into());
        }
        let workers = usage.limits.parallelism(*left);
        usage.workers_used = workers;
        let max = self.max as u16;
        let tied: Vec<_> = self
            .group
            .iter()
            .filter(|g| g[0] == n - 1 && g[1] == 1)
            .collect();
        let result = Pool::run(workers, left, |lane, credit| {
            let mut tuple = vec![max; n];
            let mut sum = 0u128;
            for x in rows.iter().skip(lane).step_by(workers) {
                let a = get(x);
                if a[0] != x.min {
                    continue;
                }
                let unique = a[1..].iter().all(|&v| v > x.min) && x.max < max;
                let ys = tail(x);
                credit.spend(ys.len())?;
                tuple[1..k + 1].copy_from_slice(a);
                for y in ys {
                    let (lo, hi) = kernel.interval(x, y);
                    if hi <= lo {
                        continue;
                    }
                    if unique && y.min > x.min && y.max < max {
                        // Only the final endpoint could tie the maximum.
                        // A competitor must also preserve the unique minimum.
                        let mut end = hi;
                        if hi == max && !tied.is_empty() {
                            tuple[k + 1..n - 1].copy_from_slice(get(y));
                            tuple[n - 1] = max;
                            for g in &tied {
                                if (2..n)
                                    .map(|i| tuple[i].cmp(&tuple[g[i]]))
                                    .find(|o| *o != Ordering::Equal)
                                    == Some(Ordering::Greater)
                                {
                                    end -= 1;
                                    break;
                                }
                            }
                        }
                        sum += (end - lo) as u128;
                    } else {
                        tuple[k + 1..n - 1].copy_from_slice(get(y));
                        sum += clip(&mut tuple, &self.group, lo, hi) as u128;
                    }
                }
            }
            Ok(sum)
        })?;
        Ok(Answer::Count {
            count: result.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_endpoints_despite_rounding() {
        for a in [1u128, 27, (1 << 53) + 27, i64::MAX as u128 - 1] {
            for n in [a * a - 1, a * a, a * a + 1] {
                assert_eq!(root(n, n as f64) as u128, n.isqrt());
            }
        }
    }

    #[test]
    fn lexicographic_interval_matches_pointwise_comparison() {
        // Test even permutations outside the accelerated class. Include
        // changes at the first and last position and all equality suffixes.
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    if i == j || j == k || i == k {
                        continue;
                    }
                    let p = vec![i, j, k, 6 - i - j - k];
                    for b in 1..=4 {
                        for c in 1..=4 {
                            let mut v = [4, b, c, 0];
                            let count = (1..=4)
                                .filter(|&z| {
                                    v[3] = z;
                                    let key = |i: usize| if i == 0 { 5 - v[i] } else { v[i] };
                                    let other =
                                        |i: usize| if i == 0 { 5 - v[p[i]] } else { v[p[i]] };
                                    (0..4).map(key).le((0..4).map(other))
                                })
                                .count();
                            assert_eq!(
                                clip(&mut v, std::slice::from_ref(&p), 0, 4) as usize,
                                count
                            );
                        }
                    }
                }
            }
        }
    }
}
