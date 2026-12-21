//! Factor rectangular block designs by the column sets of a band.
//! For each band the original Latin matching recursion counts row orders.
use super::{spend, Masks, Profiles, Result, Search, MAX, OVERFLOW};
use crate::goal::bits;
use std::collections::{BTreeSet, HashMap};

// Lines crossing in a single cell recover the two axes. A block never
// intersects an axis in a singleton. Check the entire incidence graph
// after recovery so missing or extra comparisons cannot be ignored.
pub(super) fn shape(n: usize, closed: &[u128]) -> Option<(usize, usize)> {
    let full = (1u128 << (n * n)) - 1;
    let size = |s: u128| s.count_ones() as usize;
    let mut groups = BTreeSet::new();
    for (i, &neighbors) in closed.iter().enumerate() {
        for j in bits(neighbors).filter(|&j| j < i) {
            let s = neighbors & closed[j];
            if size(s) == n && bits(s).all(|x| closed[x] & s == s) {
                groups.insert(s);
            }
        }
    }
    if groups.len() != 3 * n {
        return None;
    }
    let line = |s: u128| groups.iter().any(|&v| size(s & v) == 1);
    let initial = groups.iter().copied().find(|&s| line(s))?;
    let (mut rows, mut cols, mut boxes) = (vec![], vec![], vec![]);
    for &s in &groups {
        if !line(s) {
            boxes.push(s)
        } else if size(s & initial) == 1 {
            cols.push(s)
        } else {
            rows.push(s)
        }
    }
    for family in [&rows, &cols, &boxes] {
        if family.len() != n || family.iter().fold(0, |t, s| t | s) != full {
            return None;
        }
    }
    if rows.iter().any(|&x| cols.iter().any(|&y| size(x & y) != 1)) {
        return None;
    }
    // Projection of each block must be a complete Cartesian rectangle.
    // The projected blocks on each axis must themselves form a partition.
    let project = |lines: &[u128]| {
        let mut parts = BTreeSet::new();
        for &s in &boxes {
            parts.insert(lines.iter().filter(|&&v| v & s != 0).fold(0, |u, v| u | v));
        }
        let length = size(*parts.first()?) / n;
        (length >= 2 && parts.len() * length == n && parts.iter().all(|&p| size(p) == n * length))
            .then_some(length)
    };
    let (r, c) = (project(&rows)?, project(&cols)?);
    if r * c != n
        || closed.iter().enumerate().any(|(i, &s)| {
            groups
                .iter()
                .filter(|&&t| t >> i & 1 != 0)
                .fold(0, |v, t| v | t)
                != s
        })
    {
        return None;
    }
    // Transposition preserves counts and minimizes the number of bands.
    Some((r.max(c), r.min(c)))
}

type Labels = [usize; MAX];
fn permutations(n: usize, i: usize, order: &mut Labels, f: &mut impl FnMut(&Labels)) {
    if i == n {
        f(order);
        return;
    }
    for j in i..n {
        order.swap(i, j);
        permutations(n, i + 1, order, f);
        order.swap(i, j);
    }
}
fn partitions(r: usize, c: usize, remaining: u16, mask: &mut Masks, out: &mut Vec<Masks>) {
    if remaining == 0 {
        out.push(*mask);
        return;
    }
    let i = c - remaining.count_ones() as usize / r;
    let first = remaining & remaining.wrapping_neg();
    let mut s = remaining;
    while s != 0 {
        if s & first != 0 && s.count_ones() as usize == r {
            mask[i] = s;
            partitions(r, c, remaining ^ s, mask, out);
        }
        s = (s - 1) & remaining;
    }
}
// Each partition is ordered by the least symbol of each part.
fn key(mut p: Masks, c: usize) -> Masks {
    p[..c].sort_unstable_by_key(|x| x.trailing_zeros());
    p
}

