//! Indexed equations with finite scope. Preserve the difference between
//! definitions using earlier entries and simultaneous boundary conditions.
use super::*;

fn interval(s: &str) -> Option<(&str, usize, usize)> {
    let (i, r) = s.split_once('=')?;
    let (a, b) = split(r, &[",...,", " through "])?;
    Some((identifier(i)?, number(a)?, number(b)?))
}

fn statistic(s: &str, id: &str, n: usize) -> Option<String> {
    let (s, tail) = s
        .split_once(" minus ")
        .map_or((s, None), |(a, b)| (a, Some(b)));
    let (s, denominator) = s
        .split_once(" with denominator ")
        .map_or((s, None), |(a, b)| (a, Some(b)));
    let (name, amount) = s.rsplit_once(" of ")?;
    let (count, kind) = optional(amount, &["all ", "the "]).split_once(' ')?;
    if !matches!(kind, "entries" | "states" | "terms") || number(count)? != n {
        return None;
    }
    let op = match name {
        "sample variance" => "svar",
        "population variance" => "pvar",
        "sum of the squares" | "sum of squares" => "sumsq",
        "sum" => "sum",
        "median" => "median",
        "mean" => "mean",
        "product" => "product",
        "maximum" => "max",
        "minimum" => "min",
        _ => return None,
    };
    if let Some(k) = denominator {
        let expected = match op {
            "svar" => n.checked_sub(1)?,
            "pvar" => n,
            _ => return None,
        };
        if number(k)? != expected || expected == 0 {
            return None;
        }
    }
    let mut observation = format!("{op}({id})");
    if let Some(tail) = tail {
        let (k, last) = tail.split_once(" times the square of their ")?;
        if !matches!(last, "mean" | "median" | "sum") {
            return None;
        }
        observation.push_str(&format!("-{}*{last}({id})^2", number(k)?));
    }
    Some(observation)
}

fn recurrence(s: &str) -> Option<Declaration> {
    let (start, rest) = s.split_once(". For ")?;
    let (step, q) = rest.split_once(". ")?;
    let (r, step) = split(step, &[" let ", ", set ", ", let ", " set "])?;
    let (index, first, last) = interval(r)?;
    let (lhs, rhs) = split(step, &[" be ", "="])?;
    let id = identifier(lhs.get(..1)?)?;
    let lhs = subscripts(lhs, id)?;
    if id == index || lhs != format!("{id}({index})") {
        return None;
    }
    let (scope, values) = start.split_once(" starts ")?;
    let domain = match scope.to_ascii_lowercase().as_str() {
        "a controller" | "an integer sequence" => "integer",
        "a sequence" | "a real sequence" => "real",
        _ => return None,
    };
    let initial = if let Some(seed) = prefix(values, &["at index 1 with "]) {
        seed.split(',')
            .map(|x| x.trim().parse::<i64>().ok())
            .collect::<Option<Vec<_>>>()?
    } else {
        let mut v = vec![];
        for eq in prefix(values, &["with "])?
            .split(" and ")
            .flat_map(|x| x.split(", "))
        {
            let (var, value) = eq.split_once('=')?;
            if subscripts(var.trim(), id)? != format!("{id}({})", v.len() + 1) {
                return None;
            }
            v.push(value.trim().parse::<i64>().ok()?);
        }
        v
    };
    if first != initial.len() + 1 || first > last || last > 64 {
        return None;
    }
    let rhs = subscripts(rhs, id)?;
    let rhs = if let Some(expr) = prefix(&rhs, &["the least nonnegative remainder of "]) {
        let (t, m) = expr.split_once(" upon division by ")?;
        let m = number(m)?;
        if m == 0 {
            return None;
        }
        format!("mod({t},{m})")
    } else {
        rhs
    };
    let (goal, query) = objective(q)?;
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Sequence(Sequence {
            domain: domain.into(),
            initial,
            index: index.into(),
            through: Some(last),
            rule: format!("{lhs}={rhs}"),
        })),
    );
    d.goal = goal(statistic(query, id, last)?);
    Some(d)
}

