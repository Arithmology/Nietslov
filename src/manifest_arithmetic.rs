//! Read arithmetic observations as direct remainder comparisons.
//! Periods, bounds, certificates and replay stay with the goal engine.
use super::*;

fn divisor(s: &str) -> Option<u32> {
    s.trim().parse::<u32>().ok().filter(|&n| n > 0)
}

fn closed(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["what is the ", "find the ", "determine the "])?;
    let (expr, m) =
        if let Some(r) = prefix(s, &["least nonnegative remainder of ", "remainder of "]) {
            let (expr, m) = split(r, &[" upon division by ", " when divided by "])?;
            (expr, divisor(m)?)
        } else {
            let (n, expr) = prefix(s, &["last "])?.split_once(" decimal digits of ")?;
            let n = number(n)?;
            if !(1..=9).contains(&n) {
                return None;
            }
            (expr, 10u32.pow(n as u32))
        };
    let mut d = scalars(&[], "natural", false);
    d.goal = Goal::Evaluate(format!("mod(({}),{m})", formula(&d, expr)?));
    Some(d)
}

pub(super) fn test(d: &Declaration, s: &str) -> Option<String> {
    if let Some((m, lhs)) = s.split_once(" divides ") {
        return Some(format!("mod({},{})=0", formula(d, lhs)?, divisor(m)?));
    }
    if let Some((lhs, m)) = s.split_once(" divisible by ") {
        let (lhs, op) = if let Some(t) = lhs.strip_suffix(" is not") {
            (t, "!=")
        } else {
            (lhs.strip_suffix(" is").unwrap_or(lhs), "=")
        };
        return Some(format!("mod({},{}){op}0", formula(d, lhs)?, divisor(m)?));
    }
    let (lhs, m) = s.split_once(" modulo ")?;
    let (expr, r) = split(lhs, &[" is congruent to ", " congruent to ", " is "])?;
    let (op, r) = if let Some(x) = r.strip_prefix("not ") {
        ("!=", x)
    } else if let Some(x) = r.strip_prefix("at most ") {
        ("<=", x)
    } else if let Some(x) = r.strip_prefix("at least ") {
        (">=", x)
    } else {
        ("=", r)
    };
    let m = divisor(m)?;
    let value = r.parse::<u32>().ok()?;
    // A stated residue must be canonical. A congruence permits
    // other representatives of the same class.
    let value = if lhs.contains(" congruent to ") {
        if op != "=" {
            return None;
        }
        value % m
    } else {
        if value >= m {
            return None;
        }
        value
    };
    Some(format!("mod({},{m}){op}{value}", formula(d, expr)?))
}

fn one_of(x: &str, s: &str) -> Option<String> {
    let entries = s
        .split(',')
        .flat_map(|x| x.split(" and "))
        .map(divisor)
        .collect::<Option<Vec<_>>>()?;
    let mut choices = Vec::new();
    if !(2..=5).contains(&entries.len()) {
        return None;
    }
    for (i, d) in entries.iter().enumerate() {
        if entries[..i].contains(d) {
            return None;
        }
        let mut terms = Vec::new();
        for (j, m) in entries.iter().enumerate() {
            let op = if i == j { "=" } else { "!=" };
            terms.push(format!("mod({x},{m}){op}0"))
        }
        choices.push(terms.join("&"))
    }
    Some(choices.join("|"))
}

fn tests(d: &mut Declaration, s: &str) -> Option<()> {
    let s = s.strip_suffix(" (least nonnegative residue)").unwrap_or(s);
    let s = if let Some(body) = s.strip_prefix("either ") {
        let (clause, rest) = body.split_once(" (or both)")?;
        let (a, b) = clause.split_once(" or ")?;
        let expr = format!("{}|{}", test(d, a)?, test(d, b)?);
        d.constraints.push(Constraint::Formula(expr));
        if rest.is_empty() {
            return Some(());
        }
        prefix(rest, &[", and in addition ", ", and "])?
    } else {
        s
    };
    for term in s.replace(", and ", ",").replace(" and ", ",").split(',') {
        let x = test(d, term.trim())?;
        d.constraints.push(Constraint::Formula(x));
    }
    Some(())
}

