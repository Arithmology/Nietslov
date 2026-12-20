//! Incremental projection and exact batch factorization share a column update.
use crate::{Int, Nat, Rational, Result};
use indexmap::IndexMap;
use num_integer::Integer;
use num_traits::{One, Zero};
use std::ops::{Mul, Sub};

#[derive(Debug, Clone)]
pub struct Factor<T> {
    pub ports: Vec<usize>,
    pub weights: Vec<Vec<T>>,
    pub queries: Vec<Option<Vec<T>>>,
}

pub struct Kernel {
    pub pivots: Vec<usize>,
    pub free: Vec<usize>,
    pub basis: Vec<Vec<Rational>>,
}

trait Arithmetic {
    type T: Clone + Zero + Mul<Output = Self::T> + Sub<Output = Self::T>;
    fn reduce(&self, x: Self::T) -> Self::T;
    fn inverse(&self, x: &Self::T) -> Result<Self::T>;
}

pub(crate) struct Exact;
impl Arithmetic for Exact {
    type T = Rational;
    fn reduce(&self, x: Rational) -> Rational {
        x
    }
    fn inverse(&self, x: &Rational) -> Result<Rational> {
        Ok(x.recip())
    }
}

struct Modular<'a>(&'a Int);
impl Arithmetic for Modular<'_> {
    type T = Int;
    fn reduce(&self, x: Int) -> Int {
        x.mod_floor(self.0)
    }
    fn inverse(&self, x: &Int) -> Result<Int> {
        x.modinv(self.0)
            .ok_or_else(|| "non-invertible pivot".into())
    }
}

pub(crate) fn project(row: &[Rational], live: &[Rational]) -> Rational {
    row.iter()
        .zip(live)
        .filter(|(a, b)| !a.is_zero() && !b.is_zero())
        .map(|(a, b)| a * b)
        .sum()
}

fn extend<A: Arithmetic>(
    field: &A,
    weights: &mut [Vec<A::T>],
    ports: &mut Vec<usize>,
    values: &[A::T],
    sites: usize,
    outside: &mut [bool],
) -> Result<()> {
    let residual: Vec<_> = weights
        .iter()
        .zip(values)
        .map(|(row, value)| {
            let v = row
                .iter()
                .zip(ports.iter())
                .filter(|(w, i)| !w.is_zero() && !values[**i].is_zero())
                .fold(value.clone(), |sum, (w, &i)| {
                    sum - w.clone() * values[i].clone()
                });
            field.reduce(v)
        })
        .collect();
    let Some(pivot) = residual[..sites].iter().position(|v| !v.is_zero()) else {
        for (miss, r) in outside.iter_mut().zip(&residual[sites..]) {
            *miss |= !r.is_zero();
        }
        return Ok(());
    };
    // This correction vanishes on all previous columns.
    let old: Vec<_> = weights[pivot]
        .iter()
        .enumerate()
        .filter(|(_, w)| !w.is_zero())
        .map(|(j, w)| (j, w.clone()))
        .collect();
    let inverse = field.inverse(&residual[pivot])?;
    for (row, r) in weights.iter_mut().zip(residual) {
        if r.is_zero() {
            row.push(r);
            continue;
        }
        let k = field.reduce(r * inverse.clone());
        for (j, b) in &old {
            row[*j] = field.reduce(row[*j].clone() - k.clone() * b.clone());
        }
        row.push(k);
    }
    ports.push(pivot);
    Ok(())
}

pub(crate) fn observe(
    weights: &mut [Vec<Rational>],
    ports: &mut Vec<usize>,
    values: &[Rational],
) -> Result<()> {
    if ports.len() == weights.len() {
        return Ok(());
    }
    extend(&Exact, weights, ports, values, weights.len(), &mut [])
}

fn factor_over<A: Arithmetic>(
    field: A,
    rows: &[Vec<A::T>],
    queries: &[Vec<A::T>],
) -> Result<Factor<A::T>> {
    let width = rows.first().or_else(|| queries.first()).map_or(0, Vec::len);
    if !rows.iter().chain(queries).all(|row| row.len() == width) {
        return Err("inconsistent row widths".into());
    }
    let mut weights = vec![vec![]; rows.len() + queries.len()];
    let mut ports = Vec::new();
    let mut outside = vec![false; queries.len()];
    let mut values = Vec::with_capacity(weights.len());
    for j in 0..width {
        if queries.is_empty() && ports.len() == rows.len() {
            break;
        }
        values.clear();
        values.extend(rows.iter().chain(queries).map(|r| r[j].clone()));
        extend(
            &field,
            &mut weights,
            &mut ports,
            &values,
            rows.len(),
            &mut outside,
        )?;
    }
    if !ports.is_sorted() {
        let mut order: Vec<_> = (0..ports.len()).collect();
        order.sort_unstable_by_key(|i| ports[*i]);
        ports.sort_unstable();
        for row in &mut weights {
            *row = order.iter().map(|&i| row[i].clone()).collect();
        }
    }
    let queries = weights
        .split_off(rows.len())
        .into_iter()
        .zip(outside)
        .map(|(row, miss)| (!miss).then_some(row))
        .collect();
    Ok(Factor {
        ports,
        weights,
        queries,
    })
}

