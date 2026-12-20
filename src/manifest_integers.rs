//! Integer relations with explicit domains. A perfect square is an
//! existential condition. Its root is introduced only by the compiler.
use super::*;

fn square_conditions(d: &mut Declaration, s: &str) -> Option<()> {
    let terms = if let Some(list) = s.strip_suffix(" are all perfect squares") {
        list.split(", ")
            .flat_map(|x| x.split(" and "))
            .collect::<Vec<_>>()
    } else {
        vec![s.strip_suffix(" is a perfect square")?]
    };
    for term in terms {
        let expr = formula(d, term)?;
        d.constraints
            .push(Constraint::Formula(format!("is_square({expr})")))
    }
    Some(())
}

fn squares(s: &str) -> Option<Declaration> {
    if let Some(s) = prefix(s, &["For nonnegative integers "]) {
        let (given, query) = s.split_once(", how large can ")?;
        let (pair, facts) = given.split_once(" with ")?;
        let (a, b) = pair.split_once(">=")?;
        if names(&format!("{a},{b}"))?.len() != 2 {
            return None;
        }
        let mut d = scalars(&[a, b], "natural", false);
        d.constraints.push(Constraint::Formula(pair.into()));
        for fact in facts.split(" and ") {
            let test = if let Some(x) = fact.strip_suffix(" positive") {
                if !d.unknowns.contains_key(x) {
                    return None;
                }
                format!("{x}>0")
            } else {
                format!(
                    "is_square({})",
                    formula(&d, fact.strip_suffix(" a perfect square")?)?
                )
            };
            d.constraints.push(Constraint::Formula(test))
        }
        let x = query.strip_suffix(" be")?;
        if !d.unknowns.contains_key(x) {
            return None;
        }
        d.goal = Goal::Maximum(x.into());
        return Some(d);
    }
    let (goal, s) = objective(s)?;
    if !matches!(goal(String::new()), Goal::Minimum(_) | Goal::Maximum(_)) {
        return None;
    }
    let (bound, facts) = s.strip_prefix("integer ")?.split_once(" for which ")?;
    let (x, m) = bound.split_once('>')?;
    if names(x)?.len() != 1 || !m.bytes().all(|c| c.is_ascii_digit()) || m.is_empty() {
        return None;
    }
    let mut d = scalars(&[x], "natural", false);
    d.constraints.push(Constraint::Formula(bound.into()));
    square_conditions(&mut d, facts)?;
    d.goal = goal(x.into());
    Some(d)
}

fn representations(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &[
            "What is the least integer representable as a sum of two positive integer ",
            "Find the least integer representable as a sum of two positive integer ",
        ],
    )?;
    let (power, rest) = s.split_once(" in at least ")?;
    let k = match power {
        "squares" => 2,
        "cubes" => 3,
        "fourth powers" => 4,
        _ => return None,
    };
    let n = number(
        rest.strip_suffix(" distinct ways? Interchanging the summands gives the same way")?,
    )?;
    if !(2..=8).contains(&n) {
        return None;
    }
    let mut d = scalars(&[], "natural", false);
    let mut sum = None;
    let mut previous = None;
    for pair in b"abcdefghjklmnopqr".chunks_exact(2).take(n) {
        let [a, b] = [char::from(pair[0]), char::from(pair[1])];
        for v in [a, b] {
            d.unknowns.insert(
                v.to_string(),
                Unknown::Scalar(Domain::Named("natural".into())),
            );
        }
        // Sorting within each pair removes swaps. With a fixed sum of
        // positive powers, distinct smaller terms distinguish the pairs.
        d.constraints.push(Constraint::Formula(match previous {
            None => format!("{a}>0"),
            Some(v) => format!("{v}<{a}"),
        }));
        d.constraints.push(Constraint::Formula(format!("{a}<={b}")));
        let term = format!("{a}^{k}+{b}^{k}");
        if let Some(first) = &sum {
            d.constraints
                .push(Constraint::Formula(format!("{first}={term}")))
        } else {
            sum = Some(term)
        }
        previous = Some(a);
    }
    d.goal = Goal::Minimum(sum?);
    Some(d)
}

