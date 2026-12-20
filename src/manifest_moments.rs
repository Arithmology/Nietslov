//! Raw moments of finite measures. Distinguish an upper bound on the
//! support size (zero weights allowed) from named distinct atoms.
use super::*;
use crate::Rational;

fn values(s: &str) -> Option<Vec<Rational>> {
    s.split(',').map(|x| x.trim().parse().ok()).collect()
}

fn goal_order(s: &str) -> Option<(Objective, usize)> {
    let query = s.replacen(" its ", " the ", 1);
    let (goal, order) = objective(&query)?;
    Some((goal, aggregates::ordinal(order.strip_suffix(" moment")?)?))
}

fn named(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["a measure consists of "])?;
    let (n, s) = s.split_once(" atoms at distinct real positions ")?;
    let (xs, s) = s.split_once(" with unknown positive masses ")?;
    let (ps, s) = s.split_once(". Its moments of orders ")?;
    let (xs, ps) = (names(xs)?, names(ps)?);
    let n = number(n)?;
    if !(2..=10).contains(&n) || xs.len() != n || ps.len() != n {
        return None;
    }
    let mut d = scalars(&xs, "real", false);
    d.unknowns.extend(scalars(&ps, "positive", false).unknowns);
    if d.unknowns.len() != 2 * n {
        return None;
    }
    for (j, x) in xs.iter().enumerate() {
        for y in &xs[j + 1..] {
            d.constraints.push(Constraint::Formula(format!("{x}!={y}")));
        }
    }
    let moment = |k: usize| {
        xs.iter()
            .zip(&ps)
            .map(|(x, p)| match k {
                0 => p.to_string(),
                1 => format!("{p}*{x}"),
                _ => format!("{p}*{x}^{k}"),
            })
            .collect::<Vec<_>>()
            .join("+")
    };
    let (orders, s) = s.split_once(" are respectively ")?;
    let (observed, ask) = s.split_once(". ")?;
    let ks = orders
        .split(',')
        .map(|x| number(x.trim()))
        .collect::<Option<Vec<_>>>()?;
    let measurements = values(observed)?;
    if ks.len() != measurements.len() || ks.len() > 24 {
        return None;
    }
    for (k, y) in ks.into_iter().zip(measurements) {
        if k > 32 {
            return None;
        }
        d.constraints
            .push(Constraint::Formula(format!("{}={y}", moment(k))));
    }
    let (goal, k) = goal_order(ask)?;
    d.goal = goal(moment(k));
    Some(d)
}

fn family(n: usize, kind: &str) -> Unknown {
    Unknown::Object(Object::Function {
        from: Axes::One(format!("1..{n}")),
        to: Domain::Named(kind.into()),
        sampling: None,
    })
}

fn bounded(s: &str) -> Option<Declaration> {
    let (interval, s) = prefix(s, &["a probability measure on ["])?.split_once("] has at most ")?;
    let [a, b]: [Rational; 2] = values(interval)?.try_into().ok()?;
    let (n, s) = s.split_once(" atoms. Its first ")?;
    let n = number(n)?;
    if !(1..=16).contains(&n) || a >= b {
        return None;
    }
    let (m, s) = s.split_once(" raw moments are ")?;
    let (observed, ask) = s.split_once(" in order. ")?;
    let observed = values(observed)?;
    if number(m)? != observed.len() || observed.len() > 16 {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert("x".into(), family(n, "real"));
    d.unknowns.insert("p".into(), family(n, "nonnegative"));
    for require in [format!("x(i)>={a}"), format!("x(i)<={b}")] {
        d.constraints.push(Constraint::Each {
            forall: Names::from([("i".into(), format!("1..{n}"))]),
            filter: None,
            require,
        });
    }
    d.constraints
        .push(Constraint::Formula(format!("sum(i in 1..{n}: p(i))=1")));
    let moment = |k| format!("sum(i in 1..{n}: p(i)*x(i)^{k})");
    for (i, y) in observed.iter().enumerate() {
        // Keep exact rational observations in the polynomial grammar.
        let lhs = moment(i + 1);
        let equation = if y.is_integer() {
            format!("{lhs}={y}")
        } else {
            format!("{}*{lhs}={}", y.denom(), y.numer())
        };
        d.constraints.push(Constraint::Formula(equation));
    }
    let (goal, k) = goal_order(ask)?;
    d.goal = goal(moment(k));
    Some(d)
}

fn collision(s: &str) -> Option<Declaration> {
    let (ids, s) =
        prefix(s, &["let "])?.split_once(" be independent and identically distributed on {")?;
    let [x, y]: [&str; 2] = names(ids)?.try_into().ok()?;
    let (support, s) = s.split_once("}. Given ")?;
    let points = values(support)?;
    let n = points.len();
    if !(2..=32).contains(&n)
        || points
            .iter()
            .enumerate()
            .any(|(i, x)| points[..i].contains(x))
    {
        return None;
    }
    let (observations, ask) = s.split_once(", ")?;
    let ask = ask
        .strip_suffix("? Individual masses may vanish")
        .unwrap_or(ask);
    let (goal, what) = objective(ask)?;
    let event = prefix(what, &["probability that "])?;
    if event != format!("{x}={y}") && event != format!("{y}={x}") {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert("p".into(), family(n, "nonnegative"));
    d.constraints
        .push(Constraint::Formula(format!("sum(i in 1..{n}: p(i))=1")));
    for obs in observations.split(" and ") {
        let (var, value) = obs.strip_prefix("E[")?.split_once("]=")?;
        let value = value.parse::<Rational>().ok()?;
        let (id, order) = var.split_once('^').unwrap_or((var, "1"));
        let order = number(order)?;
        if !(1..=12).contains(&order) || ![x, y].contains(&id) {
            return None;
        }
        let terms = points
            .iter()
            .enumerate()
            .map(|(j, a)| format!("({a})^{order}*p({})", j + 1))
            .collect::<Vec<_>>()
            .join("+");
        d.constraints
            .push(Constraint::Formula(format!("{terms}={value}")));
    }
    d.goal = goal(format!("sum(i in 1..{n}: p(i)^2)"));
    Some(d)
}

#[path = "manifest_events.rs"]
mod events;

pub(super) fn infer(s: &str) -> Option<Declaration> {
    named(s)
        .or_else(|| bounded(s))
        .or_else(|| collision(s))
        .or_else(|| events::infer(s))
}
