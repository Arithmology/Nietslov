//! Linear polynomial identities. The declaration supplies an equation
//! for every argument, point observations and the quantity to determine.
//! The operator solver alone decides whether there is a finite degree bound.
use super::*;
use crate::{
    operator::{Condition, Problem, Term},
    Rational as Q,
};
use num_traits::Zero;
const SYNTAX: &str = "expected a rational linear combination of polynomial calls";

fn rational(s: &str) -> Result<Q> {
    if s.len() > 48 || s.is_empty() {
        return Err(SYNTAX.into());
    }
    s.parse().map_err(|_| SYNTAX.into())
}

fn compact(s: &str) -> Result<String> {
    if s.len() > 4096
        || s.split_whitespace()
            .zip(s.split_whitespace().skip(1))
            .any(|(a, b)| {
                a.ends_with(|c: char| c.is_ascii_alphanumeric())
                    && b.starts_with(|c: char| c.is_ascii_alphanumeric())
            })
    {
        return Err(SYNTAX.into());
    }
    Ok(s.split_whitespace().collect())
}

fn terms(s: &str, id: &str, var: Option<&str>) -> Result<Vec<Term>> {
    let mut result = vec![];
    let expr = compact(s)?;
    let (sign, rest) = expr
        .strip_prefix('-')
        .map_or((false, expr.as_str()), |s| (true, s));
    for part in goal::parts(rest, '+')? {
        for (i, s) in goal::parts(part, '-')?.into_iter().enumerate() {
            let (factor, tail) = s.split_once(id).ok_or(SYNTAX)?;
            let mut weight = if factor.is_empty() {
                Q::from_integer(1.into())
            } else {
                rational(factor.strip_suffix('*').ok_or(SYNTAX)?)?
            };
            if i > 0 || (sign && result.is_empty()) {
                weight = -weight
            }
            let tail2 = tail.trim_start_matches('\'');
            let derivative = tail.len() - tail2.len();
            let (arg, suffix) = super::call(tail2)?;
            if !suffix.is_empty() {
                let divisor = rational(
                    suffix
                        .strip_prefix('/')
                        .filter(|s| !s.contains('/'))
                        .ok_or(SYNTAX)?,
                )?;
                if divisor.is_zero() {
                    return Err("zero denominator".into());
                }
                weight /= divisor;
            }
            let shift = if let Some(x) = var {
                let tail = arg.strip_prefix(x).ok_or(SYNTAX)?;
                if tail.is_empty() {
                    Q::zero()
                } else if let Some(t) = tail
                    .strip_prefix('+')
                    .filter(|s| !s.starts_with(['-', '+']))
                {
                    rational(t)?
                } else if tail.starts_with('-') {
                    rational(tail)?
                } else {
                    return Err(SYNTAX.into());
                }
            } else {
                rational(arg)?
            };
            if result.len() >= 8 || derivative > 12 {
                return Err(SYNTAX.into());
            }
            result.push(Term {
                weight: weight.to_string(),
                shift: shift.to_string(),
                derivative,
            });
        }
    }
    Ok(result)
}

pub(in crate::manifest) fn compile(d: &Declaration, id: &str) -> Result<String> {
    let Goal::Find(expr) = &d.goal else {
        return Err(SYNTAX.into());
    };
    if id.len() != 1
        || !id.as_bytes()[0].is_ascii_alphabetic()
        || !d.given.is_empty()
        || d.unknowns.len() != 1
        || d.constraints.len() > 9
    {
        return Err(SYNTAX.into());
    }
    let mut given = vec![];
    let mut equation = None;
    for c in &d.constraints {
        match c {
            Constraint::Formula(f) => {
                let (lhs, rhs) = f.split_once('=').ok_or(SYNTAX)?;
                given.push(Condition {
                    terms: terms(lhs, id, None)?,
                    value: rational(rhs.trim())?.to_string(),
                });
            }
            Constraint::Each {
                forall,
                filter: None,
                require,
            } if forall.len() == 1 && equation.is_none() => {
                let (x, field) = forall.first().unwrap();
                if field != "rational"
                    || x == id
                    || x.len() != 1
                    || !x.as_bytes()[0].is_ascii_alphabetic()
                {
                    return Err(SYNTAX.into());
                }
                let (lhs, rhs) = require.split_once('=').ok_or(SYNTAX)?;
                equation = Some((
                    terms(lhs, id, Some(x))?,
                    goal::operator_coefficients(x, rhs.trim())?,
                ));
            }
            _ => return Err(SYNTAX.into()),
        }
    }
    let (operator, rhs) = equation.ok_or("expected an identity over a rational argument")?;
    goal::operator_request(&Problem {
        operator,
        rhs,
        given,
        find: terms(expr, id, None)?,
    })
}
