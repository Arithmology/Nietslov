//! Project independent linear equations A(x)y + B(x) = 0 onto x.
//! Off the zeros of A, choose y = -B/A. At a zero any y works exactly
//! when B also vanishes. This argument works over both Q and R.
use super::{candidates, number, spend, Answer, Problem, Q, UNKNOWN};
use crate::{
    goal::{input::Expr, Goal},
    questions, Int, Result,
};
use num_traits::Zero;
use std::collections::BTreeSet;

pub(in crate::goal) fn image(p: &Problem, left: &mut usize) -> Result<Answer> {
    let Some((Expr::Variable(x), _, _)) = &p.target else {
        return Err(UNKNOWN.into());
    };
    if p.task != Goal::Image
        || p.quotient.is_some()
        || p.finite.is_some()
        || p.space.is_some()
        || p.periodic.is_some()
        || !p.guards.is_empty()
        || p.original.len() != p.rows.len()
    {
        return Err(UNKNOWN.into());
    }
    spend(left, 1)?;
    let mut used = BTreeSet::new();
    let mut excluded = BTreeSet::new();
    for (row, _) in &p.rows {
        spend(left, row.len() + 1)?;
        if row.is_empty() {
            continue;
        }
        let mut hidden = None;
        let mut coefficients = [vec![], vec![]];
        for (m, c) in row {
            let degree = m[*x];
            if degree > super::MAX_DEGREE || c.bits() > 1024 {
                return Err(UNKNOWN.into());
            }
            let mut k = 0;
            for (j, &d) in m.iter().enumerate() {
                if j != *x && d != 0 {
                    if d != 1 || k != 0 || hidden.replace(j).is_some_and(|h| h != j) {
                        return Err(UNKNOWN.into());
                    }
                    k = 1;
                }
            }
            let v = &mut coefficients[k];
            if v.len() <= degree {
                v.resize(degree + 1, Int::zero());
            }
            v[degree] += c;
        }
        let [b, mut a] = coefficients;
        // A shared hidden coordinate could impose a consistency equation.
        if !used.insert(hidden.ok_or(UNKNOWN)?) || a.is_empty() || a.last().unwrap().is_zero() {
            return Err(UNKNOWN.into());
        }
        if a.len() == 1 {
            continue;
        }
        let cs = a.iter().cloned().map(Q::from_integer).collect::<Vec<_>>();
        for r in candidates(&cs, left)? {
            let factor = [-r.numer(), r.denom().clone()];
            let degree = a.len();
            while a.len() > 1 {
                spend(left, a.len())?;
                let Some(next) = questions::divide(&a, &factor) else {
                    break;
                };
                a = next;
            }
            if a.len() == degree {
                return Err(UNKNOWN.into());
            }
            spend(left, b.len())?;
            if !b.is_empty() && questions::divide(&b, &factor).is_none() {
                number(&r.to_string())?;
                excluded.insert(r);
            }
        }
        // Every possible exception must be covered by exact division.
        if a.len() != 1 {
            return Err(UNKNOWN.into());
        }
    }
    Ok(Answer::Cofinite {
        excluded: excluded.iter().map(ToString::to_string).collect(),
    })
}
