//! Recover a rectangular grid from its inequalities. Each new row
//! removes a perfect matching of columns to the remaining symbols.
use super::{Answer, Domain, Graph, Node, ResourceUsage, Result, EXHAUSTED, OVERFLOW};

#[path = "goal_block_arrays.rs"]
mod blocks;

pub(super) struct Rectangle {
    block: Option<(usize, usize)>,
    n: usize,
    height: usize,
    work: usize,
}
impl Rectangle {
    pub(super) fn compile(g: &Graph) -> Option<Self> {
        let Domain::Finite(values) = g.domains.first()? else {
            return None;
        };
        let n = values.len();
        let size = g.domains.len();
        if !(2..=MAX).contains(&n)
            || size < 2 * n
            || size > n * n
            || size % n != 0
            || !g.distinct.is_empty()
            || g.rows.is_empty()
        {
            return None;
        }
        let mut alphabet = values.clone();
        alphabet.sort_unstable();
        alphabet.dedup();
        if alphabet.len() != n {
            return None;
        }
        for domain in &g.domains {
            let Domain::Finite(v) = domain else {
                return None;
            };
            if v != values {
                let mut other = v.clone();
                other.sort_unstable();
                if other != alphabet {
                    return None;
                }
            }
        }
        let mut closed: Vec<u128> = (0..size).map(|i| 1 << i).collect();
        for &(a, rel, b) in &g.rows {
            let (Node::Var(i), "!=", Node::Var(j)) = (&g.nodes[a], rel, &g.nodes[b]) else {
                return None;
            };
            if i == j {
                return None;
            }
            closed[*i] |= 1 << j;
            closed[*j] |= 1 << i;
        }
        let work = g.rows.len() + size * size;
        if size == n * n && closed[0].count_ones() as usize > 2 * n - 1 {
            let shape = blocks::shape(n, &closed)?;
            return Some(Self {
                n,
                height: n,
                block: Some(shape),
                work: work + n * size * size,
            });
        }
        // Adjacent cells share exactly one line. The intersection of
        // their closed neighborhoods is that entire line.
        let other = (closed[0] & !1).trailing_zeros() as usize;
        let x = closed[0] & closed.get(other)?;
        let y = (closed[0] ^ x) | 1;
        let (w, h) = (x.count_ones() as usize, y.count_ones() as usize);
        if w.max(h) != n || w * h != size {
            return None;
        }
        let mut cells = Vec::with_capacity(size);
        for (i, &neighbors) in closed.iter().enumerate() {
            let bit = 1 << i;
            let position = |line| {
                if line & bit != 0 {
                    bit
                } else {
                    neighbors & line
                }
            };
            let (a, b) = (position(x), position(y));
            if !a.is_power_of_two() || !b.is_power_of_two() {
                return None;
            }
            for (j, &(p, q)) in cells.iter().enumerate() {
                if (a, b) == (p, q) || (a == p || b == q) != (neighbors >> j & 1 != 0) {
                    return None;
                }
            }
            cells.push((a, b));
        }
        Some(Self {
            n,
            height: size / n,
            work,
            block: None,
        })
    }
    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        spend(left, self.work)?;
        let n = self.n;
        // Relabel symbols to fix the first row. If just one row is
        // omitted it can be filled uniquely by the remaining matching.
        let mut rows = [0; MAX];
        for (i, row) in rows[..n].iter_mut().enumerate() {
            *row = ((1 << n) - 1) ^ (1 << i);
        }
        let mut search = Search {
            n,
            stop: if self.height == n - 1 {
                0
            } else {
                n - self.height
            },
            left,
            memo: Memo::default(),
            stored: 0,
            usage,
        };
        let count = if let Some((r, c)) = self.block {
            blocks::count(r, c, &mut search)?
        } else {
            search
                .count(rows, n - 1)?
                .checked_mul((1..=n as u128).product())
                .ok_or(OVERFLOW)?
        };
        Ok(Answer::Count {
            count: count.to_string(),
        })
    }
}

fn spend(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    Ok(())
}
const MAX: usize = 9;
type Masks = [u16; MAX];
type Profiles = [u32; MAX];
type Blocks = [(u16, u16); MAX];
type Memo = std::collections::HashMap<Profiles, Vec<(Masks, u128)>>;

// Group the rows by the histogram of their distances to other rows.
// Equal cardinalities make each distance even, at most eight, so each
// bin occupies four bits. This is only an index into the memo.
fn rank(mut rows: Masks, n: usize) -> (Profiles, Masks) {
    let mut profiles = [0u32; MAX];
    for i in 0..n {
        for &r in &rows[..n] {
            profiles[i] += 1 << ((rows[i] ^ r).count_ones() * 2);
        }
    }
    // Distinguish more classes by weighting neighboring profiles
    // by squared intersection size. Each sum is at most
    // (1 + 9 * 9^2) * 9 * 16^4, which fits u32.
    let mut decorated = [(0u32, 0); MAX];
    for i in 0..n {
        let mut h = profiles[i];
        for j in 0..n {
            h += profiles[j] * (rows[i] & rows[j]).count_ones().pow(2);
        }
        decorated[i] = (h, rows[i]);
    }
    decorated[..n].sort_unstable();
    let mut keys = [0; MAX];
    for (i, (k, r)) in decorated.into_iter().enumerate() {
        keys[i] = k;
        rows[i] = r;
    }
    (keys, rows)
}

