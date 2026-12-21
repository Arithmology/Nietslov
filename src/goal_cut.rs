//! Only the vertices within one edge span of the cut need storage.
//! Slots are reused cyclically. Six-bit lanes hold vertex names with
//! a spare high bit, so a whole equivalence class can be merged at once.
use super::{Int, Meter, Plan, Result, Task, WIDTH};
use num_traits::{One, Zero};
use std::collections::HashMap;

pub(super) const SLOTS: usize = 128 / 6;
const UNIT: u128 = ((1u128 << (SLOTS * 6)) - 1) / 63;
const LOW: u128 = UNIT * 31;
const HIGH: u128 = UNIT * 32;
const EXTERNAL: usize = 31;
const FULL: usize = 30;
fn get(s: u128, i: usize) -> usize {
    ((s >> (6 * i)) & 31) as usize
}
fn set(s: u128, i: usize, x: usize) -> u128 {
    let shift = i * 6;
    (s & !(31 << shift)) | ((x as u128) << shift)
}
fn group(s: u128, name: usize) -> u128 {
    let x = s ^ (UNIT * name as u128);
    (!(x + LOW) & HIGH) >> 5
}
fn fill(s: u128, mask: u128, name: usize) -> u128 {
    (s & !(31 * mask)) | (name as u128 * mask)
}
fn rename(s: u128, a: usize, b: usize) -> u128 {
    fill(s, group(s, a), b)
}

// Linear transfers may be performed modulo any power of two greater
// than the number of unfiltered assignments. This bound applies to
// the final integer only, even when intermediate terms are signed.
pub(super) trait Mass: Clone {
    fn unit() -> Self;
    fn add(&mut self, v: &Self, k: i64);
    fn mul(&self, k: i64) -> Self;
    fn value(self) -> Int;
}
impl Mass for Int {
    fn unit() -> Self {
        Int::one()
    }
    fn add(&mut self, v: &Self, k: i64) {
        *self += v * k;
    }
    fn mul(&self, k: i64) -> Self {
        self * k
    }
    fn value(self) -> Int {
        self
    }
}
#[derive(Clone, Copy)]
pub(super) struct Word<const N: usize>(pub(super) [u64; N]);
impl<const N: usize> Mass for Word<N> {
    fn unit() -> Self {
        let mut v = Self([0; N]);
        v.0[0] = 1;
        v
    }
    fn add(&mut self, v: &Self, k: i64) {
        if k == 1 {
            let mut carry = false;
            for (x, y) in self.0.iter_mut().zip(v.0) {
                let (z, c) = x.overflowing_add(y);
                let (z, d) = z.overflowing_add(carry as u64);
                *x = z;
                carry = c || d;
            }
        } else {
            let mut carry = 0i128;
            for (x, y) in self.0.iter_mut().zip(v.0) {
                let a = (*x as i128) + (y as i128) * (k as i128) + carry;
                *x = a as u64;
                carry = a >> 64;
            }
        }
    }
    fn mul(&self, k: i64) -> Self {
        if k == 1 {
            return *self;
        }
        let mut v = Self([0; N]);
        v.add(self, k);
        v
    }
    fn value(self) -> Int {
        self.0.iter().rev().fold(Int::zero(), |v, &z| (v << 64) + z)
    }
}

pub(super) fn total(p: &Plan, bits: usize, m: &mut Meter) -> Result<Int> {
    if bits < 128 {
        run::<Word<2>>(p, m)
    } else if bits < 256 || bits == 256 && p.probability() {
        run::<Word<4>>(p, m)
    } else if bits < 512 {
        run::<Word<8>>(p, m)
    } else {
        run::<Int>(p, m)
    }
}

struct Cut<'a> {
    cells: usize,
    pos: usize,
    adjacent: Vec<usize>,
    conflicts: Vec<(usize, u128)>,
    legs: u8,
    first: bool,
    left: usize,
    task: &'a Task,
}

