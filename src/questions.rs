//! Discover which zero questions answer others at the same unknown input.
//! No root list, proposed source questions or Boolean formula is supplied.
use crate::{Int, Result};
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[path = "question_lean.rs"]
mod lean;

pub const DEFAULT_BUDGET: usize = 1 << 22;
/// Coefficients in ascending order, over the integers.
pub type Poly = Vec<Int>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub target: usize,
    pub sources: Vec<usize>,
    /// Source answers that make the target true, in source order.
    pub positive: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Certificate {
    pub polynomials: Vec<Poly>,
    pub factors: Vec<Poly>,
    pub rules: Vec<Rule>,
    /// One minimum set of original tests sufficient for the whole batch.
    pub basis: Vec<usize>,
    /// One rule per omitted column, reading only the basis.
    pub decoders: Vec<Rule>,
}

pub struct Discovery {
    pub certificate: Certificate,
    /// Row zero is outside all factors. Row i+1 is at a root of factor i.
    pub profiles: Vec<Vec<bool>>,
    /// Factor indices for each original question, with multiplicity.
    pub parts: Vec<Vec<usize>>,
}

fn valid(input: &[Poly]) -> bool {
    (1..=64).contains(&input.len())
        && input
            .iter()
            .all(|p| p.len() == 1 || p.last().is_some_and(|x| !x.is_zero()))
}

fn charge(left: &mut usize, amount: usize) -> Option<()> {
    *left = left.checked_sub(amount)?;
    Some(())
}

// Remove content and make the leading coefficient positive.
pub(crate) fn primitive(mut p: Poly) -> Poly {
    let c = p.iter().fold(Int::zero(), |a, b| a.gcd(b));
    if c.is_zero() {
        return p;
    }
    let c = if p.last().unwrap().is_negative() {
        -c
    } else {
        c
    };
    for x in &mut p {
        *x /= &c;
    }
    p
}

fn trim(p: &mut Poly) {
    while p.last().is_some_and(Zero::is_zero) {
        p.pop();
    }
}

// Euclidean remainder over Q, clearing denominators after each step.
pub(crate) fn common(left: &[Int], right: &[Int], budget: &mut usize) -> Option<Poly> {
    charge(budget, left.len().checked_add(right.len())?)?;
    let (mut a, mut b) = (left.to_vec(), right.to_vec());
    while b.len() > 1 {
        while a.len() >= b.len() {
            charge(budget, a.len())?;
            let shift = a.len() - b.len();
            let lead = a.last()?.clone();
            for x in &mut a {
                *x *= b.last()?;
            }
            for (x, y) in a[shift..].iter_mut().zip(&b) {
                *x -= &lead * y;
            }
            trim(&mut a);
            a = primitive(a);
        }
        std::mem::swap(&mut a, &mut b);
    }
    Some(if b.is_empty() { a } else { vec![Int::one()] })
}

// Exact division by a nonconstant primitive polynomial.
pub(crate) fn divide(p: &[Int], divisor: &[Int]) -> Option<Poly> {
    let mut r = p.to_vec();
    let mut q = vec![Int::zero(); p.len().checked_sub(divisor.len())? + 1];
    while r.len() >= divisor.len() {
        let j = r.len() - divisor.len();
        let (c, rem) = r.last()?.div_rem(divisor.last()?);
        if !rem.is_zero() {
            return None;
        }
        for (x, y) in r[j..].iter_mut().zip(divisor) {
            *x -= &c * y;
        }
        trim(&mut r);
        q[j] = c;
    }
    r.is_empty().then_some(q)
}

// Split only where another input supplies a shared divisor. The resulting
// pieces are pairwise coprime, but need not be irreducible.
fn refine(input: &[Poly], budget: &mut usize) -> Option<Vec<Poly>> {
    let mut pending = vec![];
    for p in input {
        charge(budget, p.len())?;
        if p.len() > 1 {
            pending.push(primitive(p.clone()));
        }
    }
    let mut factors: Vec<Poly> = vec![];
    'next: while let Some(p) = pending.pop() {
        for i in 0..factors.len() {
            if factors[i] == p {
                continue 'next;
            }
            let d = common(&p, &factors[i], budget)?;
            if d.len() > 1 {
                let other = factors.swap_remove(i);
                for f in [&p, &other] {
                    if f.len() > d.len() {
                        charge(budget, f.len().checked_mul(f.len())?)?;
                        pending.push(divide(f, &d)?);
                    }
                }
                pending.push(d);
                continue 'next;
            }
        }
        factors.push(p);
    }
    factors.sort();
    Some(factors)
}

