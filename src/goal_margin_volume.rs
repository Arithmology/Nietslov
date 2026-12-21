//! Lattice volumes of transportation sections with uniform margins.
//! Recover the incidence matrix up to a coordinate permutation, then
//! count lattice dilates in symmetric tensor coordinates.
use super::{cycles::choose, Answer, Int, Meter, Result};
use crate::goal::polynomial_terms;
use num_integer::Integer;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PREFIX: &str = "Normalized transportation volume ";
const INVALID: &str = "expected a complete set of equal integral margins";
const WIDTH: usize = u16::BITS as usize; // sparse polynomial reader

// Accept exactly one positive integral total for each support. The
// coefficients and the constant can be scaled or moved across equality.
fn support(text: &str, symbols: &BTreeSet<&str>) -> Result<(BTreeSet<String>, u32)> {
    let (a, b) = text.split_once('=').ok_or(INVALID)?;
    let names = text
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| symbols.contains(s))
        .map(String::from)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let (terms, _) = polynomial_terms(&format!("({a})-({b})"), &names)?;
    let (mut value, mut scale) = (Int::zero(), None);
    let mut vars = BTreeSet::new();
    for (p, c) in terms {
        match p.iter().sum::<usize>() {
            0 => value = -c,
            1 => {
                if scale.as_ref().is_some_and(|s| *s != c) {
                    return Err(INVALID.into());
                }
                vars.insert(names[p.iter().position(|&x| x == 1).ok_or(INVALID)?].clone());
                scale = Some(c);
            }
            _ => return Err(INVALID.into()),
        }
    }
    let factor = scale.filter(|x| !x.is_zero()).ok_or(INVALID)?;
    let (x, rem) = value.div_rem(&factor);
    if !rem.is_zero() {
        return Err(INVALID.into());
    }
    Ok((vars, x.to_u32().filter(|&v| v > 0).ok_or(INVALID)?))
}

pub(crate) fn compile(rows: &[String], facts: &[String]) -> Result<String> {
    let mut symbols = BTreeSet::new();
    for row in rows {
        for name in row.strip_prefix("nonnegative ").ok_or(INVALID)?.split(',') {
            if !symbols.insert(name.trim()) {
                return Err(INVALID.into());
            }
        }
    }
    if symbols.len() > WIDTH * WIDTH {
        return Err(INVALID.into());
    }
    let mut supports = BTreeMap::new();
    for s in facts {
        let (vars, total) = support(s, &symbols)?;
        if supports.insert(vars, total).is_some_and(|old| old != total) {
            return Err(INVALID.into());
        }
    }
    let (first, _) = supports.first_key_value().ok_or(INVALID)?;
    let (a, b): (Vec<_>, Vec<_>) = supports
        .iter()
        .partition(|(v, _)| *v == first || v.is_disjoint(first));
    let uniform = |u: &[(&BTreeSet<String>, &u32)]| -> Result<usize> {
        let mut used = BTreeSet::new();
        let (_, v) = u.first().ok_or(INVALID)?;
        for &(s, x) in u {
            if x != *v || s.iter().any(|key| !used.insert(key)) {
                return Err(INVALID.into());
            }
        }
        if used.len() != symbols.len() {
            return Err(INVALID.into());
        }
        Ok(**v as usize)
    };
    let (r, c) = (uniform(&a)?, uniform(&b)?);
    let (h, w) = (a.len(), b.len());
    if h < 2
        || w < 2
        || h * r != w * c
        || a.iter()
            .any(|(x, _)| b.iter().any(|(y, _)| x.intersection(y).count() != 1))
    {
        return Err(INVALID.into());
    }
    // Normalize the common scale. Positive margins give a relative
    // interior point. Transposition and permutations preserve the lattice.
    Ok(format!("{PREFIX}[{},{},{}]", h.max(w), h.min(w), r.gcd(&c)))
}

pub(super) fn evaluate(raw: &str, m: &mut Meter) -> Result<Answer> {
    let [h, w, scale]: [usize; 3] = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if !(2..=WIDTH).contains(&w) || h < w || h > WIDTH || scale == 0 || scale > u32::MAX as usize {
        return Err(INVALID.into());
    }
    let d = (h - 1) * (w - 1);
    let g = h.gcd(&w);
    let last = (d + 1 - g) / 2;
    let mut points = vec![Int::one(); last + 1];
    // The incidence matrix is totally unimodular. Ehrhart reciprocity
    // translates all positive entries by one, shifting the dilation by g.
    m.spend(d + 1)?;
    // Reserve the largest rank space once. Every smaller dilation
    // reuses a prefix, including with allocators retaining freed blocks.
    let cap = last * (h / g);
    let len = choose(cap + w, w)
        .to_usize()
        .ok_or("column table width exceeded")?;
    m.reserve(len.checked_mul(16).ok_or("column table width exceeded")?)?;
    m.reserve((w + cap + 1) * size_of::<Pascal>())?;
    m.spend(len)?;
    let mut buffer = Vec::new();
    buffer
        .try_reserve_exact(len)
        .map_err(|_| "column table unavailable")?;
    for t in (1..=last).rev() {
        points[t] = lattice(h, w, t * (w / g), t * (h / g), m, &mut buffer)?;
    }
    let mut volume = Int::zero();
    for j in 0..=d {
        let offset = d - last;
        let (v, negative) = if j >= offset {
            (&points[j - offset], false)
        } else if j + g <= offset {
            (&points[offset - j - g], d % 2 != 0)
        } else {
            continue;
        };
        let term = choose(d, j) * v;
        if ((d - j) % 2 != 0) ^ negative {
            volume -= term
        } else {
            volume += term
        }
    }
    volume *= Int::from(scale).pow(d as u32);
    Ok(Answer::Value {
        value: volume.to_string(),
    })
}