struct Bands {
    r: usize,
    c: usize,
    parts: Vec<Masks>,
    index: HashMap<Masks, usize>,
    standard: Vec<Vec<usize>>,
    generators: Vec<Vec<usize>>,
    joins: Vec<Vec<(usize, usize)>>,
    fill: Vec<u128>,
}
impl Bands {
    // One relabeling simultaneously acts on every block of the band.
    fn action(&self, labels: &Labels) -> Vec<usize> {
        self.parts
            .iter()
            .map(|p| {
                let mut q = [0; MAX];
                for i in 0..self.c {
                    for x in bits(p[i].into()) {
                        q[i] |= 1 << labels[x]
                    }
                }
                self.index[&key(q, self.c)]
            })
            .collect()
    }
    fn new(r: usize, c: usize) -> Self {
        let n = r * c;
        let mut parts = vec![];
        partitions(r, c, (1 << n) - 1, &mut [0; MAX], &mut parts);
        let index = parts.iter().enumerate().map(|(i, &p)| (p, i)).collect();
        Self {
            r,
            c,
            parts,
            index,
            standard: vec![],
            generators: vec![],
            joins: vec![],
            fill: vec![],
        }
    }
    fn prepare(&mut self, left: &mut usize) -> Result<()> {
        let n = self.r * self.c;
        let count = self.parts.len();
        let identity = std::array::from_fn(|i| i);
        // Any ordering of the first partition can be fixed. Adjacent
        // swaps inside a part generate a subgroup of its stabilizer.
        for &mask in &self.parts[0][..self.c] {
            let labels = bits(mask.into()).collect::<Vec<_>>();
            for p in labels.windows(2) {
                let mut g = identity;
                g.swap(p[0], p[1]);
                self.generators.push(self.action(&g));
            }
        }
        for j in 1..self.c {
            let mut g = identity;
            for (a, b) in bits(self.parts[0][j - 1].into()).zip(bits(self.parts[0][j].into())) {
                g.swap(a, b);
            }
            self.generators.push(self.action(&g));
        }
        for p in &self.parts {
            spend(left, count * n)?;
            let mut g = identity;
            for (x, y) in p.iter().zip(&self.parts[0]).take(self.c) {
                for (a, b) in bits((*x).into()).zip(bits((*y).into())) {
                    g[a] = b;
                }
            }
            self.standard.push(self.action(&g));
        }
        // For each column set the last band is forced after the
        // penultimate one. With at most nine symbols the shorter side
        // of a nontrivial block is two or three.
        if self.c == 3 {
            let mut orders = vec![];
            permutations(self.c, 0, &mut identity.clone(), &mut |q| orders.push(*q));
            for p in &self.parts {
                let mut choices = vec![];
                spend(left, count * orders.len() * self.c)?;
                for (j, q) in self.parts.iter().enumerate() {
                    for perm in &orders {
                        let mut last = [0; MAX];
                        if (0..self.c).all(|a| {
                            let (x, y) = (p[a], q[perm[a]]);
                            last[a] = ((1 << n) - 1) ^ (x | y);
                            x & y == 0
                        }) {
                            choices.push((j, self.index[&key(last, self.c)]));
                        }
                    }
                }
                self.joins.push(choices);
            }
        }
        Ok(())
    }
    fn code(&self, band: &Labels, map: &[usize]) -> usize {
        band[1..self.r]
            .iter()
            .fold(0, |v, &p| v * self.parts.len() + map[p])
    }
    fn decode(&self, mut code: usize) -> Labels {
        let mut band = [0; MAX];
        for i in (1..self.r).rev() {
            band[i] = code % self.parts.len();
            code /= self.parts.len();
        }
        band
    }
    fn orbit(&mut self, root: usize, ways: u128, left: &mut usize) -> Result<usize> {
        let mut stack = vec![root];
        let mut size = 0;
        while let Some(i) = stack.pop() {
            if self.fill[i] != 0 {
                continue;
            }
            self.fill[i] = ways;
            size += 1;
            let mut x = self.decode(i);
            spend(left, self.r * (self.generators.len() + self.r))?;
            for g in &self.generators {
                stack.push(self.code(&x, g))
            }
            for j in 1..self.r - 1 {
                x.swap(j, j + 1);
                stack.push(self.code(&x, &self.standard[0]));
                x.swap(j, j + 1);
            }
        }
        Ok(size)
    }
    fn finish(&self, band: &Labels, pos: usize, b: &mut Labels, c: &mut Labels) -> Result<u128> {
        if pos == self.r {
            let value = |x: &Labels| self.fill[self.code(x, &self.standard[x[0]])];
            return value(b)
                .checked_mul(value(c))
                .ok_or_else(|| OVERFLOW.into());
        }
        let mut total = 0u128;
        for &(j, k) in &self.joins[band[pos]] {
            b[pos] = j;
            c[pos] = k;
            total = total
                .checked_add(self.finish(band, pos + 1, b, c)?)
                .ok_or(OVERFLOW)?;
        }
        Ok(total)
    }
}
pub(super) fn count(r: usize, c: usize, search: &mut Search<'_>) -> Result<u128> {
    if !(2..=3).contains(&c) {
        return Err("unsupported band width".into());
    }
    spend(search.left, 1 << (r * c))?;
    let mut x = Bands::new(r, c);
    let p = x.parts.len();
    let states = p.pow((r - 1) as u32);
    let bytes = states * (64 + 8 * r * c) + 32 * p * p + 512 * p;
    search.usage.table(bytes)?;
    x.prepare(search.left)?;
    x.fill = vec![0; states];
    let mut representatives = vec![];
    for i in 0..states {
        if x.fill[i] != 0 {
            continue;
        }
        let band = x.decode(i);
        let mut columns = [0; MAX];
        for j in 0..r {
            columns[j * c..(j + 1) * c].copy_from_slice(&x.parts[band[j]][..c]);
        }
        let ways = search.count(columns, r)?;
        if ways == 0 {
            return Err("regular incidence has no matching".into());
        }
        let size = x.orbit(i, ways, search.left)?;
        representatives.push((i, size));
    }
    search
        .usage
        .table(bytes + search.stored * size_of::<(Profiles, Masks, u128)>())?;
    let mut total = 0u128;
    for (i, size) in representatives {
        let band = x.decode(i);
        let rest = if c == 2 {
            x.fill[i]
        } else {
            let work = band[..r]
                .iter()
                .map(|&j| x.joins[j].len())
                .product::<usize>();
            spend(search.left, work * (2 * r + 1))?;
            x.finish(&band, 0, &mut [0; MAX], &mut [0; MAX])?
        };
        let term = x.fill[i]
            .checked_mul(rest)
            .and_then(|v| v.checked_mul(size as u128))
            .ok_or(OVERFLOW)?;
        total = total.checked_add(term).ok_or(OVERFLOW)?;
    }
    // Restore the choice of the first partition and ordered column
    // positions within every first-band block.
    let factor = p as u128 * (1..=c as u128).product::<u128>().pow(r as u32);
    total.checked_mul(factor).ok_or_else(|| OVERFLOW.into())
}