pub(crate) struct Table {
    rows: Vec<u64>,
    parts: Vec<Vec<usize>>,
}

fn bits(mut mask: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(i)
    })
}

fn pattern(row: u64, sources: &[usize]) -> Vec<bool> {
    sources.iter().map(|&i| row & (1 << i) != 0).collect()
}

impl Table {
    pub(crate) fn observations(rows: &[Vec<bool>]) -> Self {
        Self {
            rows: rows
                .iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .fold(0, |mask, (i, &v)| mask | (u64::from(v) << i))
                })
                .collect(),
            parts: vec![],
        }
    }

    // At most one coprime factor can vanish. Over C each nonconstant
    // factor has a root and a finite union of root sets misses some point.
    fn build(input: &[Poly], factors: &[Poly], budget: &mut usize) -> Option<Self> {
        let mut rows = vec![0; factors.len() + 1];
        let mut parts = vec![vec![]; input.len()];
        for (i, p) in input.iter().enumerate() {
            let bit = 1 << i;
            if p.len() == 1 && p[0].is_zero() {
                for r in &mut rows {
                    *r |= bit;
                }
                continue;
            }
            let mut r = p.clone();
            for (j, f) in factors.iter().enumerate() {
                while r.len() >= f.len() {
                    charge(budget, r.len().checked_mul(r.len() - f.len() + 1)?)?;
                    let Some(q) = divide(&r, f) else {
                        break;
                    };
                    parts[i].push(j);
                    rows[j + 1] |= bit;
                    r = q;
                }
            }
            if r.len() != 1 {
                return None;
            }
        }
        if rows[1..].contains(&rows[0]) {
            return None;
        }
        Some(Self { rows, parts })
    }

    fn rule(&self, target: usize, sources: Vec<usize>) -> Rule {
        let positive: BTreeSet<_> = self
            .rows
            .iter()
            .filter(|&&r| r & (1 << target) != 0)
            .map(|&r| pattern(r, &sources))
            .collect();
        Rule {
            target,
            sources,
            positive: positive.into_iter().collect(),
        }
    }

    // A conflicting pair of rows forces at least one of their differing
    // columns into every successful extension. Explore by cardinality.
    // With no target, every pair of distinct rows must be separated.
    fn supports(
        &self,
        target: Option<usize>,
        allowed: u64,
        budget: &mut usize,
    ) -> Option<BTreeSet<u64>> {
        let bit = target.map_or(0, |i| 1u64 << i);
        let mut conflicts = BTreeSet::new();
        for (i, &r) in self.rows.iter().enumerate() {
            charge(budget, i)?;
            for &s in &self.rows[..i] {
                let diff = r ^ s;
                if diff != 0 && diff & bit == bit {
                    let choices = diff & allowed & !bit;
                    if choices == 0 {
                        return Some(BTreeSet::new());
                    }
                    conflicts.insert(choices);
                }
            }
        }
        let mut layer = BTreeSet::from([0u64]);
        loop {
            let mut next = BTreeSet::new();
            let mut solutions = BTreeSet::new();
            for mask in layer {
                charge(budget, 1 + conflicts.len())?;
                if let Some(&diff) = conflicts.iter().find(|&&d| d & mask == 0) {
                    if solutions.is_empty() {
                        charge(budget, diff.count_ones() as usize)?;
                        for i in bits(diff) {
                            next.insert(mask | (1 << i));
                        }
                    }
                } else {
                    solutions.insert(mask);
                }
            }
            if !solutions.is_empty() {
                return Some(solutions);
            }
            layer = next;
        }
    }

    pub(crate) fn discover(
        &self,
        n: usize,
        budget: &mut usize,
    ) -> Option<(Vec<Rule>, Vec<usize>, Vec<Rule>)> {
        let basis = self.supports(None, u64::MAX, budget)?.into_iter().next()?;
        let mut rules = vec![];
        let mut decoders = vec![];
        for target in 0..n {
            let choices = self.supports(Some(target), u64::MAX, budget)?;
            let mut decode = None;
            for mask in choices {
                charge(budget, self.rows.len().checked_mul(n)?)?;
                let r = self.rule(target, bits(mask).collect());
                if mask & !basis == 0 && decode.is_none() {
                    decode = Some(r.clone());
                }
                rules.push(r);
            }
            // Individually shortest rules can depend on one another.
            // Recover each omitted answer from the retained columns alone.
            if basis & (1 << target) == 0 {
                decoders.push(if let Some(r) = decode {
                    r
                } else {
                    let mask = self
                        .supports(Some(target), basis, budget)?
                        .into_iter()
                        .next()?;
                    self.rule(target, bits(mask).collect())
                });
            }
        }
        Some((rules, bits(basis).collect(), decoders))
    }
}