// Sorted column sums x_1 <= ... <= x_w have dense rank
// sum_i binom(x_i+i-1,i). A single adjacent prefix operation on each
// coordinate lifts to a binomial update on a run of equal entries.
type Pascal = [usize; WIDTH + 1];
struct Layer<'a, 'b> {
    binom: Vec<Pascal>,
    values: &'a mut [u128],
    m: &'a mut Meter<'b>,
    target: usize,
    source: usize,
    step: usize,
}
#[derive(Clone, Copy, Default)]
struct Run {
    start: usize,
    len: usize,
}

impl Layer<'_, '_> {
    fn sweep(
        &mut self,
        slots: usize,
        high: usize,
        degree: usize,
        idx: usize,
        group: Run,
    ) -> Result<()> {
        self.m.spend(1)?;
        if slots == 0 {
            // The input of this row lives only at degree source.
            // Smaller degrees still hold earlier rows and are excluded.
            let mut value = self.values[idx];
            let mut prev = idx;
            for k in 1..=group.len.min(degree - self.source) {
                let j = group.start + k - 1;
                prev -= self.binom[self.step + j - 1][j];
                value += self.values[prev] * self.binom[group.len][k] as u128;
            }
            self.values[idx] = value;
            return Ok(());
        }
        let mut lo = (self.source + 1).saturating_sub(degree).div_ceil(slots);
        let mut hi = high.min(self.target - degree);
        if group.len == 0 {
            lo = lo.max(self.step);
            if slots == 1 {
                hi = hi.min(self.step)
            }
        }
        // Descending rank keeps every predecessor at its old value.
        for x in (lo..=hi).rev() {
            let next = if x == self.step {
                Run {
                    start: slots - 1,
                    len: group.len + 1,
                }
            } else {
                group
            };
            self.sweep(
                slots - 1,
                x,
                degree + x,
                idx + self.binom[x + slots - 1][slots],
                next,
            )?;
        }
        Ok(())
    }
    fn join(
        &mut self,
        v: &mut [usize],
        i: usize,
        high: usize,
        sum: usize,
        cap: usize,
    ) -> Result<Int> {
        self.m.spend(1)?;
        if i == 0 {
            let (mut a, mut b, mut orbit) = (0, 0, 1usize);
            let mut run = 0;
            for (j, &x) in v.iter().enumerate() {
                a += self.binom[x + j][j + 1];
                b += self.binom[cap - v[v.len() - 1 - j] + j][j + 1];
                run = if j != 0 && x == v[j - 1] { run + 1 } else { 1 };
                orbit = orbit * (j + 1) / run;
            }
            return Ok(Int::from(self.values[a]) * self.values[b] * orbit);
        }
        let mut total = Int::zero();
        for x in sum.div_ceil(i)..=high.min(sum) {
            v[i - 1] = x;
            total += self.join(v, i - 1, x, sum - x, cap)?;
        }
        Ok(total)
    }
}
fn lattice(
    h: usize,
    w: usize,
    r: usize,
    c: usize,
    m: &mut Meter,
    buffer: &mut Vec<u128>,
) -> Result<Int> {
    // For fixed partial column sums the last row is forced. Even during
    // a prefix operation each choice of prior rows enters at most once.
    let upper = choose(r + w - 1, w - 1).pow(((h - 1) / 2) as u32);
    if upper.to_u128().is_none() {
        return Err("row multiplicity width exceeded".into());
    }
    let len = choose(c + w, w)
        .to_usize()
        .ok_or("column table width exceeded")?;
    if !buffer.is_empty() {
        m.spend(len)?
    }
    buffer.clear();
    buffer.resize(len, 0);
    let mut binom = vec![[0; WIDTH + 1]; c + w + 1];
    for i in 0..binom.len() {
        binom[i][0] = 1;
        for j in 1..=w.min(i) {
            binom[i][j] = binom[i - 1][j - 1] + binom[i - 1][j];
        }
    }
    let mut layer = Layer {
        binom,
        values: buffer,
        m,
        source: 0,
        target: 0,
        step: 0,
    };
    layer.values[0] = 1;
    for i in 0..h.div_ceil(2) {
        layer.source = r * i;
        layer.target = r * (i + 1);
        for t in 1..=c {
            layer.step = t;
            layer.sweep(w, c, 0, 0, Run::default())?;
        }
    }
    layer.join(&mut vec![0; w], w, c, h / 2 * r, c)
}