fn sphere(s: &str) -> Option<Declaration> {
    let (head, rest) =
        prefix(s, &["How many ordered integer "])?.split_once(" lie on the radius-")?;
    let (radius, dimensions) = rest.split_once(" sphere centered at the origin in ")?;
    let n = tuple_size(head)?;
    if number(dimensions.strip_suffix(" dimensions, with signs distinguished")?)? != n {
        return None;
    }
    let r = radius.parse::<i32>().ok()?;
    if r < 0 {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("1..{n}")),
            to: Domain::Named(format!("{}..{r}", -r)),
            sampling: None,
        }),
    );
    d.constraints.push(Constraint::Formula(format!(
        "sum(j in 1..{n}: x(j)^2)={}",
        i64::from(r) * i64::from(r)
    )));
    Some(d)
}

fn bounded_tuples(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &["How many ordered ", "Count the ordered ", "Count ordered "],
    )?;
    let (arity, tail) = s.split_once(" (")?;
    let (vars, tail) = tail.split_once(") ")?;
    let vars = names(vars)?;
    if vars.len() != tuple_size(arity.strip_prefix("integer ").unwrap_or(arity))? {
        return None;
    }
    let (lo, hi, rest) = if let Some(r) = tail.strip_prefix("of integers from ") {
        let (range, rest) = r.split_once(" inclusive ")?;
        let (lo, hi) = split(range, &[" to ", " through "])?;
        (lo, hi, rest)
    } else {
        let (domain, rest) = tail.strip_prefix("in [")?.split_once(" ")?;
        let (range, n) = domain.split_once("]^")?;
        if number(n)? != vars.len() || !arity.starts_with("integer ") {
            return None;
        }
        let (lo, hi) = range.split_once(',')?;
        (lo, hi, rest)
    };
    let (lo, hi) = (lo.parse::<i32>().ok()?, hi.parse::<i32>().ok()?);
    if lo > hi {
        return None;
    }
    let mut d = scalars(&vars, &format!("{lo}..{hi}"), false);
    let rest = rest
        .strip_suffix("? Include boundary points")
        .unwrap_or(rest);
    let rest = if let Some((main, annotation)) = rest.split_once(". This counts lattice points in ")
    {
        if !matches!(
            annotation,
            "a flow polytope" | "a polytope" | "the box" | "the polytope"
        ) {
            return None;
        }
        main
    } else {
        rest
    };
    let mut eqs = prefix(
        rest,
        &[
            "satisfying ",
            "satisfy ",
            "lie on the surface ",
            "lie on the curve ",
            "lie on the Markov surface ",
        ],
    )?;
    if let Some((amount, body)) = eqs
        .strip_prefix("the ")
        .and_then(|s| s.split_once(" simultaneous equations "))
    {
        if number(amount)? != body.split(',').count() {
            return None;
        }
        eqs = body
    }
    for eq in eqs.split(',').flat_map(|x| x.split(" and ")) {
        d.constraints
            .push(Constraint::Formula(formula(&d, eq.trim())?));
    }
    Some(d)
}

