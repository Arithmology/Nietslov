//! Genus-zero reconstruction in a complex projective space from the
//! divisor axiom and the two splittings of the four-pointed line.
use super::{choose, Curves, Incidence, Int, Meter, One, Result, Zero, INVALID};
use std::collections::BTreeMap;

pub(super) fn marks(c: &Curves, v: &[Incidence]) -> Result<Vec<usize>> {
    if c.genus != 0
        || c.degree == 0
        || c.projective_space < 2
        || !v.iter().any(|a| matches!(a, Incidence::Irreducible))
    {
        return Err(INVALID.into());
    }
    let r = c.projective_space as usize;
    let mut remaining = (r + 1) * c.degree as usize + r - 3;
    let mut marks = vec![];
    for condition in v {
        let (codim, n) = match *condition {
            Incidence::Irreducible => continue,
            Incidence::GeneralPoints(n) => (r, n as usize),
            Incidence::GeneralLinearSpaces { codimension, count } => {
                (codimension as usize, count as usize)
            }
        };
        if !(2..=r).contains(&codim) {
            return Err(INVALID.into());
        }
        remaining = remaining
            .checked_sub((codim - 1) * n)
            .ok_or("excess incidence conditions")?;
        marks.extend(std::iter::repeat_n(codim, n));
    }
    if remaining > 0 {
        return Err("incidences do not determine a finite count".into());
    }
    Ok(marks)
}
struct Theory {
    r: usize,
    cache: BTreeMap<(usize, Vec<usize>), Int>,
}

impl Theory {
    fn number(&mut self, d: usize, mut marks: Vec<usize>, m: &mut Meter) -> Result<Int> {
        m.spend(1)?;
        let r = self.r;
        if marks.iter().any(|&v| v == 0 || v > r)
            || marks.iter().map(|&v| v - 1).sum::<usize>() != (r + 1) * d + r - 3
        {
            return Ok(Int::zero());
        }
        let n = marks.len();
        marks.retain(|&x| x != 1);
        let factor = Int::from(d).pow((n - marks.len()) as u32);
        marks.sort_unstable();
        if marks.len() == 2 && d == 1 && marks == [r, r] {
            return Ok(factor);
        }
        let key = (d, marks);
        if let Some(v) = self.cache.get(&key) {
            return Ok(v * factor);
        }
        let a = &key.1;
        if a.len() < 3 {
            return Err("insufficient primary insertions".into());
        }
        // Break the least codimension into x and the hyperplane. Each
        // degree-zero bubble multiplies two incident cohomology classes.
        let (x, b, c) = (a[0] - 1, a[a.len() - 2], a[a.len() - 1]);
        let rest = &a[1..a.len() - 2];
        let merge = |t: [usize; 3]| t.into_iter().chain(rest.iter().copied()).collect();
        let mut v = self.number(d, merge([x + b, 1, c]), m)?
            + self.number(d, merge([x, b, c + 1]), m)?
            - self.number(d, merge([x, 1, b + c]), m)?;
        // Split the other labeled incidences in groups of equal degree.
        let mut groups = Vec::new();
        for run in rest.chunk_by(|a, b| a == b) {
            groups.push((run[0], run.len()));
        }
        let mut counts = vec![0; groups.len()];
        loop {
            m.spend(rest.len() + d)?;
            let mut ways = Int::one();
            let (mut left, mut right) = (vec![], vec![]);
            for (&(class, n), &k) in groups.iter().zip(&counts) {
                ways *= choose(n, k);
                left.extend(std::iter::repeat_n(class, k));
                right.extend(std::iter::repeat_n(class, n - k));
            }
            let cost = left.iter().map(|a| a - 1).sum::<usize>();
            for e in 1..d {
                for (y, z, sign) in [(b, 1, 1), (1, b, -1)] {
                    // The dimension axiom selects the unique dual pair
                    // at the node. Inserting a unit at positive degree
                    // gives zero, so both classes must be positive.
                    let dim = (r + 1) * e + r;
                    if dim <= x + y + cost {
                        continue;
                    }
                    let u = dim - x - y - cost;
                    if u >= r {
                        continue;
                    }
                    let mut l = left.clone();
                    l.extend([x, y, u]);
                    let part = self.number(e, l, m)?;
                    if part.is_zero() {
                        continue;
                    }
                    let mut t = right.clone();
                    t.extend([z, c, r - u]);
                    v += sign * &ways * part * self.number(d - e, t, m)?;
                }
            }
            let mut i = 0;
            while i < counts.len() && counts[i] == groups[i].1 {
                counts[i] = 0;
                i += 1;
            }
            if i == counts.len() {
                break;
            }
            counts[i] += 1;
        }
        m.reserve(key.1.len() * size_of::<usize>() + size_of::<(Vec<usize>, Int)>())?;
        self.cache.insert(key, v.clone());
        Ok(v * factor)
    }
}
pub(super) fn number(c: &Curves, v: &[Incidence], m: &mut Meter) -> Result<Int> {
    let a = marks(c, v)?;
    Theory {
        r: c.projective_space as usize,
        cache: BTreeMap::new(),
    }
    .number(c.degree as usize, a, m)
}
