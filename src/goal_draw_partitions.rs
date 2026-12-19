//! Search disjoint covers. Build an index local to each first partition
//! so repeated tests of intersection need only a few machine words.
use super::{charge, points, relative, Draw, Result, Set, Shape, EXHAUSTED, MAX_POINTS, WIDTH};
use crate::goal::ResourceUsage;
use std::sync::{
    atomic::{AtomicUsize, Ordering::Relaxed},
    Condvar, Mutex,
};

// Reserve work in batches. A worker waiting for the last few units must
// let its peers return unused credit before concluding that search failed.
struct Pool {
    // Unallocated units and workers with an outstanding allocation.
    state: Mutex<(usize, usize)>,
    changed: Condvar,
}
struct Credit<'a> {
    pool: &'a Pool,
    units: usize,
    active: bool,
}
impl Credit<'_> {
    #[inline]
    fn spend(&mut self, n: usize) -> Result<()> {
        if self.units < n {
            self.refill(n)?;
        }
        self.units -= n;
        Ok(())
    }
    #[cold]
    fn refill(&mut self, n: usize) -> Result<()> {
        let mut state = self.pool.state.lock().unwrap();
        state.0 += self.units;
        self.units = 0;
        if self.active {
            state.1 -= 1;
            self.active = false;
        }
        self.pool.changed.notify_all();
        if n == 0 {
            return Ok(());
        }
        while state.0 < n {
            if state.1 == 0 {
                return Err(EXHAUSTED.into());
            }
            state = self.pool.changed.wait(state).unwrap();
        }
        self.units = state.0.min(n.max(65536));
        state.0 -= self.units;
        state.1 += 1;
        self.active = true;
        Ok(())
    }
}
impl Drop for Credit<'_> {
    fn drop(&mut self) {
        let _ = self.refill(0);
    }
}

// A leaf of the partition search with both covers held in their
// specified roles. The full search also counts their transposes.
#[derive(Debug)]
pub(super) struct Pair {
    pub(super) rows: Vec<Set>,
    pub(super) cols: Vec<Set>,
    pub(super) count: u128,
}

