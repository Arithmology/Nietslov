//! Products of binary observations. Independence only factorizes the
//! specified products, and only inside the stated conditioning class.
use super::*;

fn indicators<'a>(s: &'a str, separator: &str) -> Option<(Vec<&'a str>, &'a str)> {
    let (n, s) = s.split_once(separator)?;
    let (vars, s) = s.split_once(' ')?;
    let vars = names(vars)?;
    if number(n)? != vars.len() || !(2..=8).contains(&vars.len()) {
        return None;
    }
    Some((vars, s))
}

// Read one joint expectation per supplied set of labels.
fn groups(s: &str, ids: &[&str], values_s: &str) -> Option<Vec<(Vec<usize>, Rational)>> {
    let values = values(values_s)?;
    let mut groups = Vec::new();
    for word in s.split(',').map(str::trim) {
        if word.is_empty() || !word.is_ascii() {
            return None;
        }
        let mut group = Vec::new();
        for j in 0..word.len() {
            let i = ids.iter().position(|&id| id == &word[j..j + 1])? + 1;
            if group.contains(&i) {
                return None;
            }
            group.push(i);
        }
        groups.push(group)
    }
    if groups.len() != values.len()
        || values
            .iter()
            .any(|q| q < &Rational::from_integer(0.into()) || q > &Rational::from_integer(1.into()))
    {
        return None;
    }
    Some(groups.into_iter().zip(values).collect())
}

fn probabilities(d: &mut Declaration, id: &str, n: usize) {
    d.unknowns.insert(id.into(), family(n, "positive"));
    d.constraints.push(Constraint::Each {
        forall: Names::from([("i".into(), format!("1..{n}"))]),
        filter: None,
        require: format!("{id}(i)<1"),
    });
}

fn product(id: &str, xs: &[usize]) -> String {
    xs.iter()
        .map(|j| format!("{id}({j})"))
        .collect::<Vec<_>>()
        .join("*")
}

fn conditional(s: &str) -> Option<Declaration> {
    let (vars, s) = indicators(s, " binary readings ")?;
    let s = prefix(
        s,
        &["are conditionally independent given a binary latent class. "],
    )?;
    let s=prefix(s,&["Both classes and both outcomes of each reading within each class have positive probability. ",
        "Class and conditional outcome probabilities are strictly positive. "])?;
    let s = prefix(s, &["The expectations of "])?;
    let (terms, s) = s.split_once(" respectively are ")?;
    let (observed, q) = s.split_once(". ")?;
    let mut d = scalars(&["p"], "positive", false);
    d.constraints.push(Constraint::Formula("p<1".into()));
    for id in ["a", "b"] {
        probabilities(&mut d, id, vars.len());
    }
    for (set, y) in groups(terms, &vars, observed)? {
        d.constraints.push(Constraint::Formula(format!(
            "p*{}+(1-p)*{}={y}",
            product("a", &set),
            product("b", &set)
        )));
    }
    let (goal, what) = objective(q)?;
    let event = prefix(
        what,
        &["probability that two independent subjects belong to "],
    )?;
    d.goal = goal(
        match event {
            "the same latent class" => "p^2+(1-p)^2",
            "different latent classes" => "2*p*(1-p)",
            _ => return None,
        }
        .into(),
    );
    Some(d)
}

fn components(s: &str) -> Option<Declaration> {
    let (vars, s) = indicators(s, " independent components ")?;
    let n = vars.len();
    let s = prefix(
        s,
        &["each have a working probability strictly between 0 and 1. The probabilities of "],
    )?;
    let (group, s) = s.split_once(" working in pools ")?;
    let m = if group == "both" {
        2
    } else {
        number(prefix(group, &["all "])?)?
    };
    let (terms, s) = s.split_once(" are respectively ")?;
    let (observed, q) = s.split_once(". ")?;
    let mut d = scalars(&[], "real", false);
    probabilities(&mut d, "p", n);
    for (set, y) in groups(terms, &vars, observed)? {
        if m != set.len() {
            return None;
        }
        d.constraints
            .push(Constraint::Formula(format!("{}={y}", product("p", &set))));
    }
    let (goal, what) = objective(q)?;
    let (k, total) = prefix(what, &["probability that exactly "])?.split_once(" of the ")?;
    let k = number(k)?;
    if number(total.strip_suffix(" work")?)? != n || k > n {
        return None;
    }
    let choices = (0..1usize << n)
        .filter(|m| m.count_ones() as usize == k)
        .map(|mask| {
            (1..=n)
                .map(|j| {
                    if mask & (1 << (j - 1)) != 0 {
                        format!("p({j})")
                    } else {
                        format!("(1-p({j}))")
                    }
                })
                .collect::<Vec<_>>()
                .join("*")
        });
    d.goal = goal(choices.collect::<Vec<_>>().join("+"));
    Some(d)
}

fn pairwise(s: &str) -> Option<Declaration> {
    let (n, ask) = s.split_once(" unbiased bits are pairwise independent. ")?;
    let n = number(n)?;
    if !(2..=64).contains(&n) {
        return None;
    }
    let (goal, what) = objective(ask)?;
    let what = prefix(what, &["probability that "])?;
    let (count, value) = what.split_once(" are ")?;
    let k = if let Some(total) = prefix(count, &["all "]) {
        if number(total)? != n {
            return None;
        }
        n
    } else {
        let (k, total) = prefix(count, &["exactly "])?.split_once(" of the ")?;
        if number(total)? != n {
            return None;
        }
        number(k)?
    };
    if k > n {
        return None;
    }
    let ones = match number(value)? {
        0 => n - k,
        1 => k,
        _ => return None,
    };
    // For S = sum of the bits, fairness and pairwise independence give
    // E[S] = n/2 and E[S(S-1)] = n(n-1)/4. Conversely, for any such
    // law choose S sites uniformly without replacement. The probability
    // that any pair is selected is E[S(S-1)]/(n(n-1)) = 1/4 and both
    // marginals are 1/2. This lifts every feasible count law, retaining
    // every count event. It does not require the original law to be
    // exchangeable and cannot be used for a labeled event.
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        "p".into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("0..{n}")),
            to: Domain::Named("nonnegative".into()),
            sampling: None,
        }),
    );
    d.constraints.extend(
        [
            format!("sum(i in 0..{n}: p(i))=1"),
            format!("2*sum(i in 1..{n}: i*p(i))={n}"),
            format!("4*sum(i in 2..{n}: i*(i-1)*p(i))={}", n * (n - 1)),
        ]
        .map(Constraint::Formula),
    );
    d.goal = goal(format!("p({ones})"));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    conditional(s)
        .or_else(|| components(s))
        .or_else(|| pairwise(s))
}
