//! Count a bounded part of a Markov–Hurwitz variety by Vieta descent.
//! Every nonminimal sorted solution has a unique smaller parent.
use super::{Answer, Predicate, Problem, Result, Terms, Q};
use crate::Nat;
use num_traits::{ToPrimitive, Zero};
use std::cmp::Ordering;

// Recognize the normalized polynomial, independent of order or a
// common rational multiplier. Only a mandatory equality can generate.
fn multiplier(row: &Terms, n: usize) -> Option<u64> {
    if row.len() != n + 1 {
        return None;
    }
    let mut squares = 0usize;
    let (mut a, mut b) = (None, None);
    for (m, c) in row {
        if m.iter().all(|&e| e == 1) {
            b = Some(c);
            continue;
        }
        let j = m.iter().position(|&e| e == 2)?;
        if m.iter().sum::<usize>() != 2 || a.is_some_and(|x| x != c) {
            return None;
        }
        squares |= 1 << j;
        a = Some(c);
    }
    let (a, b) = (a?, b?);
    if squares.count_ones() as usize != n || a.is_zero() || !(b % a).is_zero() {
        return None;
    }
    (-b / a).to_u64().filter(|&k| k > 0)
}
fn equation(f: &Predicate, p: &Problem) -> Option<(usize, u64)> {
    match f {
        Predicate::All(xs) => xs.iter().find_map(|x| equation(x, p)),
        Predicate::Atom(i, "=") => Some((*i, multiplier(&p.rows[*i].0, p.vars.len())?)),
        _ => None,
    }
}
pub(in crate::goal) struct Family {
    ranges: Vec<(u64, u64)>,
    caps: Vec<u64>,
    filters: Vec<Predicate>,
    row: usize,
    k: u64,
}

fn charge(left: &mut usize) -> Result<()> {
    *left = left.checked_sub(1).ok_or("budget exhausted")?;
    Ok(())
}

impl Family {
    pub(super) fn compile(p: &Problem, domains: &[&str], filters: Vec<Predicate>) -> Option<Self> {
        if !(3..=8).contains(&domains.len()) {
            return None;
        }
        let (row, k) = filters.iter().find_map(|f| equation(f, p))?;
        let ranges = domains
            .iter()
            .map(|s| {
                let (lo, hi) = s.split_once("..")?;
                let a = lo.trim().parse::<i32>().ok()?;
                let b = hi.trim().parse::<i32>().ok()?;
                (a > 0 && a <= b).then_some((a as u64, b as u64))
            })
            .collect::<Option<Vec<_>>>()?;
        let mut caps = ranges.iter().map(|&(_, b)| b).collect::<Vec<_>>();
        caps.sort_unstable();
        Some(Self {
            ranges,
            caps,
            filters,
            row,
            k,
        })
    }
    pub(super) fn count(&self, p: &Problem, left: &mut usize) -> Result<Answer> {
        let mut search = Search {
            f: self,
            p,
            left,
            count: Nat::ZERO,
        };
        search.roots(&mut vec![], self.k, 0)?;
        Ok(Answer::Count {
            count: search.count.to_string(),
        })
    }
}
struct Search<'a> {
    f: &'a Family,
    p: &'a Problem,
    left: &'a mut usize,
    count: Nat,
}
impl Search<'_> {
    // Write the last two entries as y <= z, with prefix square sum S
    // and prefix product times k equal to h. At a local minimum both
    // roots of t² - hy t + S + y² are >= y, and z is the smaller.
    // Thus 3 <= h <= n and (h-2)y² <= S. Enumerate these finite seeds.
    fn roots(&mut self, x: &mut Vec<u64>, h: u64, s: u64) -> Result<()> {
        charge(self.left)?;
        let n = self.f.caps.len();
        let start = x.last().copied().unwrap_or(1);
        if x.len() + 2 < n {
            for t in start..=(n as u64 / h).min(self.f.caps[x.len()]) {
                x.push(t);
                self.roots(x, h * t, s + t * t)?;
                x.pop();
            }
        } else if h >= 3 {
            for y in start..=(s / (h - 2)).isqrt().min(self.f.caps[n - 2]) {
                charge(self.left)?;
                let Some(d) = (h * y).pow(2).checked_sub(4 * (s + y * y)) else {
                    continue;
                };
                let r = d.isqrt();
                let z = (h * y - r) / 2;
                if r * r == d && z >= y && z <= self.f.caps[n - 1] && z * z + s + y * y == h * y * z
                {
                    x.extend([y, z]);
                    self.visit(x)?;
                    x.truncate(n - 2);
                }
            }
        }
        Ok(())
    }

    fn visit(&mut self, x: &[u64]) -> Result<()> {
        charge(self.left)?;
        if x.iter().zip(&self.f.caps).any(|(a, b)| a > b) {
            return Ok(());
        }
        self.label(x, 0, &mut Vec::with_capacity(x.len()))?;
        let s: u128 = x.iter().map(|&t| u128::from(t).pow(2)).sum();
        // Replacing a nonmaximum strictly exceeds the old maximum.
        // Equal coordinates have identical children. A strictly larger
        // root is at least 3/2 times the second largest coordinate.
        for (i, &t) in x.iter().enumerate() {
            if i > 0 && t == x[i - 1] {
                continue;
            }
            let u = u128::from(t);
            let other = (s - u * u) / u;
            if other <= u || other > u128::from(*self.f.caps.last().unwrap()) {
                continue;
            }
            let mut child = x.to_vec();
            child.remove(i);
            child.push(other as u64);
            self.visit(&child)?;
        }
        Ok(())
    }
    fn label(&mut self, x: &[u64], used: usize, values: &mut Vec<Q>) -> Result<()> {
        charge(self.left)?;
        if values.len() == x.len() {
            let compare = |i: usize| {
                if i == self.f.row {
                    return Ordering::Equal;
                }
                Problem::evaluate_terms(&self.p.rows[i].0, values).cmp(&Q::zero())
            };
            if self.f.filters.iter().all(|f| f.test(&compare)) {
                self.count += 1u8;
            }
            return Ok(());
        }
        let (lo, hi) = self.f.ranges[values.len()];
        let mut previous = 0;
        for (i, &v) in x.iter().enumerate() {
            if used & (1 << i) != 0 || v == previous || v < lo || v > hi {
                continue;
            }
            previous = v;
            values.push(Q::from_integer(v.into()));
            self.label(x, used | 1 << i, values)?;
            values.pop();
        }
        Ok(())
    }
}