fn counts(s: &str) -> Option<Declaration> {
    let body = prefix(s, &["A change machine pays exactly ", "Pay exactly "])?;
    let (total, rest) = body.split_once(" units in coins of denominations ")?;
    let total = number(total)?;
    let (values, rest) = rest.split_once(". ")?;
    let (condition, query) = rest.split_once(". ")?;
    if !matches!(
        query,
        "How many different nonnegative denomination counts are possible"
            | "How many different denomination counts are possible"
    ) {
        return None;
    }
    let mut d = scalars(&[], "natural", false);
    let mut prices = Names::new();
    for x in values.split(',') {
        let x = number(x.trim())?;
        if x == 0 || prices.len() >= 16 {
            return None;
        }
        let id = (b'a'..=b'z')
            .filter(|&c| c != b'i')
            .nth(prices.len())
            .map(char::from)?
            .to_string();
        d.unknowns
            .insert(id.clone(), Unknown::Scalar(Domain::Named("natural".into())));
        if prices.insert(x.to_string(), id).is_some() {
            return None;
        }
    }
    let paid = prices
        .iter()
        .map(|(k, x)| format!("{k}*{x}"))
        .collect::<Vec<_>>()
        .join("+");
    let (a, b) = prefix(condition, &["The combined number of "])?
        .split_once(" must equal the combined number of ")?;
    let group = |s: &str| -> Option<String> {
        let mut ids = Vec::new();
        for k in s
            .strip_suffix(" coins")?
            .split(" and ")
            .flat_map(|g| g.split(", "))
        {
            let x = prices.get(k)?.as_str();
            if ids.contains(&x) {
                return None;
            }
            ids.push(x)
        }
        Some(ids.join("+"))
    };
    d.constraints
        .push(Constraint::Formula(format!("{paid}={total}")));
    d.constraints
        .push(Constraint::Formula(format!("{}={}", group(a)?, group(b)?)));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    squares(s)
        .or_else(|| representations(s))
        .or_else(|| sphere(s))
        .or_else(|| bounded_tuples(s))
        .or_else(|| counts(s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bounded_functions_keep_the_space_evaluator() -> Result<()> {
        let m = Manifest::from_value(
            &json!({"version":1,"unknowns":{"a":"0..4","b":"0..4"},"constraints":["abs(a-2)=b"],"goal":{"count":"all"}}),
        )?;
        let r = m.discover(goal::DEFAULT_BUDGET)?;
        assert!(r.compiled.starts_with("Space "));
        let c = r.certificate().unwrap();
        assert!(matches!(&c.proof.answer,goal::Answer::Count{count} if count=="5"));
        assert!(c.verify_against(&m, None)?);
        Ok(())
    }

    #[test]
    fn square_conditions_keep_the_whole_equation() -> Result<()> {
        let request = |f: &str| {
            Manifest::from_value(
                &json!({"version":1,"unknowns":{"n":"natural"},"constraints":["n>4",f],"goal":{"minimum":"n"}}),
            )
        };
        let m = request("is_square(n+1)")?;
        let proof = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
        assert!(matches!(&proof.proof.answer,goal::Answer::Extremum{value,..} if value=="8"));
        assert!(proof.verify_against(&m, None)?);
        assert!(!proof.verify_against(&request("is_square(n+2)")?, None)?);
        assert!(m.discover(0)?.certificate().is_none());
        assert!(request("is_square(n+1/3)")?.compile()?.contains("n+1/3="));
        assert!(request("is_square((n+1)/3)")?
            .compile()?
            .contains("(n+1)=3*"));
        assert!(request("is_square(n+1) and n>10")?.compile().is_err());
        Ok(())
    }

    #[test]
    fn dimensions_and_qualifications_are_material() -> Result<()> {
        for text in [
            "Count the ordered integer triples (x,y,z) in [0,5]^2 satisfying x+y=z.",
            "How many ordered integer triples lie on the radius-6 sphere centered at the origin in four dimensions, with signs distinguished?",
            "What is the least integer representable as a sum of two positive integer cubes in at least two distinct ways? Interchanging the summands gives a different way.",
            "Find the least integer n>4 for which n+1 is a perfect square, excluding multiples of two.",
            "Consider the 2 by 2 integer matrices [[p,q],[r,s]] with entries from 0 through 3 inclusive. Among those with sum of squares of all three entries at most 18, how many have positive determinant?"
        ]{
            let m=Manifest::Statement{version:1,statement:text.into()};
            assert_eq!(m.compile()?,text)
        }
        Ok(())
    }
}
