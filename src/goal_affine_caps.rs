//! Recover ternary affine coordinates from forbidden triples.
//! Three parallel sections reduce the dimension by one.
use super::{bits, spend, ResourceUsage, Result, Set};
use std::collections::{btree_map::Entry, BTreeMap};

pub(super) struct Geometry {
    parts: Vec<Vec<usize>>,
    free: Set,
}

// Third point on a line, with the convention that close(x,x)=x.
fn close(mut x: usize, mut y: usize) -> usize {
    let (mut value, mut scale) = (0, 1);
    while x + y > 0 {
        value += scale * ((6 - x % 3 - y % 3) % 3);
        scale *= 3;
        x /= 3;
        y /= 3;
    }
    value
}

impl Geometry {
    pub(super) fn read(n: usize, triples: &[Set]) -> Option<Self> {
        let mut third = vec![vec![n; n]; n];
        for &s in triples {
            for i in bits(s) {
                for j in bits(s ^ (1 << i)) {
                    let k = (s ^ (1 << i) ^ (1 << j)).trailing_zeros() as usize;
                    if third[i][j] != n && third[i][j] != k {
                        return None;
                    }
                    third[i][j] = k
                }
            }
        }
        // A component must be complete: every two different
        // points in it must determine a unique forbidden triple.
        let mut free = 0;
        let mut parts = vec![];
        let mut seen = 0;
        for i in 0..n {
            if seen & (1u128 << i) != 0 {
                continue;
            }
            let component = (0..n)
                .filter(|&j| third[i][j] != n || i == j)
                .fold(0u128, |m, j| m | 1 << j);
            if seen & component != 0 {
                return None;
            }
            if component.count_ones() == 1 {
                free |= component;
                continue;
            }
            // Each section is stored in one u32, with room for
            // the shift used to construct the initial domain.
            if component.count_ones() / 3 >= u32::BITS {
                return None;
            }
            for x in bits(component) {
                third[x][x] = x;
                if (0..n).any(|j| (third[x][j] != n) != (component & (1 << j) != 0)) {
                    return None;
                }
            }
            parts.push(coordinates(&third, component)?);
            seen |= component;
        }
        Some(Self { parts, free })
    }

    pub(super) fn maximum(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Set> {
        let mut answer = self.free;
        // Isomorphic components use a single search for this request.
        let mut solved = BTreeMap::new();
        for labels in &self.parts {
            let n = labels.len();
            spend(left, n * n)?;
            let s = match solved.entry(n) {
                Entry::Vacant(e) => *e.insert(maximum(n / 3, left, usage)?),
                Entry::Occupied(e) => *e.get(),
            };
            for i in bits(s) {
                answer |= 1 << labels[i]
            }
        }
        Ok(answer)
    }
}

fn coordinates(third: &[Vec<usize>], points: Set) -> Option<Vec<usize>> {
    // Choose an origin and extend an affine basis using x+y = -close(x,y).
    let origin = points.trailing_zeros() as usize;
    let mut labels = vec![origin];
    let mut rest = points ^ (1 << origin);
    while rest != 0 {
        let y = rest.trailing_zeros() as usize;
        let m = labels.len();
        for offset in [y, third[origin][y]] {
            for j in 0..m {
                let z = third[origin][third[labels[j]][offset]];
                if rest & (1 << z) == 0 {
                    return None;
                }
                rest ^= 1 << z;
                labels.push(z)
            }
        }
    }
    // Check every pair independently of the choice of basis.
    for (i, &x) in labels.iter().enumerate() {
        for (j, &y) in labels.iter().enumerate() {
            if third[x][y] != labels[close(i, j)] {
                return None;
            }
        }
    }
    Some(labels)
}

fn maximum(width: usize, left: &mut usize, usage: &mut ResourceUsage) -> Result<Set> {
    let mut tables = usage.tables();
    tables.reserve((width * width + width + 1) * size_of::<u32>())?;
    let lines: Vec<Vec<_>> = (0..width)
        .map(|i| (0..width).map(|j| 1u32 << close(i, j)).collect())
        .collect();
    let full = (1u32 << width) - 1;
    let mut sections = vec![vec![]; width + 1];
    sections[0].push(0);
    // A nonempty section can be translated to contain zero.
    extend(&lines, full ^ 1, 1, left, &mut |s| {
        tables.reserve(size_of::<u32>())?;
        sections[s.count_ones() as usize].push(s);
        Ok(false)
    })?;
    let max = sections.iter().rposition(|v| !v.is_empty()).unwrap();
    // Permute the layers into decreasing size. Translations of the
    // first two are independent: translate the third by minus their
    // sum. A common invertible linear map normalizes the first layer.
    for total in (1..=max * 3).rev() {
        for a in (total.div_ceil(3)..=max.min(total)).rev() {
            for &x in sections[a].iter().filter(|&&s| normal(s)) {
                let mut banned = vec![0u32; width];
                spend(left, a * width)?;
                for i in bits(x.into()) {
                    for (v, &b) in banned.iter_mut().zip(&lines[i]) {
                        *v |= b
                    }
                }
                for b in ((total - a).div_ceil(2)..=a.min(total - a)).rev() {
                    let c = (total - a - b) as u32;
                    for &y in &sections[b] {
                        spend(left, b + 1)?;
                        let free = bits(y.into()).fold(full, |s, j| s & !banned[j]);
                        if free.count_ones() < c {
                            continue;
                        }
                        let mut z = 0;
                        if extend(&lines, free, 0, left, &mut |s| {
                            z = s;
                            Ok(s.count_ones() == c)
                        })? {
                            return Ok(Set::from(x)
                                | (Set::from(y) << width)
                                | (Set::from(z) << (2 * width)));
                        }
                    }
                }
            }
        }
    }
    Err("empty affine selection".into())
}

// A basis drawn from the first layer can be sent to the initial
// coordinate vectors. Lower-dimensional spans are included.
fn normal(s: u32) -> bool {
    let mut e = 1;
    while s >> e != 0 {
        if s & (1 << e) == 0 {
            return false;
        }
        e *= 3;
    }
    true
}

fn extend(
    lines: &[Vec<u32>],
    mut free: u32,
    selected: u32,
    left: &mut usize,
    visit: &mut impl FnMut(u32) -> Result<bool>,
) -> Result<bool> {
    spend(left, 1)?;
    if visit(selected)? {
        return Ok(true);
    }
    while free != 0 {
        let i = free.trailing_zeros() as usize;
        free &= free - 1;
        spend(left, selected.count_ones() as usize)?;
        let next = bits(selected.into()).fold(free, |s, j| s & !lines[i][j]);
        if extend(lines, next, selected | (1 << i), left, visit)? {
            return Ok(true);
        }
    }
    Ok(false)
}
