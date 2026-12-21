//! A closed spanning chain can cross a symmetric cut many times.
//! Forget the interior of each half except for paired path endpoints
//! and residual degrees. Factor the crossing graph into components.
//! Finish by contracting one side against a table of completions.
use super::{Meter, Plan, Result};
use crate::goal::resources::{Credit, Pool};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const OVERFLOW: &str = "cycle count too wide";
// Two masks in one word store the degrees still needed at the cut.
// A nibble addresses one terminal, and a byte stores one path.
const SIDE: usize = u32::BITS as usize;
const WIDTH: usize = SIDE / 2;
const LOW: u32 = (1 << WIDTH) - 1;

fn bits(mut x: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if x == 0 {
            return None;
        }
        let i = x.trailing_zeros();
        x &= x - 1;
        Some(i as usize)
    })
}
struct Entry {
    d: u32,
    mirror: u32,
    paths: Vec<(u64, u64)>,
}

pub(super) struct Split {
    first: usize,
    half: usize,
    later: [u32; SIDE],
    needed: [u8; SIDE],
    mirror: Vec<usize>,
    cross: Vec<(usize, usize)>,
    group: u32,
}

// Validate the two isomorphisms on the actual graph. The half swap
// is necessary here. A simultaneous reflection is optional.
fn preserves(g: &[Vec<usize>], f: impl Fn(usize) -> usize) -> bool {
    g.iter()
        .enumerate()
        .all(|(i, a)| a.iter().all(|&j| g[f(i)].contains(&f(j))))
}

impl Split {
    pub(super) fn find(p: &Plan) -> Option<Self> {
        let g = &p.edges;
        let n = g.len();
        let h = n / 2;
        if n % 2 != 0 || h > SIDE || n <= super::cut::SLOTS || !preserves(g, |i| n - 1 - i) {
            return None;
        }
        let boundary = |i: usize| g[i].iter().any(|&j| j >= h);
        let mut order: Vec<_> = (0..h).collect();
        order.sort_by_key(|&i| boundary(i));
        let first = order.partition_point(|&i| !boundary(i));
        let b = h - first;
        // Keep the sweep when both sides of the separator together fit
        // in one packed cut or the split would not shorten the span.
        if 2 * b <= super::cut::SLOTS || first == 0 || b > WIDTH || b >= p.width {
            return None;
        }
        let mut idx = [0; SIDE];
        for (i, &v) in order.iter().enumerate() {
            idx[v] = i;
        }
        let mut later = [0u32; SIDE];
        let mut needed = [2u8; SIDE];
        let mut cross = vec![];
        for (i, &v) in order.iter().enumerate() {
            for &u in &g[v] {
                if u >= h {
                    needed[i] = needed[i].saturating_sub(1);
                    cross.push((i - first, WIDTH + idx[n - 1 - u] - first));
                } else if idx[u] > i {
                    later[i] |= 1 << idx[u];
                }
            }
        }
        // A sparse crossing is cheaper to sweep. Use the dense
        // ternary index only for branching cuts with more than two
        // crossing edges per terminal on average. Each terminal must
        // also carry information out of the interior.
        let contacts = later[..first].iter().fold(0, |mask, x| mask | x);
        if cross.len() <= 2 * b || (contacts >> first).count_ones() as usize != b {
            return None;
        }
        // Keep separate components on the ordinary sweep. The half
        // swap already establishes the same condition on the other side.
        let mut seen = 1u32;
        let mut pending = seen;
        while pending != 0 {
            let v = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            for &u in g[v].iter().take_while(|&&u| u < h) {
                pending |= (1 << u) & !seen;
                seen |= 1 << u;
            }
        }
        if seen.count_ones() as usize != h {
            return None;
        }
        let mut mirror = (0..b).collect();
        for block in (2..=h).filter(|r| h % r == 0) {
            let map = |i: usize| i / block * block + block - 1 - i % block;
            if preserves(g, map) {
                mirror = order[first..]
                    .iter()
                    .map(|&v| idx[map(v)] - first)
                    .collect();
                break;
            }
        }
        let group = components(&cross)?;
        Some(Self {
            first,
            half: h,
            later,
            needed,
            mirror,
            cross,
            group,
        })
    }
    fn reflect(&self, d: u32) -> u32 {
        bits(d).fold(0, |t, i| {
            t | 1 << (i / WIDTH * WIDTH + self.mirror[i % WIDTH])
        })
    }
}