// The outer index chooses an unordered partition by always covering the
// least unused point next. The intersection of the single-hit lists
// gives all possible transversals before the second search.
pub(super) struct Catalog<'a> {
    draw: &'a Draw,
    masks: &'a [Set],
    contains: Vec<Vec<u64>>,
    apart: Vec<Vec<u64>>,
    once: Vec<Vec<u64>>,
}
impl<'a> Catalog<'a> {
    pub(super) fn new(
        draw: &'a Draw,
        masks: &'a [Set],
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Self> {
        let len = masks.len();
        let words = len.div_ceil(64);
        // All masks and the three bit matrices are live during counting.
        let bytes = (2 * len + draw.xs.len())
            .checked_mul(size_of::<Vec<u64>>() + words * size_of::<u64>())
            .and_then(|b| b.checked_add(size_of_val(masks)))
            .ok_or("table size overflow")?;
        let cost = len.checked_mul(len).ok_or("catalog size overflow")?;
        if *left < cost {
            charge(left, cost)?;
        }
        usage.table(bytes)?;
        *left -= cost;
        let mut contains = vec![vec![0; words]; draw.xs.len()];
        let mut apart = vec![vec![0; words]; len];
        let mut once = apart.clone();
        for (i, &s) in masks.iter().enumerate() {
            let w = i / 64;
            let bit = 1u64 << (i % 64);
            for p in points(s) {
                contains[p][w] |= bit
            }
            for (j, &t) in masks.iter().enumerate() {
                if s & t == 0 {
                    apart[j][w] |= bit
                }
                if (s & t).is_power_of_two() {
                    once[j][w] |= bit
                }
            }
        }
        Ok(Self {
            draw,
            masks,
            contains,
            apart,
            once,
        })
    }

    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<u128> {
        let jobs: Vec<_> = self
            .masks
            .iter()
            .enumerate()
            .filter(|(_, s)| **s & 1 != 0)
            .map(|(i, _)| i)
            .collect();
        let cursor = AtomicUsize::new(0);
        let pool = Pool {
            state: Mutex::new((*left, 0)),
            changed: Condvar::new(),
        };
        let worker = || -> Result<u128> {
            let mut total = 0;
            let mut credit = Credit {
                pool: &pool,
                active: false,
                units: 0,
            };
            let mut chosen = Vec::with_capacity(self.draw.xs.len() / self.draw.width);
            while let Some(&j) = jobs.get(cursor.fetch_add(1, Relaxed)) {
                chosen.push(j);
                total += self.first::<false>(&mut chosen, self.masks[j], &mut credit, &mut None)?;
                chosen.pop();
            }
            Ok(total)
        };
        let workers = if usage.limits.workers.is_none() && *left < 1_000_000 {
            1
        } else {
            std::thread::available_parallelism()
                .map_or(1, |v| v.get())
                .min(usage.limits.workers.map_or(usize::MAX, |v| v.get()))
                .min(jobs.len().max(1))
        };
        usage.workers_used = workers;
        let result = if workers == 1 {
            worker()
        } else {
            std::thread::scope(|scope| {
                let jobs: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
                jobs.into_iter()
                    .map(|j| j.join().unwrap())
                    .sum::<Result<u128>>()
            })
        };
        *left = if result.as_ref().err().map(String::as_str) == Some(EXHAUSTED) {
            0
        } else {
            pool.state.into_inner().unwrap().0
        };
        result
    }

    pub(super) fn first_pair(&self, budget: usize) -> Result<Pair> {
        let pool = Pool {
            state: Mutex::new((budget, 0)),
            changed: Condvar::new(),
        };
        let mut credit = Credit {
            pool: &pool,
            units: 0,
            active: false,
        };
        let mut sample = None;
        self.first::<true>(&mut Vec::new(), 0, &mut credit, &mut sample)?;
        sample.ok_or_else(|| "no contributing pair".into())
    }

    // Keep stack scratch on the common path. For a wider intersection
    // every candidate takes one point per row, at most WIDTH^WIDTH.
    #[cold]
    fn wide<const SAMPLE: bool>(
        &self,
        chosen: &[usize],
        left: &mut Credit,
        sample: &mut Option<Pair>,
    ) -> Result<u128> {
        const WORDS: usize = WIDTH.pow(WIDTH as u32).div_ceil(64);
        let rows: Vec<_> = chosen.iter().map(|&i| self.masks[i]).collect();
        let sets: Vec<_> = self
            .masks
            .iter()
            .copied()
            .filter(|s| rows.iter().all(|r| (r & s).is_power_of_two()))
            .collect();
        left.spend(sets.len())?;
        second::<WORDS, SAMPLE>(self.draw.shape, &rows, &sets, left, sample)
    }

    // SAMPLE is a separate monomorphization. It stops at the first
    // nonzero leaf in catalog order. Ordinary counts never collect traces.
    fn first<const SAMPLE: bool>(
        &self,
        chosen: &mut Vec<usize>,
        used: Set,
        left: &mut Credit,
        sample: &mut Option<Pair>,
    ) -> Result<u128> {
        left.spend(1)?;
        if used.count_ones() as usize == self.draw.xs.len() {
            if matches!(self.draw.shape, Shape::OneCover) {
                return Ok(1);
            }
            let mut list = [0u32; 256];
            let mut len = 0;
            for w in 0..self.once[0].len() {
                let mut bits = chosen.iter().fold(!0, |mask, &i| mask & self.once[i][w]);
                while bits != 0 {
                    let j = w * 64 + bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    if len == list.len() {
                        return self.wide::<SAMPLE>(chosen, left, sample);
                    }
                    list[len] = self.masks[j];
                    len += 1;
                }
            }
            left.spend(len)?;
            if len < chosen.len() {
                return Ok(0);
            }
            let mut rows = [0; WIDTH];
            for (r, &j) in chosen.iter().enumerate() {
                rows[r] = self.masks[j];
            }
            let rows = &rows[..chosen.len()];
            let sets = &list[..len];
            return if len <= 128 {
                second::<2, SAMPLE>(self.draw.shape, rows, sets, left, sample)
            } else {
                second::<4, SAMPLE>(self.draw.shape, rows, sets, left, sample)
            };
        }
        let mut count = 0;
        let v = used.trailing_ones() as usize;
        for (w, &options) in self.contains[v].iter().enumerate() {
            let mut bits = chosen
                .iter()
                .fold(options, |mask, &i| mask & self.apart[i][w]);
            while bits != 0 {
                let j = w * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                chosen.push(j);
                count += self.first::<SAMPLE>(chosen, used | self.masks[j], left, sample)?;
                if SAMPLE && sample.is_some() {
                    return Ok(0);
                }
                chosen.pop();
            }
        }
        Ok(count)
    }
}

// Compress the survivors to a small local incidence index. The union
// of their point lists marks conflicts. A second occurrence disqualifies
// a set from the list of single intersections.
#[derive(Clone, Copy)]
struct Bits<const W: usize>([u64; W]);
impl<const W: usize> Bits<W> {
    const ZERO: Self = Self([0; W]);
    #[inline]
    fn intersect(self, b: Self) -> Self {
        Self(std::array::from_fn(|w| self.0[w] & b.0[w]))
    }
    #[inline]
    fn size(self) -> usize {
        self.0.iter().map(|v| v.count_ones() as usize).sum()
    }
    #[inline]
    fn pop(&mut self) -> Option<usize> {
        for (w, v) in self.0.iter_mut().enumerate() {
            if *v != 0 {
                let j = w * 64 + v.trailing_zeros() as usize;
                *v &= *v - 1;
                return Some(j);
            }
        }
        None
    }
    fn add(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64)
    }
}
struct Local<'a, const W: usize> {
    sets: &'a [Set],
    row: [u8; MAX_POINTS],
    shape: Shape,
    anchors: [Bits<W>; WIDTH],
    apart: &'a [Bits<W>],
    once: &'a [Bits<W>],
    k: usize,
}
fn second<const W: usize, const SAMPLE: bool>(
    shape: Shape,
    rows: &[Set],
    sets: &[Set],
    left: &mut Credit,
    sample: &mut Option<Pair>,
) -> Result<u128> {
    let mut through = [Bits::<W>::ZERO; MAX_POINTS];
    let mut all = Bits::<W>::ZERO;
    let mut first = Bits::<W>::ZERO;
    for (i, &s) in sets.iter().enumerate() {
        all.add(i);
        // Exchanging the two covers inverts the relative permutation
        // up to conjugacy. Their blocks through point zero are distinct.
        if s > rows[0] && s & 1 != 0 {
            first.add(i);
        }
        for v in points(s) {
            through[v].add(i)
        }
    }
    if first.size() == 0 {
        return Ok(0);
    }
    let mut anchors = [Bits::ZERO; WIDTH];
    let mut row = [0; MAX_POINTS];
    for (i, &r) in rows.iter().enumerate() {
        for v in points(r) {
            row[v] = i as u8;
        }
    }
    for (i, p) in points(rows[0]).enumerate() {
        anchors[i] = through[p];
    }
    anchors[0] = first;
    let (mut fixed, mut wide);
    let buffers: &mut [_] = if W <= 4 {
        fixed = [Bits::<W>::ZERO; 512];
        &mut fixed
    } else {
        wide = vec![Bits::<W>::ZERO; 2 * sets.len()];
        &mut wide
    };
    let (apart, once) = buffers.split_at_mut(sets.len());
    for (i, &s) in sets.iter().enumerate() {
        let mut hit = Bits::<W>::ZERO;
        let mut many = Bits::<W>::ZERO;
        for p in points(s) {
            for w in 0..W {
                let xs = through[p].0[w];
                many.0[w] |= hit.0[w] & xs;
                hit.0[w] |= xs;
            }
        }
        for w in 0..W {
            apart[i].0[w] = !hit.0[w];
            once[i].0[w] = hit.0[w] & !many.0[w];
        }
    }
    let table = Local {
        sets,
        row,
        shape,
        anchors,
        apart,
        once,
        k: rows.len(),
    };
    let full = (1 << (rows.len() * rows.len())) - 1;
    let mut cols = [0; WIDTH];
    let count = table.visit::<SAMPLE>(0, all, all, full, &mut cols, left)?;
    if SAMPLE && count > 0 {
        *sample = Some(Pair {
            rows: rows.to_vec(),
            cols: cols[..rows.len()].to_vec(),
            count: count as u128 * shape.labels(rows.len(), rows.len()),
        });
    }
    Ok(2 * count as u128)
}

