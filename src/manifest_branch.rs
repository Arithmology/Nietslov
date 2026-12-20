//! A simple eigenvalue gives a unique formal branch. At any finite
//! order all higher coefficients drop out of the characteristic equation.
use super::*;
use crate::{Int, Rational};
use num_traits::{One, Zero};

fn determinant(rows: &[Vec<String>], cols: &[usize]) -> String {
    if let [j] = cols {
        return rows[0][*j].clone();
    }
    let mut terms = vec![];
    for (i, &j) in cols.iter().enumerate() {
        let mut rest = cols.to_vec();
        rest.remove(i);
        let minor = determinant(&rows[1..], &rest);
        let sign = if i % 2 == 0 { "" } else { "-" };
        terms.push(format!("{sign}({})*({minor})", rows[0][j]))
    }
    terms.join("+")
}

fn characteristic(s: &str, z: &str, origin: &Rational) -> Option<String> {
    let rows = s
        .strip_prefix("[[")?
        .strip_suffix("]]")?
        .replace("], [", "],[");
    let mut rows = rows
        .split("],[")
        .map(|row| {
            row.split(',')
                .map(|x| polynomial(x, z))
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    let n = rows.len();
    if !(2..=3).contains(&n) || rows.iter().any(|r| r.len() != n) {
        return None;
    }
    let w = if z == "u" { "v" } else { "u" };
    for i in 0..n {
        if (0..i).any(|j| rows[i][j] != rows[j][i]) {
            return None;
        }
        rows[i][i] = format!("({})-({origin})-{w}", rows[i][i]);
    }
    let det = determinant(&rows, &(0..n).collect::<Vec<_>>());
    let (mut terms, _) = goal::polynomial_terms(&det, &[w.into(), z.into()]).ok()?;
    terms.retain(|(_, c)| !c.is_zero());
    if terms.iter().any(|(m, _)| m == &[0, 0]) || !terms.iter().any(|(m, _)| m == &[1, 0]) {
        return None;
    }
    terms.sort();
    let mut parts = vec![];
    for (m, c) in terms {
        let mut factors = vec![];
        if c != Int::one() {
            factors.push(format!("({c})"));
        }
        if m[0] > 0 {
            factors.push(format!("tail({z})^{}", m[0]));
        }
        let k = m[0] + m[1];
        factors.push(format!("{z}^{k}"));
        parts.push(factors.join("*"));
    }
    Some(parts.join("+"))
}

fn query(s: &str, label: &str, z: &str, origin: &Rational) -> Option<(String, usize)> {
    let mut order = 0;
    let mut q = String::new();
    let mut s = s.trim();
    let marker = format!("{label}_");
    while !s.is_empty() {
        if let Some(t) = s.strip_prefix(&marker) {
            let i = t.bytes().take_while(u8::is_ascii_digit).count();
            let k = t[..i].parse::<usize>().ok()?;
            if k > 8 {
                return None;
            }
            order = order.max(k);
            if q.ends_with(|c: char| c.is_ascii_digit()) {
                q.push('*')
            }
            if k == 0 {
                q.push_str(&format!("({origin})"))
            } else {
                q.push_str(&format!("coefficient(tail({z}),{z},{})", k - 1))
            }
            s = &t[i..];
        } else {
            let c = s.chars().next()?;
            if !c.is_ascii_digit() && !"+-*/^()".contains(c) {
                return None;
            }
            q.push(c);
            s = &s[1..];
        }
    }
    (order > 0).then_some((q, order))
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &["consider the eigenvalue branch ", "the eigenvalue branch "],
    )?;
    let (head, s) = s.split_once(" through ")?;
    let (name, z) = formal(head)?;
    let (value, s) = s.split_once(" of the symmetric matrix ")?;
    if value.len() > 48 || name == z {
        return None;
    }
    let origin = value.parse::<Rational>().ok()?;
    let (array, s) = s.split_once(". Write ")?;
    let (series, s) = s.split_once(" near 0. ")?;
    let (lhs, rhs) = series.split_once("=sum ")?;
    let (label, rhs) = rhs.split_once('_')?;
    let (index, power) = rhs.split_once(' ')?;
    if formal(lhs)? != (name, z)
        || power != format!("{z}^{}", identifier(index)?)
        || [name, z, index].contains(&identifier(label)?)
        || [name, z].contains(&index)
    {
        return None;
    }
    let ask = prefix(s, &["find ", "determine ", "compute "])?;
    let (value, n) = query(
        ask.strip_suffix(" exactly").unwrap_or(ask),
        label,
        z,
        &origin,
    )?;
    let expr = characteristic(array, z, &origin)?;
    let mut d = observations::family(&["tail"], (n - 1) as u8);
    observations::coefficients(&mut d, 1, n, format!("coefficient({expr},{z},order)=0"));
    d.goal = Goal::Find(value);
    Some(d)
}
