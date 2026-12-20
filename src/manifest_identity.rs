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
            let (arg, suffix) = super::super::compile::call(tail2)?;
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

pub(super) fn infer(s: &str) -> Option<Declaration> {
    let s = optional(s, &["for "]);
    let s = optional(s, &["a ", "an "]);
    let s = optional(s, &["unknown "]);
    let (head, rest) = split(s, &[" satisfies ", ", "])?;
    let id = prefix(head, &["rational polynomial "])
        .or_else(|| prefix(head, &["polynomial "])?.strip_suffix(" over the rationals"))?;
    if id.len() != 1 || !id.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    let mut text = rest.to_string();
    if let Some((before, after)) =
        rest.split_once(". Superscripts in parentheses indicate derivatives. ")
    {
        text = format!("{before}, {after}");
        for n in 1..=12 {
            text = text.replace(&format!("{id}^({n})("), &format!("{id}{}(", "'".repeat(n)))
        }
    }
    let (facts, q) = text.rsplit_once(". ")?;
    let facts = facts
        .replace(". Also ", ", ")
        .replace(", and ", ", ")
        .replace(" and ", ", ");
    let mut rows = facts.split(',').map(str::trim);
    let equation = rows.next()?;
    let equation = equation.strip_suffix(" identically").unwrap_or(equation);
    let (lhs, _) = equation.split_once('=')?;
    let x = lhs
        .chars()
        .find(|c| c.is_ascii_alphabetic() && !id.starts_with(*c))?
        .to_string();
    let mut d = scalars(&[&x], "real", false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Polynomial {
            field: Field::Rational,
            degree: None,
            max_degree: None,
        }),
    );
    let require = formula(&d, equation)?;
    d.unknowns.shift_remove(&x);
    d.constraints.push(Constraint::Each {
        forall: Names::from([(x, "rational".into())]),
        filter: None,
        require,
    });
    for row in rows {
        d.constraints.push(Constraint::Formula(formula(&d, row)?))
    }
    conclusion(&mut d, q)?;
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use goal::{Answer, Resources, DEFAULT_BUDGET};

    fn question(s: &str) -> Manifest {
        Manifest::Statement {
            version: 1,
            statement: s.into(),
        }
    }

    #[test]
    fn replay_includes_polynomial_identity_and_input() -> Result<()> {
        let text = "A rational polynomial f satisfies f(x+1/2)-f(x)=x+1/4 and f(0)=3. Find f(5/2).";
        let m = question(text);
        let d = m.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().unwrap();
        let b = d.result.work;
        assert!(b > 0 && m.discover(b - 1)?.certificate().is_none());
        assert!(c.verify_against(&m, Some(Resources::with_work(b)))?);
        assert!(c
            .verify_against(&m, Some(Resources::with_work(b - 1)))
            .is_err());
        assert!(!c.verify_against(&question(&text.replace("=3", "=5")), None)?);
        assert_eq!(
            goal::discover_direct(&d.compiled, b)
                .certificate
                .unwrap()
                .answer,
            c.proof.answer
        );
        for i in 0..4 {
            let mut proof = c.proof.clone();
            let Answer::PolynomialIdentity {
                value,
                coefficients,
                order,
                weights,
            } = &mut proof.answer
            else {
                panic!()
            };
            assert_eq!(value, "37/4");
            match i {
                0 => *value = "0".into(),
                1 => coefficients.clear(),
                2 => *order += 1,
                _ => weights.clear(),
            }
            assert!(!proof.verify());
            assert!(proof.lean_source().is_err());
        }
        Ok(())
    }

    #[test]
    fn refuse_extra_conditions_and_unsupported_equations() -> Result<()> {
        for s in [
            "f(x+1)-f(x)=x",
            "f(x)-f(x)=0",
            "f(2x)=3",
            "f(x)*f(x)=1",
            "f(x)=y",
            "f(x)=1 and f(0)=2",
            "f(x)=1 for x=2",
            "f(x)=x and g(1)=1",
            "f(x)=1 and f(1)=1 and f(2)=3",
        ] {
            let m = question(&format!(
                "A rational polynomial f satisfies {s}. Find f(1)."
            ));
            assert!(m.discover(DEFAULT_BUDGET)?.certificate().is_none(), "{s}");
        }
        Ok(())
    }
}