impl<const W: usize> Local<'_, W> {
    fn visit<const SAMPLE: bool>(
        &self,
        d: usize,
        free: Bits<W>,
        cross: Bits<W>,
        remaining: Set,
        cols: &mut [Set; WIDTH],
        left: &mut Credit,
    ) -> Result<u64> {
        let mut choices = free.intersect(self.anchors[d]);
        left.spend(choices.size())?;
        let mut count = 0;
        while let Some(j) = choices.pop() {
            let next = cross.intersect(self.once[j]);
            let rest = remaining ^ self.sets[j];
            cols[d] = self.sets[j];
            // The final block is forced by conservation. Any transversal
            // meeting k-1 disjoint blocks once meets the complement once.
            if d + 2 == self.k {
                cols[d + 1] = rest;
                count += self.labelings(next, &cols[..self.k], left)?;
            } else {
                count += self.visit::<SAMPLE>(
                    d + 1,
                    free.intersect(self.apart[j]),
                    next,
                    rest,
                    cols,
                    left,
                )?;
            }
            if SAMPLE && count > 0 {
                break;
            }
        }
        Ok(count)
    }
    #[inline]
    fn labelings(&self, mut candidates: Bits<W>, cols: &[Set], left: &mut Credit) -> Result<u64> {
        let target = match self.shape {
            Shape::Crossed => return Ok(1),
            Shape::Single => return Ok(candidates.size() as u64),
            Shape::Pair(c) => c,
            Shape::OneCover => unreachable!(),
        };
        let mut ways = 0;
        while let Some(i) = candidates.pop() {
            let mut partners = match target[0] {
                0 => candidates.intersect(self.apart[i]),
                1 => candidates.intersect(self.once[i]),
                _ => candidates,
            };
            left.spend(partners.size())?;
            while let Some(j) = partners.pop() {
                if relative(&self.row, cols, self.sets[i], self.sets[j]) == target {
                    ways += 2
                }
            }
        }
        Ok(ways)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::Resources;

    #[test]
    fn large_intersections_use_the_whole_transversal_list() {
        // Five disjoint rows followed by every choice of one point per row.
        let draw = Draw {
            xs: vec![0; 25],
            blocks: vec![],
            width: 5,
            shape: Shape::Crossed,
        };
        let mut masks: Vec<Set> = (0..5).map(|i| 31 << (5 * i)).collect();
        masks.extend((0..5usize.pow(5)).map(|mut n| {
            let mut s = 0;
            for r in 0..5 {
                s |= 1 << (5 * r + n % 5);
                n /= 5;
            }
            s
        }));
        let mut usage = ResourceUsage::new(Resources::with_work(10_000_000));
        let mut left = usage.limits.work;
        let catalog = Catalog::new(&draw, &masks, &mut left, &mut usage).unwrap();
        let pair = catalog.first_pair(left).unwrap();
        assert_eq!(pair.rows, masks[..5]);
        assert_eq!(pair.cols.len(), 5);
        assert!(pair
            .cols
            .iter()
            .all(|c| pair.rows.iter().all(|r| (r & c).is_power_of_two())));
        assert_eq!(pair.cols.iter().fold(0, |all, s| all | s), (1 << 25) - 1);
    }
}