/// Express rows and optional queries using the earliest independent input rows.
pub fn factor(rows: &[Vec<Rational>], queries: &[Vec<Rational>]) -> Result<Factor<Rational>> {
    let n = rows.first().map_or(0, Vec::len);
    if n >= 16 && rows.len() >= 16 {
        if !rows.iter().chain(queries).all(|row| row.len() == n) {
            return Err("inconsistent row widths".into());
        }
        if let Some(blocks) = components(rows, n) {
            return factor_blocks(rows, queries, blocks);
        }
    }
    factor_over(Exact, rows, queries)
}

#[derive(Default)]
struct Block {
    cols: Vec<usize>,
    rows: Vec<usize>,
}

// Each nonzero row connects its columns. Queries can span several
// components without coupling the choice of independent input rows.
fn components(rows: &[Vec<Rational>], n: usize) -> Option<Vec<Block>> {
    fn root(parent: &mut [usize], mut j: usize) -> usize {
        while parent[j] != j {
            parent[j] = parent[parent[j]];
            j = parent[j];
        }
        j
    }
    let mut parent: Vec<_> = (0..n).collect();
    let mut count = n;
    let mut active = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut cols = row
            .iter()
            .enumerate()
            .filter(|(_, x)| !x.is_zero())
            .map(|(j, _)| j);
        let Some(first) = cols.next() else { continue };
        active.push((i, first));
        let r = root(&mut parent, first);
        for j in cols {
            let other = root(&mut parent, j);
            if other != r {
                parent[other] = r;
                count -= 1;
                if count == 1 {
                    return None;
                }
            }
        }
    }
    let mut blocks = IndexMap::<usize, Block>::new();
    for (i, first) in active {
        blocks
            .entry(root(&mut parent, first))
            .or_default()
            .rows
            .push(i);
    }
    // Columns that vanish on every input need only one query check.
    for j in 0..n {
        let r = root(&mut parent, j);
        let key = if blocks.contains_key(&r) { r } else { n };
        blocks.entry(key).or_default().cols.push(j);
    }
    Some(blocks.into_values().collect())
}

fn factor_blocks(
    rows: &[Vec<Rational>],
    queries: &[Vec<Rational>],
    blocks: Vec<Block>,
) -> Result<Factor<Rational>> {
    let mut ports = vec![];
    let mut parts = vec![];
    for block in blocks {
        let restrict = |row: &Vec<Rational>| {
            block
                .cols
                .iter()
                .map(|&j| row[j].clone())
                .collect::<Vec<_>>()
        };
        let local = block
            .rows
            .iter()
            .map(|&i| restrict(&rows[i]))
            .collect::<Vec<_>>();
        let projected = queries.iter().map(restrict).collect::<Vec<_>>();
        let mut part = factor_over(Exact, &local, &projected)?;
        for i in &mut part.ports {
            *i = block.rows[*i];
        }
        ports.extend_from_slice(&part.ports);
        parts.push((block.rows, part));
    }
    ports.sort_unstable();
    let mut weights = vec![vec![Rational::zero(); ports.len()]; rows.len()];
    let mut answers = vec![Some(vec![Rational::zero(); ports.len()]); queries.len()];
    for (indices, part) in parts {
        let slots = part
            .ports
            .iter()
            .map(|p| ports.binary_search(p).unwrap())
            .collect::<Vec<_>>();
        let scatter = |dst: &mut Vec<Rational>, src: Vec<Rational>| {
            for (&j, v) in slots.iter().zip(src) {
                dst[j] = v;
            }
        };
        for (i, row) in indices.into_iter().zip(part.weights) {
            scatter(&mut weights[i], row);
        }
        for (dst, src) in answers.iter_mut().zip(part.queries) {
            match (dst.as_mut(), src) {
                (Some(out), Some(row)) => scatter(out, row),
                _ => *dst = None,
            }
        }
    }
    Ok(Factor {
        ports,
        weights,
        queries: answers,
    })
}
/// The caller supplies the field characteristic. A non-unit pivot is an error.
pub fn factor_mod(rows: &[Vec<Int>], queries: &[Vec<Int>], modulus: &Int) -> Result<Factor<Int>> {
    if modulus <= &Int::one() {
        return Err("expected a modulus of at least two".into());
    }
    factor_over(Modular(modulus), rows, queries)
}

pub fn nullspace(rows: &[Vec<Rational>]) -> Result<Kernel> {
    let n = rows.first().ok_or("expected at least one equation")?.len();
    if rows.iter().any(|r| r.len() != n) {
        return Err("inconsistent row widths".into());
    }
    let columns: Vec<_> = (0..n)
        .map(|i| rows.iter().map(|r| r[i].clone()).collect())
        .collect();
    let model = factor(&columns, &[])?;
    let mut free = Vec::new();
    let mut basis = Vec::new();
    for (i, row) in model.weights.into_iter().enumerate() {
        if model.ports.binary_search(&i).is_ok() {
            continue;
        }
        let mut v = vec![Rational::zero(); n];
        v[i] = Rational::one();
        for (&j, c) in model.ports.iter().zip(row) {
            v[j] = -c;
        }
        free.push(i);
        basis.push(v);
    }
    Ok(Kernel {
        pivots: model.ports,
        free,
        basis,
    })
}

/// Packed GF(2) elimination in insertion order, keyed by leading bit.
pub fn binary_span(rows: impl IntoIterator<Item = Nat>) -> IndexMap<u64, Nat> {
    let mut pivots = IndexMap::<u64, Nat>::new();
    for mut x in rows {
        while !x.is_zero() {
            let bit = x.bits() - 1;
            if let Some(y) = pivots.get(&bit) {
                x ^= y;
            } else {
                pivots.insert(bit, x);
                break;
            }
        }
    }
    pivots
}