impl<'a> Cut<'a> {
    fn new(p: &'a Plan, t: usize) -> Self {
        let cells = if p.probability() {
            p.width
        } else {
            p.width + 1
        };
        let pos = t % cells;
        let past = matches!(p.task, Task::Forest | Task::Crossing);
        let adjacent = p.edges[t]
            .iter()
            .filter(|&&i| (i < t) == past)
            .map(|&i| i % cells)
            .collect();
        let mut masks = [0u128; SLOTS];
        let last = (t + cells).min(p.edges.len());
        if matches!(p.task, Task::Proper(_)) {
            for (i, near) in p.edges.iter().enumerate().take(last).skip(t + 1) {
                for &j in near {
                    if j <= i || j >= last {
                        continue;
                    }
                    let (x, y) = (i % cells, j % cells);
                    masks[x.abs_diff(y)] |= 1 << (6 * x.min(y));
                }
            }
        }
        let conflicts = masks
            .iter()
            .enumerate()
            .filter(|(_, mask)| **mask != 0)
            .map(|(d, &mask)| (6 * d, mask))
            .collect();
        Self {
            cells,
            pos,
            adjacent,
            conflicts,
            legs: p.legs[t],
            first: t < p.width,
            left: p.edges.len() - t,
            task: &p.task,
        }
    }

    fn step(
        &self,
        s: u128,
        m: &mut Meter,
        mut put: impl FnMut(u128, i64) -> Result<()>,
    ) -> Result<()> {
        let slot = self.pos;
        let here = slot + 1;
        match *self.task {
            Task::Forest => {
                // A second edge into the same component closes a cycle.
                // Every joined component is named by its newest vertex.
                let initial = set(s, slot, here);
                m.spend(1 << self.adjacent.len())?;
                'choice: for mut mask in 0..1usize << self.adjacent.len() {
                    let mut x = initial;
                    while mask != 0 {
                        let i = mask.trailing_zeros() as usize;
                        mask &= mask - 1;
                        let old = get(x, self.adjacent[i]);
                        if old == here {
                            continue 'choice;
                        }
                        x = rename(x, old, here);
                    }
                    // This slot has now seen its last possible neighbor.
                    // A surviving component is named by a newer vertex.
                    put(set(x, (slot + 1) % self.cells, 0), 1)?;
                }
            }
            Task::Crossing => {
                // A retained site joins *all* previously retained neighbors.
                // Only a boundary component can still reach the opposite side.
                m.spend(2)?;
                let empty = set(s, slot, 0);
                if self.first || group(empty, EXTERNAL) != 0 {
                    put(empty, 1)?;
                }
                let mut merged = 0;
                let mut reaches = self.first;
                for &i in &self.adjacent {
                    let old = get(s, i);
                    if old == 0 {
                        continue;
                    }
                    reaches |= old == EXTERNAL;
                    merged |= group(s, old);
                }
                let name = if reaches { EXTERNAL } else { here };
                let occupied = set(fill(s, merged, name), slot, name);
                if reaches || group(occupied, EXTERNAL) != 0 {
                    put(occupied, 1)?;
                }
            }
            Task::Proper(q) => {
                // Basis functions are equality partitions restricted to
                // proper colorings of the unfinished induced graph. Expand
                // only the inequalities incident to the forgotten vertex.
                let mut neighbors = 0u32;
                for &i in &self.adjacent {
                    neighbors |= 1 << get(s, i);
                }
                let free = 1u128 << (6 * slot);
                let original = group(s, get(s, slot)) ^ free;
                let mut choice = neighbors;
                m.spend(1 << neighbors.count_ones())?;
                loop {
                    let mut block = original;
                    let mut rest = choice;
                    while rest != 0 {
                        block |= group(s, rest.trailing_zeros() as usize);
                        rest &= rest - 1;
                    }
                    if block == 0 {
                        put(s, q)?;
                    } else if self
                        .conflicts
                        .iter()
                        .all(|(d, mask)| block & (block >> d) & mask == 0)
                    {
                        let name = block.trailing_zeros() as usize / 6 + 1;
                        put(
                            set(fill(s, block, name), slot, here),
                            if choice.count_ones() % 2 == 0 { 1 } else { -1 },
                        )?;
                    }
                    if choice == 0 {
                        break;
                    }
                    choice = (choice - 1) & neighbors;
                }
            }
            Task::Chains { span, cycle } => {
                // Degrees 0,1,2 at live vertices. A degree-one vertex
                // remembers the other end, or an external boundary leg.
                m.spend(1)?;
                let degree = match get(s, slot) {
                    0 => 0,
                    FULL => 2,
                    _ => 1,
                };
                let Some(needed) = 2u8.checked_sub(degree + self.legs) else {
                    return Ok(());
                };
                if needed == 2 && !span {
                    put(s, 1)?;
                }
                let mut state = s;
                for _ in 0..self.legs {
                    let prev = get(state, slot);
                    if prev == 0 {
                        state = set(state, slot, EXTERNAL);
                    } else {
                        if prev != EXTERNAL {
                            state = set(state, prev - 1, EXTERNAL);
                        }
                        state = set(state, slot, FULL);
                    }
                }
                let mut emit = |x: u128| put(set(x, slot, 0), 1);
                if needed == 0 {
                    return emit(state);
                }
                for (i, &j) in self.adjacent.iter().enumerate() {
                    m.spend(1)?;
                    let a = get(state, slot);
                    if a == j + 1 {
                        if cycle
                            && self.left <= self.cells
                            && (1..self.left).all(|d| {
                                let v = (slot + d) % self.cells;
                                v == j || get(state, v) == FULL
                            })
                        {
                            emit(set(state, j, FULL))?;
                        }
                        continue;
                    }
                    let Some(x) = link(state, slot, j) else {
                        continue;
                    };
                    if needed == 1 {
                        emit(x)?;
                        continue;
                    }
                    for &k in &self.adjacent[i + 1..] {
                        m.spend(1)?;
                        if get(x, slot) == k + 1 {
                            if cycle
                                && self.left <= self.cells
                                && (1..self.left).all(|d| {
                                    let v = (slot + d) % self.cells;
                                    v == k || get(x, v) == FULL
                                })
                            {
                                emit(set(x, k, FULL))?;
                            }
                        } else if let Some(y) = link(x, slot, k) {
                            emit(y)?;
                        }
                    }
                }
            }
            Task::Matching(_) => unreachable!(),
        }
        Ok(())
    }
}