fn boundary(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["A real sequence "])?;
    let (label, rest) = s.split_once(" satisfies ")?;
    let (a, b) = label.split_once(",...,")?;
    let id = identifier(a.strip_suffix("_1")?)?;
    let n = number(b.strip_prefix(id)?.strip_prefix('_')?)?;
    let (eqs, rest) = rest.split_once(". ")?;
    let (eq, r) = eqs.split_once(" for ")?;
    let (i, lo, hi) = interval(r)?;
    if i == id || lo > hi || hi > n || n > 64 {
        return None;
    }
    let mut d = scalars(&[i], "integer", false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("1..{n}")),
            to: Domain::Named("real".into()),
            sampling: None,
        }),
    );
    let require = formula(&d, &subscripts(eq, id)?)?;
    d.unknowns.shift_remove(i);
    d.constraints.push(Constraint::Each {
        forall: Names::from([(i.to_string(), format!("{lo}..{hi}"))]),
        filter: None,
        require,
    });
    let (boundary, question) = prefix(rest, &["The boundary conditions are "])?.split_once(". ")?;
    for line in boundary.split(" and ") {
        d.constraints
            .push(Constraint::Formula(formula(&d, &subscripts(line, id)?)?));
    }
    let (goal, q) = objective(question)?;
    let expr = statistic(q, id, n)?;
    let power = if expr == format!("sumsq({id})") {
        "^2"
    } else if expr == format!("sum({id})") {
        ""
    } else {
        return None;
    };
    d.goal = goal(format!("sum(k0 in 1..{n}: {id}(k0){power})"));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    boundary(s).or_else(|| recurrence(s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_whole_sequence_needs_both_endpoints_and_prior_references() -> Result<()> {
        let mut d = json!({"version":1,"unknowns":{"y":{"type":"sequence","domain":"integer","index":"j","initial":[2],"rule":"y(j)=y(j-1)+2"}},"goal":{"find":"svar(y)"}});
        assert!(Manifest::from_value(&d)?.compile().is_err());
        d["unknowns"]["y"]["through"] = json!(5);
        let m = Manifest::from_value(&d)?;
        let c = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
        assert!(c.verify_against(&m, None)?);
        assert!(matches!(&c.proof.answer,goal::Answer::Value{value} if value=="10"));
        assert!(m.discover(0)?.certificate().is_none());
        d["goal"]["find"] = json!("pvar(y)");
        assert!(!c.verify_against(&Manifest::from_value(&d)?, None)?);
        for bad in ["y(j)=y(j+1)", "y(j)=y(j-2)", "y(j)=y(j)", "y(j)=median(y)"] {
            d["unknowns"]["y"]["rule"] = json!(bad);
            assert!(Manifest::from_value(&d)?.compile().is_err(), "{bad}");
        }
        Ok(())
    }
    #[test]
    fn preserve_powers_and_reject_inconsistent_sampling_claims() -> Result<()> {
        let ask = |tail: &str| {
            Manifest::Statement{version:1,statement:format!("An integer sequence starts at index 1 with 5. For n=2 through 4, set a(n)=a(n-1)+2. Find the {tail}.")}
        };
        let m = ask("sum of squares of all four terms minus 4 times the square of their median");
        let c = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
        assert!(matches!(&c.proof.answer,goal::Answer::Value{value} if value=="20"));
        assert!(c.verify_against(&m, None)?);
        for bad in [
            "sample variance of all four terms with denominator 4",
            "median of the 5 entries",
            "population variance of all four terms with denominator 3",
            "sum of all 4 terms excluding ties",
        ] {
            assert!(
                ask(bad)
                    .discover(goal::DEFAULT_BUDGET)?
                    .certificate()
                    .is_none(),
                "{bad}"
            );
        }
        Ok(())
    }
}