// Pack whole connected components into two independent sets of
// edges. Keep at most eight terminals of either half in a local key.
fn components(edges: &[(usize, usize)]) -> Option<u32> {
    let mut all = 0u32;
    for &(i, j) in edges {
        all |= 1 << i | 1 << j;
    }
    let mut parts = vec![];
    let mut left = all;
    while left != 0 {
        let mut piece = left & left.wrapping_neg();
        loop {
            let before = piece;
            for &(i, j) in edges {
                let q = 1 << i | 1 << j;
                if q & piece != 0 {
                    piece |= q;
                }
            }
            if piece == before {
                break;
            }
        }
        parts.push(piece);
        left ^= piece;
    }
    let fits = |x: u32| (x & LOW).count_ones() <= 8 && (x >> WIDTH).count_ones() <= 8;
    (0..1u32 << parts.len())
        .map(|mask| bits(mask).fold(0, |a, i| a | parts[i]))
        .filter(|&g| fits(g) && fits(all ^ g))
        .min_by_key(|&g| {
            edges
                .iter()
                .filter(|(i, _)| g & (1 << i) != 0)
                .count()
                .abs_diff(edges.len() / 2)
        })
}
#[derive(Clone, Copy)]
struct Links([u8; 32]);
impl Links {
    fn empty() -> Self {
        Self(std::array::from_fn(|i| i as u8))
    }
    fn add(&mut self, i: usize, j: usize) -> bool {
        let (a, b) = (self.0[i] as usize, self.0[j] as usize);
        if a == j {
            return false;
        }
        self.0[a] = b as u8;
        self.0[b] = a as u8;
        true
    }
    #[inline]
    fn rank(&self, mut w: u32) -> usize {
        let mut r = 0;
        while w.count_ones() > 2 {
            let i = w.trailing_zeros() as usize;
            let j = self.0[i];
            let f = 1u32 << j;
            w &= w - 1;
            r = r * w.count_ones() as usize + (w & (f - 1)).count_ones() as usize;
            w ^= f;
        }
        r
    }
}
// Start at the least terminal and alternate between a fixed path and
// a free link. Each compatible matching gives exactly one such walk.
// Its rank deletes the least terminal and its chosen mate repeatedly.
fn weights(
    d: u32,
    remaining: u32,
    p: &Links,
    end: usize,
    mut q: Links,
    mass: u64,
    dst: &mut [u64],
) {
    if remaining == 0 {
        let start = d.trailing_zeros() as usize;
        q.0[start] = end as u8;
        q.0[end] = start as u8;
        let ix = q.rank(d);
        dst[ix] += mass;
        return;
    }
    for i in bits(remaining) {
        let j = p.0[i] as usize;
        q.0[i] = end as u8;
        q.0[end] = i as u8;
        weights(d, remaining ^ (1 << i | 1 << j), p, j, q, mass, dst);
    }
}
#[derive(Clone)]
struct Crossing {
    right: usize,
    q: Links,
}
struct Block {
    src: Vec<usize>,
    dst: Vec<usize>,
    rows: Vec<Vec<Crossing>>,
}
fn code(d: u32, order: &[usize]) -> usize {
    order.iter().fold(0, |t, &j| {
        3 * t + ((d >> j) & 1) as usize + 2 * ((d >> (j + 16)) & 1) as usize
    })
}

// The two masks identify degree one and degree two in the selected
// crossing edges. A closed component here cannot visit the interior.
impl Block {
    fn new(edges: &[(usize, usize)], m: &mut Meter) -> Result<Self> {
        let (mut a, mut b) = (0u32, 0u32);
        for &(i, j) in edges {
            a |= 1 << i;
            b |= 1 << (j - WIDTH);
        }
        let n = 3usize.pow(a.count_ones());
        m.reserve(n * 24)?;
        let mut v = Self {
            src: bits(a).collect(),
            dst: bits(b).collect(),
            rows: vec![vec![]; n],
        };
        v.select(edges, 0, 0, Links::empty(), m)?;
        Ok(v)
    }
    fn select(
        &mut self,
        edges: &[(usize, usize)],
        s: u32,
        t: u32,
        q: Links,
        m: &mut Meter,
    ) -> Result<()> {
        m.spend(1)?;
        if let Some((&(i, j), tail)) = edges.split_first() {
            self.select(tail, s, t, q, m)?;
            let b = (1 << i) | (1 << j);
            if t & b == 0 {
                let mut p = q;
                if p.add(i, j) {
                    self.select(tail, s ^ b, t | (s & b), p, m)?;
                }
            }
        } else {
            m.spend(1 + self.src.len() + self.dst.len() + s.count_ones() as usize)?;
            let mut z = Links([0; SIDE]);
            for i in bits(s) {
                z.0[i] = q.0[i];
            }
            let left = code((s & LOW) | (t << WIDTH), &self.src);
            let right = code((s >> WIDTH) | (t & !LOW), &self.dst);
            let row = &mut self.rows[left];
            if row.len() == row.capacity() {
                m.reserve(row.capacity().max(4) * std::mem::size_of::<Crossing>())?;
            }
            row.push(Crossing { right, q: z });
        }
        Ok(())
    }
}