fn link(s: u128, i: usize, j: usize) -> Option<u128> {
    let (a, b) = (get(s, i), get(s, j));
    if a == FULL || b == FULL {
        return None;
    }
    let (u, v) = (
        if a == 0 { i + 1 } else { a },
        if b == 0 { j + 1 } else { b },
    );
    let mut x = set(set(s, i, FULL), j, FULL);
    if u != EXTERNAL {
        x = set(x, u - 1, v);
    }
    if v != EXTERNAL {
        x = set(x, v - 1, u);
    }
    Some(x)
}

fn run<W: Mass>(p: &Plan, m: &mut Meter) -> Result<Int> {
    let mut current = HashMap::new();
    let mut next = HashMap::new();
    let mut start = 0;
    if matches!(p.task, Task::Proper(_)) {
        for i in 0..=p.width {
            start = set(start, i, i + 1);
        }
    }
    let cost = std::mem::size_of::<(u128, W)>();
    m.usage.table(cost)?;
    current.insert(start, W::unit());
    for t in 0..p.edges.len() {
        let cut = Cut::new(p, t);
        let mut amount = current.len() * cost;
        for (s, mass) in current.drain() {
            let limit = m.usage.limits.table_bytes;
            let result = cut.step(s, m, |x, k| {
                if k == 0 {
                    return Ok(());
                }
                match next.entry(x) {
                    std::collections::hash_map::Entry::Occupied(mut e) => {
                        let v: &mut W = e.get_mut();
                        v.add(&mass, k);
                    }
                    std::collections::hash_map::Entry::Vacant(e) => {
                        amount = amount.checked_add(cost).ok_or(WIDTH)?;
                        if amount > limit {
                            return Err("table budget exhausted".into());
                        }
                        e.insert(mass.mul(k));
                    }
                }
                Ok(())
            });
            m.usage.table(amount)?;
            result?;
        }
        std::mem::swap(&mut current, &mut next);
    }
    let mut total = W::unit().mul(0);
    let sign = if matches!(p.task, Task::Proper(-1)) && p.edges.len() % 2 == 1 {
        -1
    } else {
        1
    };
    for (s, v) in current {
        if !p.probability() || group(s, EXTERNAL) != 0 {
            total.add(&v, sign);
        }
    }
    Ok(total.value())
}