// Try row bijections within each profile. Each block contains the
// columns having a particular prefix of chosen rows, in the two graphs.
// Equal block sizes at full depth certify a column bijection too.
fn same(
    a: &Masks,
    b: &Masks,
    key: &Profiles,
    i: usize,
    rest: u16,
    blocks: &Blocks,
    left: &mut usize,
) -> Result<bool> {
    if rest == 0 {
        return Ok(true);
    }
    let mut choices = rest;
    while choices != 0 {
        let j = choices.trailing_zeros() as usize;
        if key[j] != key[i] {
            break;
        }
        choices &= choices - 1;
        spend(left, 1)?;
        let mut split = [(0, 0); MAX];
        let mut k = 0;
        for &(x, y) in blocks {
            if x == 0 {
                break;
            }
            let (s, t) = (x & a[i], y & b[j]);
            if s.count_ones() != t.count_ones() {
                k = 0;
                break;
            }
            if s != 0 {
                split[k] = (s, t);
                k += 1;
            }
            if s != x {
                split[k] = (s ^ x, t ^ y);
                k += 1;
            }
        }
        if k != 0 && same(a, b, key, i + 1, rest ^ (1 << j), &split, left)? {
            return Ok(true);
        }
    }
    Ok(false)
}

struct Search<'a> {
    n: usize,
    stop: usize,
    left: &'a mut usize,
    memo: Memo,
    stored: usize,
    usage: &'a mut ResourceUsage,
}
impl Search<'_> {
    fn count(&mut self, rows: Masks, degree: usize) -> Result<u128> {
        if degree <= self.stop || degree == 1 {
            return Ok(1);
        }
        let full = (1 << self.n) - 1;
        spend(self.left, 2 * self.n * self.n)?;
        let (key, mut rows) = rank(rows, self.n);
        if let Some(class) = self.memo.get(&key) {
            let mut blocks = [(0, 0); MAX];
            blocks[0] = (full, full);
            for (prev, value) in class {
                if same(prev, &rows, &key, 0, full, &blocks, self.left)? {
                    return Ok(*value);
                }
            }
        }
        // For a full decomposition a chosen edge occurs in one
        // matching. Move it first, then restore its possible positions.
        // Partial decompositions need not contain that edge.
        let total = if self.stop == 0 {
            let bit = rows[0] & rows[0].wrapping_neg();
            rows[0] ^= bit;
            let v = self.matching(&mut rows, degree, 1, full ^ bit)?;
            rows[0] ^= bit;
            v.checked_mul(degree as u128).ok_or(OVERFLOW)?
        } else {
            self.matching(&mut rows, degree, 0, full)?
        };
        self.stored += 1;
        self.usage
            .table(self.stored * size_of::<(Profiles, Masks, u128)>())?;
        self.memo.entry(key).or_default().push((rows, total));
        Ok(total)
    }

    fn matching(&mut self, rows: &mut Masks, degree: usize, i: usize, free: u16) -> Result<u128> {
        if free == 0 {
            return self.count(*rows, degree - 1);
        }
        let mut choices = rows[i] & free;
        spend(self.left, 1 + choices.count_ones() as usize)?;
        let mut sum = 0u128;
        while choices != 0 {
            let bit = choices & choices.wrapping_neg();
            choices ^= bit;
            rows[i] ^= bit;
            sum = sum
                .checked_add(self.matching(rows, degree, i + 1, free ^ bit)?)
                .ok_or(OVERFLOW)?;
            rows[i] ^= bit;
        }
        Ok(sum)
    }
}

#[test]
fn the_same_distance_histogram_can_hide_different_decompositions() {
    // One 12-cycle and two 6-cycles each have two intersecting
    // neighbors per row. Only the latter admits four ordered splits.
    let a = [3, 6, 12, 24, 48, 33, 0, 0, 0];
    let b = [3, 6, 5, 24, 48, 40, 0, 0, 0];
    assert_eq!(rank(a, 6).0, rank(b, 6).0);
    let mut usage = ResourceUsage::new(crate::goal::Resources::default());
    let mut left = 10_000;
    let mut search = Search {
        n: 6,
        stop: 0,
        left: &mut left,
        usage: &mut usage,
        memo: Memo::default(),
        stored: 0,
    };
    assert_eq!(search.count(a, 2), Ok(2));
    assert_eq!(search.count(b, 2), Ok(4));
    assert_eq!(search.stored, 2);
    assert_eq!(search.count([3, 5, 10, 20, 40, 48, 0, 0, 0], 2), Ok(2));
    assert_eq!(search.stored, 2);
}