// Enumerate path covers of one induced half. A vertex may be left
// deficient only if enough edges to the opposite side exist.
struct Covers<'a> {
    split: &'a Split,
    counts: HashMap<u32, Vec<u64>>,
}
impl Covers<'_> {
    fn extend(&mut self, mut i: usize, full: u32, p: Links, m: &mut Meter) -> Result<()> {
        m.spend(1)?;
        while i < self.split.half && full >> i & 1 != 0 {
            i += 1;
        }
        if i == self.split.half {
            let mut single = 0u32;
            let mut empty = 0u32;
            let mut word = 0u64;
            let first = self.split.first;
            m.spend(i - first)?;
            for (u, &mate) in p.0.iter().enumerate().take(i).skip(first) {
                if full >> u & 1 != 0 {
                    continue;
                }
                let j = mate as usize;
                if j == u {
                    empty |= 1 << (u - first);
                } else {
                    single |= 1 << (u - first);
                    if u < j {
                        word = (word << 8) | (u - first) as u64 | (((j - first) as u64) << 4);
                    }
                }
            }
            // A nonempty interior is required by the split. Every path
            // through it therefore has two distinct boundary endpoints.
            if single == 0 {
                return Ok(());
            }
            let row = self.counts.entry(single | (empty << WIDTH)).or_default();
            if row.is_empty() {
                m.reserve(160)?;
            }
            if row.len() == row.capacity() {
                m.reserve(8 * row.capacity().max(4))?;
            }
            row.push(word);
            return Ok(());
        }
        let free = p.0[i] as usize == i;
        let need = self.split.needed[i].saturating_sub(u8::from(!free));
        if need == 0 {
            self.extend(i + 1, full, p, m)?;
        }
        let mut options = self.split.later[i] & !full;
        while options != 0 {
            let j = options.trailing_zeros() as usize;
            options &= options - 1;
            m.spend(1)?;
            let mut q = p;
            if !q.add(i, j) {
                continue;
            }
            let mask = if p.0[j] as usize == j {
                full
            } else {
                full | 1 << j
            };
            // Once i is processed its fullness is needed only for a
            // boundary vertex at the final encoding.
            if need <= 1 {
                self.extend(i + 1, if free { mask } else { mask | 1 << i }, q, m)?;
            }
            if free {
                for k in bits(options) {
                    let mut r = q;
                    m.spend(1)?;
                    if r.add(i, k) {
                        let completed = if q.0[k] as usize == k {
                            mask
                        } else {
                            mask | 1 << k
                        };
                        self.extend(i + 1, completed | 1 << i, r, m)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn finish(self, m: &mut Meter) -> Result<Vec<Entry>> {
        let mut out = Vec::with_capacity(self.counts.len());
        for (d, mut paths) in self.counts {
            m.spend(paths.len() * (2 + paths.len().ilog2() as usize))?;
            paths.sort_unstable();
            let mut counts = vec![];
            for word in paths {
                if let Some((old, count)) = counts.last_mut() {
                    if *old == word {
                        *count += 1;
                        continue;
                    }
                }
                if counts.len() == counts.capacity() {
                    m.reserve(16 * counts.capacity().max(4))?;
                }
                counts.push((word, 1u64));
            }
            out.push(Entry {
                d,
                mirror: self.split.reflect(d),
                paths: counts,
            });
        }
        Ok(out)
    }
}

// For a fixed degree type, tabulate the mass of all paths that
// combine with each possible external pairing into a single circuit.
fn space(k: usize) -> usize {
    (1..k).step_by(2).product()
}
fn prepare(a: &Entry, dst: &mut Vec<u64>, credit: &mut Credit) -> Result<()> {
    let d = a.d & LOW;
    let k = d.count_ones() as usize;
    let size = space(k);
    let walks = (2..k).step_by(2).product::<usize>();
    credit.spend(size)?;
    dst.clear();
    dst.resize(size, 0);
    for &(mut word, weight) in &a.paths {
        credit.spend(k + walks * k)?;
        let mut p = Links::empty();
        while word != 0 {
            p.add((word & 15) as usize, ((word >> 4) & 15) as usize);
            word >>= 8;
        }
        let i = d.trailing_zeros() as usize;
        let j = p.0[i] as usize;
        // A path contributes to any index at most once. The total
        // mass is bounded by the number of recorded half paths.
        weights(d, d ^ (1 << i | 1 << j), &p, j, Links::empty(), weight, dst);
    }
    Ok(())
}
fn join(a: &Entry, b: &Entry, q: Links, table: &[u64]) -> u128 {
    let mut sum = 0u128;
    let d = a.d & LOW;
    'e: for &(mut word, w) in &b.paths {
        let mut z = q;
        while word != 0 {
            if !z.add(
                WIDTH + (word & 15) as usize,
                WIDTH + ((word >> 4) & 15) as usize,
            ) {
                continue 'e;
            }
            word >>= 8;
        }
        sum += w as u128 * table[z.rank(d)] as u128;
    }
    sum
}

impl Split {
    pub(super) fn count(&self, m: &mut Meter) -> Result<u128> {
        let mut halves = Covers {
            split: self,
            counts: HashMap::new(),
        };
        halves.extend(0, 0, Links::empty(), m)?;
        let entries = halves.finish(m)?;
        if entries.is_empty() {
            return Ok(0);
        }
        let (a, b): (Vec<_>, Vec<_>) = self
            .cross
            .iter()
            .copied()
            .partition(|&(i, _)| self.group >> i & 1 != 0);
        let left = Block::new(&a, m)?;
        let right = Block::new(&b, m)?;
        let columns = 3usize.pow(right.dst.len() as u32);
        let ne = columns * 3usize.pow(left.dst.len() as u32);
        m.reserve(ne * 4)?;
        m.spend(ne)?;
        let mut ids = vec![u32::MAX; ne];
        let mut tasks = vec![];
        let mut slots = 0;
        for (i, t) in entries.iter().enumerate() {
            m.spend(1 + self.mirror.len())?;
            ids[code(t.d, &left.dst) * columns + code(t.d, &right.dst)] = i as u32;
            if t.d <= t.mirror {
                tasks.push(i);
                slots = slots.max(space((t.d & LOW).count_ones() as usize));
            }
        }
        let mut available = m.usage.limits.work - m.work;
        let per_worker = slots * 8;
        let capacity = (m.usage.limits.table_bytes - m.live) / per_worker;
        let workers = m
            .usage
            .limits
            .parallelism(available)
            .min(capacity.max(1))
            .min(tasks.len());
        m.reserve(workers * per_worker)?;
        m.usage.workers_used = workers;
        let cursor = AtomicUsize::new(0);
        let result = Pool::run(workers, &mut available, |_, credit| {
            let mut dst = Vec::with_capacity(slots);
            let mut total = 0u128;
            while let Some(&u) = tasks.get(cursor.fetch_add(1, Relaxed)) {
                let a = &entries[u];
                prepare(a, &mut dst, credit)?;
                let ls = &left.rows[code(a.d, &left.src)];
                let rs = &right.rows[code(a.d, &right.src)];
                // The component endpoint sets are disjoint. Compose
                // each crossing with the smaller path list and query
                // the other side once per surviving path structure.
                for l in ls {
                    credit.spend(rs.len() + 1)?;
                    let row = &ids[l.right * columns..];
                    for r in rs {
                        let bidx = row[r.right];
                        if bidx == u32::MAX {
                            continue;
                        }
                        let b = &entries[bidx as usize];
                        let ka = (a.paths.len(), a.d);
                        let kb = (b.paths.len(), b.d.min(b.mirror));
                        if kb > ka {
                            continue;
                        }
                        let pairs =
                            ((a.d & LOW).count_ones() + (b.d & LOW).count_ones()) as usize / 2;
                        credit.spend(1 + b.paths.len() * (pairs + 1))?;
                        let z = Links(std::array::from_fn(|i| l.q.0[i] | r.q.0[i]));
                        // First choose the order of the two orbits, then
                        // the image of the outer type. All inner types
                        // in the chosen orbit are enumerated explicitly.
                        let mult =
                            if kb == ka { 1 } else { 2 } * if a.d == a.mirror { 1 } else { 2 };
                        let value = join(a, b, z, &dst).checked_mul(mult).ok_or(OVERFLOW)?;
                        total = total.checked_add(value).ok_or(OVERFLOW)?;
                    }
                }
            }
            Ok(total)
        });
        m.work = m.usage.limits.work - available;
        result
    }
}
