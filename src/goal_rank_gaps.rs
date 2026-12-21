//! Count permutations avoiding a rising subsequence followed by an
//! inversion and a larger element, all above the end of the rise.
//! A balanced word records which gaps are blocked until higher values
//! are exhausted. Patience sorting supplies the earliest active gap.
use super::{characters, Int, Meter, Result, Subsequence, INVALID};
const WIDTH: &str = "subsequence table too wide";
const BITS: usize = u64::BITS as usize;
const TERMS: usize = BITS + BITS / 2;
type Binomial = [[usize; TERMS]; TERMS];
fn binomial() -> Box<Binomial> {
    let mut c = Box::new([[0usize; TERMS]; TERMS]);
    for i in 0..TERMS {
        c[i][0] = 1;
        for j in 1..=i {
            c[i][j] = c[i - 1][j - 1].saturating_add(c[i - 1][j]);
        }
    }
    c
}
// Rank a balanced word in increasing numeric order. At a one at
// position i, with j ones below it, count all valid lower prefixes
// with j+1 ones by reflection. Sum those contributions a byte at a time.
struct Ranks(Vec<[usize; 256]>);
impl Ranks {
    fn new(k: usize, c: &Binomial, m: &mut Meter) -> Result<Self> {
        let rows = (2 * k).div_ceil(8) * (k + 1);
        m.reserve(rows * 256 * 8)?;
        let mut tab = vec![[0usize; 256]; rows];
        for b in 0..(2 * k).div_ceil(8) {
            for j in 0..=k.min(8 * b) {
                m.spend(256 * 8)?;
                for (x, v) in tab[b * (k + 1) + j].iter_mut().enumerate() {
                    let mut s = j;
                    for i in 0..8 {
                        if x & (1 << i) != 0 {
                            let t = b * 8 + i;
                            *v = v.saturating_add(c[t][s + 1].saturating_sub(c[t][s + 2]));
                            s += 1;
                        }
                    }
                }
            }
        }
        Ok(Self(tab))
    }
    #[inline]
    fn rank(&self, mut w: u64, stride: usize) -> usize {
        let (mut t, mut rank) = (0, 0);
        while w != 0 {
            let v = w as u8;
            rank += self.0[t][v as usize];
            t += stride + v.count_ones() as usize;
            w >>= 8;
        }
        rank
    }
}
fn words(o: usize, z: usize, w: u64, visit: &mut impl FnMut(u64) -> Result<()>) -> Result<()> {
    if z == 0 {
        return visit(w | ((1 << o) - 1));
    }
    words(o, z - 1, w, visit)?;
    if o > z {
        words(o - 1, z, w | (1 << (o + z - 1)), visit)?;
    }
    Ok(())
}
// Mark j stores the block containing the smallest achievable last
// value of a rise of length j. The first is always block zero.
// A sentinel one past the blocks means absent. Enumerate weakly
// increasing tuples in the same colex order as their binomial rank.
fn marks(
    t: &mut [usize],
    len: usize,
    k: usize,
    visit: &mut impl FnMut(&[usize]) -> Result<()>,
) -> Result<()> {
    if len == 0 {
        return visit(t);
    }
    for i in 0..=k {
        t[len - 1] = i;
        marks(t, len - 1, i, visit)?;
    }
    Ok(())
}
fn shifted(t: &[usize], c: &Binomial, i: usize, left: usize, right: usize, k: usize) -> usize {
    if t.is_empty() {
        return 0;
    }
    let mut r = 0;
    let mut changed = i == 0;
    for (j, &x) in t.iter().enumerate() {
        let y = if x < i {
            x
        } else if !changed {
            changed = true;
            (i - left).min(k)
        } else {
            x + 1 - left - right
        };
        r += c[y + j][j + 1];
    }
    r
}
fn low(n: usize) -> u64 {
    (1 << n) - 1
}
fn open(w: u64, pos: usize, n: usize) -> u64 {
    let mask = low(pos);
    (w & mask) | (low(n) << pos) | ((w & !mask) << n)
}
struct Table {
    c: Box<Binomial>,
    ranks: Ranks,
    stride: usize,
    offsets: Vec<usize>,
    sizes: Vec<usize>,
}
impl Table {
    // Insert in each exposed gap. Each side can meet a block or
    // leave a gap. Attaching on the left first erases the adjacent
    // arc. On a right attachment move all its initial openings to the
    // threshold. Otherwise wrap the interval with a new link.
    fn extend(
        &self,
        word: (u64, usize),
        t: &[usize],
        limit: usize,
        ways: u128,
        next: &mut [u128],
        m: &mut Meter,
    ) -> Result<()> {
        let (w, k) = word;
        let bound = t.last().copied().unwrap_or(0);
        let mut prev = 0;
        for i in 0..=k {
            let prefix = w & low(2 * i);
            if prefix.count_ones() as usize != i {
                continue;
            }
            let suffix = w >> (2 * i);
            let q = suffix.trailing_ones() as usize;
            for left in 0..=usize::from(i > 0) {
                let a = if left == 0 {
                    prefix
                } else {
                    prefix & low(2 * prev) | ((prefix >> (2 * prev + 1)) << (2 * prev))
                };
                let h = i - left;
                let at = 2 * bound.min(h);
                for right in 0..=1 {
                    let size = k + 1 - left - right;
                    if size > limit {
                        continue;
                    }
                    let child = if right == 1 {
                        open(a, at, q) | ((suffix >> q) << (2 * h + q))
                    } else {
                        open(a, at, 1) | (suffix << (2 * h + 2))
                    };
                    let id = shifted(t, &self.c, i, left, right, size);
                    let r = self.ranks.rank(child, self.stride);
                    let ix = self.offsets[size] + self.sizes[size] * id + r;
                    m.spend(2 + t.len() + (2 * size).div_ceil(8))?;
                    next[ix] = next[ix].checked_add(ways).ok_or(WIDTH)?;
                }
            }
            prev = i;
        }
        Ok(())
    }
}
fn links(n: usize, rise: usize, m: &mut Meter) -> Result<u128> {
    let max = n / 2;
    if n >= BITS || rise == 0 || rise + 3 > n {
        return Err(WIDTH.into());
    }
    let extra = rise - 1;
    m.spend(TERMS * TERMS)?;
    m.reserve(TERMS * TERMS * 8)?;
    let c = binomial();
    let mut offsets = vec![0usize];
    let mut sizes = vec![];
    for k in 0..=max {
        let a = c[2 * k][k] / (k + 1);
        let nb = c[k + extra][extra];
        sizes.push(a);
        offsets.push(
            offsets[k]
                .checked_add(a.checked_mul(nb).ok_or(WIDTH)?)
                .ok_or(WIDTH)?,
        );
    }
    let len = offsets[max + 1];
    let bytes = len.checked_mul(32).ok_or(WIDTH)?;
    m.reserve(bytes)?;
    m.spend(len * 2)?;
    let ranks = Ranks::new(max, &c, m)?;
    let table = Table {
        c,
        ranks,
        stride: max + 1,
        offsets,
        sizes,
    };
    let mut buf = vec![0; extra];
    let mut prev = vec![0u128; len];
    let mut next = vec![0u128; len];
    prev[0] = 1;
    for step in 0..n {
        let limit = (step + 1).min(n - step - 1);
        next[..table.offsets[limit + 1]].fill(0);
        m.spend(table.offsets[limit + 1])?;
        for k in 0..=step.min(n - step) {
            let mut ix = table.offsets[k];
            m.spend(
                (table.offsets[k + 1] - ix)
                    .checked_mul(k + extra + 1)
                    .ok_or(WIDTH)?,
            )?;
            marks(&mut buf, extra, k, &mut |t| {
                words(k, k, 0, &mut |w| {
                    let val = prev[ix];
                    ix += 1;
                    if val == 0 {
                        return Ok(());
                    }
                    table.extend((w, k), t, limit, val, &mut next, m)
                })
            })?;
        }
        std::mem::swap(&mut prev, &mut next);
    }
    Ok(prev[0])
}