fn count(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["how many ", "count the ", "count "])?;
    let (scope, facts) = split(s, &[" are divisible by ", " have ", " such that "])?;
    let (id, lo, hi) = if let Some(s) = prefix(scope, &["positive "]) {
        let (id, n) = split(s, &[" strictly below ", " at most "])?;
        let x = if id == "integers" { "n" } else { id };
        let upper = n
            .parse::<u64>()
            .ok()?
            .checked_sub(u64::from(scope.contains(" strictly below ")))?;
        (x, 1, upper)
    } else {
        let (id, span) = prefix(scope, &["integers "])?.split_once(" from ")?;
        let (a, b) = span.strip_suffix(" inclusive")?.split_once(" through ")?;
        (id, a.parse().ok()?, b.parse().ok()?)
    };
    if names(id)?.len() != 1 || lo > hi || hi > i64::MAX as u64 {
        return None;
    }
    let mut d = scalars(&[id], &format!("{lo}..{hi}"), false);
    if s[scope.len()..]
        .trim_start()
        .starts_with("are divisible by ")
    {
        let expr = if let Some(list) = facts.strip_prefix("exactly one of ") {
            one_of(id, list)?
        } else {
            format!("mod({id},{})=0", divisor(facts)?)
        };
        d.constraints.push(Constraint::Formula(expr));
    } else {
        tests(&mut d, facts)?
    }
    Some(d)
}

fn least(s: &str) -> Option<Declaration> {
    let (goal, scope) = objective(s)?;
    if !matches!(goal(String::new()), Goal::Minimum(_)) {
        return None;
    }
    let scope = prefix(scope, &["positive "])?;
    let id;
    let mut d;
    if let Some(s) = prefix(scope, &["multiple of "]) {
        id = "n";
        let (multiple, rest) = s.split_once(" that leaves ")?;
        d = scalars(&[id], "positive_integer", false);
        d.constraints.push(Constraint::Formula(format!(
            "mod({id},{})=0",
            divisor(multiple)?
        )));
        for term in rest.split(" and ") {
            let (r, m) = term
                .strip_prefix("remainder ")?
                .split_once(" upon division by ")?;
            let (r, m) = (r.parse::<u32>().ok()?, divisor(m)?);
            if r >= m {
                return None;
            }
            d.constraints
                .push(Constraint::Formula(format!("mod({id},{m})={r}")))
        }
    } else {
        let (head, facts) = split(scope, &[" such that ", " for which "])?;
        id = optional(head, &["integer "]);
        if names(id)?.len() != 1 {
            return None;
        }
        d = scalars(&[id], "positive_integer", false);
        tests(&mut d, facts)?;
    }
    d.goal = goal(id.into());
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    closed(s).or_else(|| least(s)).or_else(|| count(s))
}

#[cfg(test)]
mod checks {
    use super::*;
    use serde_json::json;

    fn over(test: &str) -> Result<Manifest> {
        Manifest::from_value(
            &json!({"version":1,"unknowns":{"x":"1..12"},"constraints":[test],"goal":{"count":"all"}}),
        )
    }

    #[test]
    fn disjunction_and_grouping_survive_replay() -> Result<()> {
        for (test, n) in [
            ("mod(x,3)=0 | mod(x,4)=0 & x>6", "5"),
            ("(mod(x,3)=0 | mod(x,4)=0) & x>6", "3"),
            ("mod(x,3)=0 | mod(x,4)=0", "6"),
        ] {
            let m = over(test)?;
            let d = m.discover(goal::DEFAULT_BUDGET)?;
            let c = d.certificate().unwrap();
            assert!(c.verify_against(&m, None)?);
            assert!(!c.verify_against(&over("x>6")?, None)?);
            assert!(matches!(c.proof.answer,goal::Answer::Count{count} if count==n));
            assert!(m.discover(0)?.certificate().is_none());
        }
        for bad in ["x=1 |", "x=1&&x=2", "x=1|z=1", "(x=1|x=2", "x=1 | (x=2 | )"] {
            assert!(over(bad)?.compile().is_err(), "{bad}");
        }
        let deep = format!("{}x=1{}", "(".repeat(32), ")".repeat(32));
        assert!(over(&deep)?.compile().is_err());
        Ok(())
    }

    #[test]
    fn reject_ambiguous_arithmetic_and_bad_ranges() -> Result<()> {
        for statement in [
            "Count the integers n from 1 through 8 inclusive such that either n is 1 modulo 3 or n is 1 modulo 5.",
            "How many positive n at most 5 have x congruent to 2 modulo 3?",
            "How many positive integers strictly below 80 are divisible by exactly one of 2, 2 and 5?",
            "How many positive integers strictly below 80 are divisible by one or more of 2 and 3?",
            "How many positive integers strictly below 1 are divisible by 2?",
            "Find the least positive multiple of 3 that leaves remainder 7 upon division by 4.",
            "Find the last two decimal digits of 4^3 or 2^6.",
            "What is the remainder of 12 upon division by 0?",
            "Find the least positive k such that 4 divides k+1, unless k=3.",
        ]{
            let m=Manifest::Statement{version:1,statement:statement.into()};
            let d=m.discover(goal::DEFAULT_BUDGET)?;
            assert!(d.inferred.is_none() && d.certificate().is_none(),"{statement}")
        }
        Ok(())
    }
}
