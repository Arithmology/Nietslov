//! Partition edges into either perfect matchings or triangles.
//! Conditioning on the part of a fixed edge, or all parts incident to
//! one vertex, leaves the same problem on a smaller edge set.
use super::{Meter, Result};
use std::collections::HashMap;
const WIDTH: &str = "partition count too wide";
const N: usize = u16::BITS as usize;
type Graph = [u16; N];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Matching,
    Triangle,
}
fn bits(mut x: u16) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if x == 0 {
            return None;
        }
        let j = x.trailing_zeros() as usize;
        x &= x - 1;
        Some(j)
    })
}
fn remove(g: &mut Graph, i: usize, j: usize) {
    g[i] &= !(1 << j);
    g[j] &= !(1 << i);
}
struct Record {
    g: Graph,
    label: [u64; N],
    count: u128,
}
// Isomorphism invariants are only an index. Check each potential
// bijection by intersecting the allowed images of every unassigned
// vertex with the neighborhoods or non-neighborhoods of each image.
fn compare(g: &Graph, h: &Graph, free: u16, candidates: Graph, m: &mut Meter) -> Result<bool> {
    if free == 0 {
        return Ok(true);
    }
    m.spend(free.count_ones() as usize)?;
    let i = bits(free)
        .min_by_key(|&u| candidates[u].count_ones())
        .unwrap();
    let remaining = free & !(1 << i);
    'trial: for j in bits(candidates[i]) {
        m.spend(remaining.count_ones() as usize + 1)?;
        let mut next = candidates;
        for v in bits(remaining) {
            let available = if g[i] & (1 << v) != 0 { h[j] } else { !h[j] };
            next[v] &= available & !(1 << j);
            if next[v] == 0 {
                continue 'trial;
            }
        }
        if compare(g, h, remaining, next, m)? {
            return Ok(true);
        }
    }
    Ok(false)
}
struct Solver {
    part: Part,
    memo: HashMap<u64, Vec<Record>>,
}
impl Solver {
    fn visit(&mut self, g: Graph, m: &mut Meter) -> Result<u128> {
        m.spend(N)?;
        let mut active = 0u16;
        for (i, &adj) in g.iter().enumerate() {
            if adj != 0 {
                active |= 1 << i;
            }
        }
        if active == 0 {
            return Ok(1);
        }
        let n = active.count_ones() as usize;
        let mut label = [0u64; N];
        let mut index = 0u64;
        m.spend(n * n)?;
        for i in bits(active) {
            let mut s = 0u64;
            for j in bits(active) {
                let a = (g[i] & g[j]).count_ones();
                let x = (a * 2 + u32::from(g[i] & (1 << j) != 0)) * 32 + g[j].count_ones();
                let r = (x as u64).wrapping_mul(0x9e3779b97f4a7c15);
                s = s.wrapping_add(r.rotate_left(x % 64));
            }
            label[i] = s;
            index = index.wrapping_add(s.wrapping_mul(s.rotate_left(11)));
        }
        if let Some(bucket) = self.memo.get(&index) {
            'record: for b in bucket {
                m.spend(n * N)?;
                let mut candidates = [0u16; N];
                let mut other = 0;
                for (j, &edges) in b.g.iter().enumerate() {
                    if edges != 0 {
                        other |= 1u16 << j;
                    }
                }
                if other.count_ones() != active.count_ones() {
                    continue;
                }
                for i in bits(active) {
                    for j in bits(other) {
                        if label[i] == b.label[j] {
                            candidates[i] |= 1 << j;
                        }
                    }
                    if candidates[i] == 0 {
                        continue 'record;
                    }
                }
                if compare(&g, &b.g, active, candidates, m)? {
                    return Ok(b.count);
                }
            }
        }
        let i = bits(active).min_by_key(|&i| g[i].count_ones()).unwrap();
        let mut residual = g;
        let free = match self.part {
            Part::Matching => {
                let j = g[i].trailing_zeros() as usize;
                remove(&mut residual, i, j);
                active & !(1 << i | 1 << j)
            }
            Part::Triangle => {
                for j in bits(g[i]) {
                    remove(&mut residual, i, j);
                }
                g[i]
            }
        };
        let count = self.pair(residual, free, m)?;
        m.reserve(1024)?;
        self.memo
            .entry(index)
            .or_default()
            .push(Record { g, label, count });
        Ok(count)
    }
    fn pair(&mut self, g: Graph, free: u16, m: &mut Meter) -> Result<u128> {
        if free == 0 {
            return self.visit(g, m);
        }
        m.spend(free.count_ones() as usize)?;
        let i = bits(free)
            .min_by_key(|&i| (g[i] & free).count_ones())
            .unwrap();
        let mut choices = free & g[i];
        let mut ans = 0u128;
        while choices != 0 {
            let j = choices.trailing_zeros() as usize;
            choices &= choices - 1;
            // A transposition fixing all previous decisions identifies
            // equal completion counts. Keep the labelled multiplicity.
            m.spend(1 + choices.count_ones() as usize)?;
            let mut copies = 1;
            for k in bits(choices) {
                if (g[j] ^ g[k]) & !(1 << j | 1 << k) == 0 {
                    choices &= !(1 << k);
                    copies += 1;
                }
            }
            let mut next = g;
            remove(&mut next, i, j);
            let v = self.pair(next, free & !(1 << i | 1 << j), m)?;
            ans = ans
                .checked_add(v.checked_mul(copies).ok_or(WIDTH)?)
                .ok_or(WIDTH)?;
        }
        Ok(ans)
    }
}
fn count(g: Graph, n: usize, part: Part, m: &mut Meter) -> Result<u128> {
    let mut sum = 0;
    for a in &g[..n] {
        let d = a.count_ones();
        sum += d;
        if match part {
            Part::Matching => d != g[0].count_ones() || (n % 2 != 0 && d != 0),
            Part::Triangle => d % 2 != 0,
        } {
            return Ok(0);
        }
    }
    if part == Part::Triangle && sum % 6 != 0 {
        return Ok(0);
    }
    let mut s = Solver {
        part,
        memo: HashMap::new(),
    };
    s.visit(g, m)
}

pub(in super::super) struct Plan {
    g: Graph,
    n: usize,
    part: Part,
}

impl Plan {
    pub(super) fn new(base: &super::Base, part: Part) -> Result<Self> {
        use super::{fields, Base};
        let mut g = [0u16; N];
        let n = match base {
            Base::Subsets { of, size: 2 } if (1..=N as u8).contains(of) => {
                let n = *of as usize;
                let all = u16::MAX >> (N - n);
                for (i, v) in g.iter_mut().take(n).enumerate() {
                    *v = all & !(1 << i);
                }
                n
            }
            Base::Graph(fields::Graph::Pairs { vertices, edges })
                if (1..=N as u16).contains(vertices) =>
            {
                for &[i, j] in edges {
                    if i == 0 || j == 0 || i > *vertices || j > *vertices || i == j {
                        return Err("invalid edge".into());
                    }
                    g[(i - 1) as usize] |= 1 << (j - 1);
                    g[(j - 1) as usize] |= 1 << (i - 1);
                }
                *vertices as usize
            }
            _ => return Err(super::INVALID.into()),
        };
        Ok(Self { g, n, part })
    }
    pub(super) fn count(&self, m: &mut Meter) -> Result<u128> {
        m.spend(self.n)?;
        count(self.g, self.n, self.part, m)
    }
}
