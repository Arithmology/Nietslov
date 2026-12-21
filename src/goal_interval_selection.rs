//! Build the independence number of a translation-closed system of
//! forbidden triples one interval at a time. No arithmetic form assumed.
use super::{bits, spend, ResourceUsage, Result, Set};

pub(super) struct Family {
    n: usize,
    // At each displacement, mark every completion of a forbidden pair.
    third: Vec<Set>,
}

impl Family {
    pub(super) fn read(n: usize, triples: &[Set]) -> Option<Self> {
        let mut third = vec![0; n * n];
        for &s in triples {
            for i in bits(s) {
                for j in bits(s ^ (1 << i)) {
                    third[i * n + j] |= s ^ (1 << i) ^ (1 << j);
                }
            }
        }
        // Equivalence of the induced first and last n-1 labels implies
        // equivalence on every pair of equal-length subintervals.
        for i in 0..n - 1 {
            for j in 0..i {
                if ((third[i * n + j] << 1) ^ third[(i + 1) * n + j + 1])
                    & ((Set::MAX >> (128 - n)) & !1)
                    != 0
                {
                    return None;
                }
            }
        }
        Some(Self { n, third })
    }
    pub(super) fn maximum(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Set> {
        let n = self.n;
        usage.table((n * n + n + 1) * size_of::<Set>())?;
        spend(left, n * n)?;
        let mut gap = vec![0; n + 1];
        let mut positions = vec![0; n];
        let mut best = 1;
        let mut size = 1;
        for end in 1..n {
            // Adding one vertex can raise the optimum by at most one.
            // If it does, every improved set contains both endpoints.
            let high = 1u128 << end;
            let available = (high - 2) & !self.third[end];
            positions[size] = end;
            let mut s = Search {
                gap: &gap[..=size],
                positions: &mut positions[..=size],
                family: self,
                end,
                left,
            };
            if s.extend(1, available)? {
                size += 1;
                best = positions[..size].iter().fold(0, |mask, &i| mask | (1 << i));
                gap[size] = end;
            }
        }
        Ok(best)
    }
}

struct Search<'a> {
    family: &'a Family,
    gap: &'a [usize],
    positions: &'a mut [usize],
    end: usize,
    left: &'a mut usize,
}
impl Search<'_> {
    fn extend(&mut self, level: usize, mut available: Set) -> Result<bool> {
        let k = self.positions.len();
        if level == k - 1 {
            return Ok(true);
        }
        spend(self.left, level + 1)?;
        // The least possible span of t chosen vertices is already
        // known for every t below k. Apply it to every selected suffix.
        let min = self.positions[..level]
            .iter()
            .zip(self.gap[2..=level + 1].iter().rev())
            .map(|(x, g)| x + g)
            .max()
            .unwrap();
        let max = self.end - self.gap[k - level];
        if min > max {
            return Ok(false);
        }
        available &= Set::MAX << min;
        let candidates = available & ((1u128 << (max + 1)) - 1);
        for b in bits(candidates) {
            spend(self.left, level + 1)?;
            available ^= 1u128 << b;
            let row = &self.family.third[b * self.family.n..];
            let mut blocked = row[self.end];
            for &i in &self.positions[..level] {
                blocked |= row[i];
            }
            self.positions[level] = b;
            if self.extend(level + 1, available & !blocked)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