// An occurrence using the new last entry is the only one that can
// invalidate an otherwise admissible prefix. Keep a general comparison
// search when no compressed representation applies.
fn occurs(
    prefix: &[u8],
    rule: &[i64],
    chosen: &mut Vec<u8>,
    start: usize,
    m: &mut Meter,
) -> Result<bool> {
    let pos = chosen.len();
    let end = prefix.len() - (rule.len() - pos);
    let begin = if pos + 1 == rule.len() { end } else { start };
    for i in begin..=end {
        m.spend(pos + 1)?;
        if chosen
            .iter()
            .zip(rule)
            .all(|(&x, &r)| (x < prefix[i]) == (r < rule[pos]))
        {
            if pos + 1 == rule.len() {
                return Ok(true);
            }
            chosen.push(prefix[i]);
            let found = occurs(prefix, rule, chosen, i + 1, m)?;
            chosen.pop();
            if found {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn enumerate(prefix: &mut Vec<u8>, free: u64, rules: &[Vec<i64>], m: &mut Meter) -> Result<u128> {
    if free == 0 {
        return Ok(1);
    }
    let mut total = 0u128;
    let mut left = free;
    let mut chosen = vec![];
    while left != 0 {
        m.spend(1 + rules.len())?;
        let x = left.trailing_zeros() as u8;
        left &= left - 1;
        prefix.push(x);
        let mut valid = true;
        for r in rules {
            if prefix.len() >= r.len() && occurs(prefix, r, &mut chosen, 0, m)? {
                valid = false;
                break;
            }
        }
        if valid {
            total = total
                .checked_add(enumerate(prefix, free ^ (1 << x), rules, m)?)
                .ok_or(WIDTH)?;
        }
        prefix.pop();
    }
    Ok(total)
}
fn rise(p: &[i64]) -> Option<usize> {
    if p.len() < 4 {
        return None;
    }
    for reverse in [false, true] {
        let mut a = p.to_vec();
        if reverse {
            a.reverse();
        }
        let n = a.len();
        a.swap(n - 3, n - 2);
        if a.windows(2).all(|w| w[0] < w[1]) || a.windows(2).all(|w| w[0] > w[1]) {
            return Some(n - 3);
        }
    }
    None
}
pub(in super::super) struct Plan {
    n: u16,
    rules: Vec<Vec<i64>>,
}
impl Plan {
    pub(super) fn new(n: u16, c: &[Subsequence]) -> Result<Self> {
        if n as usize >= BITS || c.is_empty() {
            return Err(INVALID.into());
        }
        let mut rules = vec![];
        for Subsequence { avoids: p } in c {
            if p.is_empty() || p.iter().collect::<std::collections::BTreeSet<_>>().len() != p.len()
            {
                return Err(INVALID.into());
            }
            if p.len() <= n.into() {
                rules.push(p.clone());
            }
        }
        Ok(Self { n, rules })
    }
    pub(super) fn count(&self, m: &mut Meter) -> Result<Int> {
        use characters::Restriction::*;
        let n = self.n as usize;
        let limits = self
            .rules
            .iter()
            .map(|r| {
                let k = r.len() as u16 - 1;
                if r.windows(2).all(|w| w[0] < w[1]) {
                    Some(LongestIncreasingAtMost(k))
                } else if r.windows(2).all(|w| w[0] > w[1]) {
                    Some(LongestDecreasingAtMost(k))
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>();
        if let Some(bounds) = limits {
            return characters::bounded_orders(self.n, &bounds, m);
        }
        if let [r] = &self.rules[..] {
            if let Some(p) = rise(r) {
                return links(n, p, m).map(Int::from);
            }
        }
        enumerate(&mut vec![], low(n), &self.rules, m).map(Int::from)
    }
}
