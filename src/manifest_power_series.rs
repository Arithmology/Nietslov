//! Formal series at zero. Names, equations, initial derivatives and the
//! requested coefficient are the complete input. No recurrence is supplied.
use super::*;
use crate::{goal::series::Rule, Rational};

const INVALID: &str = "expected series equations, initial values at zero and a coefficient";

fn split_head(s: &str) -> Option<(&str, usize, &str)> {
    let id = s.get(..1)?.as_bytes()[0]
        .is_ascii_alphabetic()
        .then(|| &s[..1])?;
    let tail = s[1..].trim_start_matches('\'');
    let order = s.len() - 1 - tail.len();
    (order <= 4).then_some((id, order, tail.trim()))
}

pub(in crate::manifest) fn compile(d: &Declaration, z: &str) -> Result<String> {
    if !d.given.is_empty()
        || z.len() != 1
        || !z.as_bytes()[0].is_ascii_alphabetic()
        || d.unknowns.contains_key(z)
        || d.unknowns.len() > 4
        || d.constraints.len() > 20
    {
        return Err(INVALID.into());
    }
    let Goal::Find(g) = &d.goal else {
        return Err(INVALID.into());
    };
    let (args, tail) = super::call(g.strip_prefix("coefficient").ok_or(INVALID)?)?;
    let parts = goal::parts(args, ',')?;
    if !tail.is_empty() || parts.len() != 3 || parts[1].trim() != z {
        return Err(INVALID.into());
    }
    let n = parts[2].trim().parse().map_err(|_| INVALID)?;
    let mut seeds = std::collections::BTreeMap::new();
    let mut equations = std::collections::BTreeMap::new();
    for constraint in &d.constraints {
        let Constraint::Formula(s) = constraint else {
            return Err(INVALID.into());
        };
        let (lhs, rhs) = s.split_once('=').ok_or(INVALID)?;
        let (id, order, rest) = split_head(lhs.trim()).ok_or(INVALID)?;
        if !d.unknowns.contains_key(id) {
            return Err(INVALID.into());
        }
        if rest == "(0)" {
            if rhs.len() > 48
                || seeds
                    .insert(
                        (id, order),
                        rhs.trim().parse::<Rational>().map_err(|_| INVALID)?,
                    )
                    .is_some()
            {
                return Err(INVALID.into());
            }
        } else {
            let value = if rest.is_empty() {
                rhs.to_string()
            } else if rest.starts_with(['+', '-']) {
                format!("({rhs})-(0{rest})")
            } else {
                return Err(INVALID.into());
            };
            if equations.insert(id, (order, value)).is_some() {
                return Err(INVALID.into());
            }
        }
    }
    let mut rules = Vec::new();
    for (name, t) in &d.unknowns {
        if !matches!(t,Unknown::Object(Object::Series{variable}) if variable==z) {
            return Err(INVALID.into());
        }
        let (order, rhs) = equations.remove(name.as_str()).ok_or(INVALID)?;
        let initial = (0..order.max(1))
            .map(|k| seeds.remove(&(name.as_str(), k)))
            .collect::<Option<_>>()
            .ok_or(INVALID)?;
        rules.push(Rule {
            name: name.clone(),
            order,
            initial,
            rhs,
        })
    }
    if !seeds.is_empty() {
        return Err(INVALID.into());
    }
    goal::series::compile(z, &rules, parts[0], n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn series(rules: &[&str], target: &str) -> Result<Manifest> {
        Manifest::from_value(
            &json!({"version":1,"unknowns":{"F":{"type":"series","variable":"t"}},"constraints":rules,"goal":{"find":target}}),
        )
    }

    #[test]
    fn causal_coefficients_bind_the_initial_data_and_target() -> Result<()> {
        for (rules, expr, expected) in [
            (vec!["F=t*(1+F)^2", "F(0)=0"], "coefficient(F,t,5)", "42"),
            (vec!["F'=F^2", "F(0)=1"], "coefficient(F,t,4)", "1"),
            (
                vec!["F''=F'", "F'(0)=2", "F(0)=3"],
                "coefficient(F',t,3)",
                "1/3",
            ),
            (
                vec!["F'''=0", "F(0)=1", "F'(0)=0", "F''(0)=-3"],
                "coefficient(F,t,2)",
                "-3/2",
            ),
        ] {
            let m = series(&rules, expr)?;
            let mut c = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
            assert!(matches!(&c.proof.answer,goal::Answer::Value{value} if value==expected));
            assert!(c.verify_against(&m, None)?);
            assert!(!c.verify_against(&series(&rules, "coefficient(F,t,0)")?, None)?);
            c.proof.problem = "Evaluate 1".into();
            assert!(!c.verify_against(&m, None)?);
            assert!(m.discover(0)?.certificate().is_none());
        }
        Ok(())
    }

    #[test]
    fn incomplete_or_noncausal_data_do_not_produce_a_prefix() -> Result<()> {
        for rules in [
            vec!["F(0)=1", "F=F+t"],
            vec!["F''=2", "F(0)=0"],
            vec!["F(0)=3", "F=t*(F+2)"],
            vec!["F(0)=1", "F'=1/t"],
            vec!["F(0)=1", "F'=1/(F-1)"],
            vec!["F(0)=0", "F'=F'"],
            vec!["F(0)=0", "F'=F", "F'=1"],
            vec!["F(0)=1", "F(0)=1", "F'=1"],
            vec!["F'(0)=1", "F'=0", "F(0)=2"],
            vec!["F(0)=0", "F'=F_"],
        ] {
            assert!(
                series(&rules, "coefficient(F,t,0)")?.compile().is_err(),
                "{rules:?}"
            );
        }
        for g in [
            "coefficient(F,x,4)",
            "coefficient(F,t,13)",
            "coefficient(F,t,4) assuming F>0",
            "coefficient(F/t,t,2)",
        ] {
            assert!(series(&["F(0)=1", "F'=0"], g)?.compile().is_err(), "{g}");
        }
        Ok(())
    }
}