/// All shortest source sets for each question. None leaves the batch open.
pub fn discover(input: &[Poly], mut budget: usize) -> Result<Option<Discovery>> {
    if !valid(input) {
        return Err("expected 1 to 64 nonempty polynomials without trailing zeros".into());
    }
    let Some(factors) = refine(input, &mut budget) else {
        return Ok(None);
    };
    let Some(table) = Table::build(input, &factors, &mut budget) else {
        return Ok(None);
    };
    let Some((rules, basis, decoders)) = table.discover(input.len(), &mut budget) else {
        return Ok(None);
    };
    let indices: Vec<_> = (0..input.len()).collect();
    Ok(Some(Discovery {
        certificate: Certificate {
            polynomials: input.to_vec(),
            factors,
            rules,
            basis,
            decoders,
        },
        profiles: table.rows.iter().map(|&r| pattern(r, &indices)).collect(),
        parts: table.parts,
    }))
}

impl Certificate {
    fn replay(&self) -> Option<Table> {
        let n = self.polynomials.len();
        if !valid(&self.polynomials) {
            return None;
        }
        let mut budget = usize::MAX;
        for (i, f) in self.factors.iter().enumerate() {
            if f.len() < 2 || f.last()?.is_zero() || primitive(f.clone()) != *f {
                return None;
            }
            for g in &self.factors[..i] {
                if common(f, g, &mut budget)?.len() > 1 {
                    return None;
                }
            }
        }
        let table = Table::build(&self.polynomials, &self.factors, &mut budget)?;
        if !self.basis.windows(2).all(|a| a[0] < a[1])
            || self.basis.iter().any(|&i| i >= n)
            || self
                .decoders
                .iter()
                .map(|r| r.target)
                .ne((0..n).filter(|i| !self.basis.contains(i)))
            || self
                .decoders
                .iter()
                .any(|r| r.sources.iter().any(|i| !self.basis.contains(i)))
        {
            return None;
        }
        for r in self.rules.iter().chain(&self.decoders) {
            if r.target >= n
                || r.sources.iter().any(|&i| i >= n || i == r.target)
                || !r.sources.windows(2).all(|a| a[0] < a[1])
                || r.positive.iter().any(|p| p.len() != r.sources.len())
            {
                return None;
            }
            // The canonical list covers exactly the positive projections.
            // No negative row may have one of those same projections.
            if table.rule(r.target, r.sources.clone()) != *r
                || table.rows.iter().any(|&row| {
                    row & (1 << r.target) == 0
                        && r.positive.binary_search(&pattern(row, &r.sources)).is_ok()
                })
            {
                return None;
            }
        }
        Some(table)
    }

    /// Check exact decompositions and sufficiency of all stated rules.
    /// This does not repeat the search for shortest supports.
    pub fn verify(&self) -> bool {
        self.replay().is_some()
    }

    /// Complete partial answers without seeing the input value. None in
    /// the outer result means inconsistency, inside a row it means ambiguity.
    pub fn apply(&self, answers: &[Vec<Option<bool>>]) -> Result<Vec<Option<Vec<Option<bool>>>>> {
        let table = self.replay().ok_or("invalid question certificate")?;
        table.complete(self.polynomials.len(), answers)
    }
}

impl Table {
    pub(crate) fn complete(
        &self,
        n: usize,
        answers: &[Vec<Option<bool>>],
    ) -> Result<Vec<Option<Vec<Option<bool>>>>> {
        answers
            .iter()
            .map(|query| {
                if query.len() != n {
                    return Err("expected one answer or null per question".into());
                }
                let (mut yes, mut no) = (0u64, 0u64);
                for (i, a) in query.iter().enumerate() {
                    match a {
                        Some(true) => yes |= 1 << i,
                        Some(false) => no |= 1 << i,
                        None => (),
                    }
                }
                let mut possible = self
                    .rows
                    .iter()
                    .copied()
                    .filter(|r| r & yes == yes && r & no == 0);
                let Some(first) = possible.next() else {
                    return Ok(None);
                };
                let varies = possible.fold(0, |mask, r| mask | (first ^ r));
                Ok(Some(
                    (0..n)
                        .map(|i| (varies & (1 << i) == 0).then_some(first & (1 << i) != 0))
                        .collect(),
                ))
            })
            .collect()
    }
}
