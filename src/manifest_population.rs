//! Sampling a population of labelled positions. Equal marks do not
//! collapse distinct outcomes, even when only their order statistics matter.
use super::{compile, integer, read, Constraint, Declaration, Domain, Goal, Sample, Sampling};
use crate::manifest::{Given, Names};

fn question(s: &str) -> Option<(Vec<&str>, &str)> {
    let (conditions, ask) = if let Some(tail) = read::prefix(s, &["given "]) {
        let (facts, ask) = tail
            .strip_prefix("that ")
            .unwrap_or(tail)
            .split_once(", ")?;
        (facts.split(" and ").collect(), ask)
    } else {
        (vec![], s)
    };
    Some((
        conditions,
        read::prefix(ask, &["find the ", "what is the "])?,
    ))
}

fn urn(head: &str, rest: &str) -> Option<Declaration> {
    let (draw, query) = rest.split_once(". ")?;
    let (n, how) = draw.split_once(" balls were drawn uniformly ")?;
    let count = read::number(n)?;
    let sampling = super::replacement(how)?;
    if !(1..=compile::AXES).contains(&count) {
        return None;
    }
    let mut given = Names::new();
    let mut positions = Vec::new();
    let groups = head
        .strip_suffix(" balls")?
        .replace(", and ", ",")
        .replace(" and ", ",");
    for group in groups.split(',') {
        let (size, label) = group.trim().split_once(' ')?;
        let size = read::number(size)?;
        if size == 0
            || size > compile::VALUES - positions.len()
            || !label.bytes().all(|c| c.is_ascii_lowercase())
        {
            return None;
        }
        let value = given.len() as i64;
        if given
            .insert(label.to_owned(), Given::Integer(value))
            .is_some()
        {
            return None;
        }
        positions.extend(std::iter::repeat_n(value, size));
    }
    if sampling.is_some() && count > positions.len() {
        return None;
    }
    let event = |s: &str| {
        if let Some(label) = s.strip_prefix("at least one is ") {
            return given
                .contains_key(label)
                .then(|| format!("contains_all(x,{label})"));
        }
        let n = s.strip_prefix("all ")?.strip_suffix(" colors occur")?;
        (read::number(n)? == given.len()).then(|| {
            format!(
                "contains_all(x,{})",
                given.keys().cloned().collect::<Vec<_>>().join(",")
            )
        })
    };
    let (conditions, ask) = question(query)?;
    let constraints = conditions
        .into_iter()
        .map(|s| Some(Constraint::Formula(event(s)?)))
        .collect::<Option<_>>()?;
    let ask = ask.strip_prefix("probability ")?;
    let goal = Goal::Probability(event(ask.strip_prefix("that ").unwrap_or(ask))?);
    let sample = Sample {
        count,
        domain: Domain::Values(positions),
        sampling,
    };
    let mut d = sample.declaration(constraints, goal);
    d.given = given;
    Some(d)
}

// Alias a sorted observation only after the scalar reader has accounted
// for every letter, operation and implicit multiplication.
fn ranked(ids: &[&str], s: &str) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    let expr = read::formula(&read::scalars(ids, "integer", false), s)?;
    let mut result = String::new();
    for c in expr.chars() {
        if c.is_ascii_alphabetic() {
            let i = ids.iter().position(|id| id.starts_with(c))? + 1;
            result.push_str(&format!("x({i})"));
        } else {
            result.push(c)
        }
    }
    Some(result)
}

fn tickets(head: &str, rest: &str) -> Option<Declaration> {
    let (n, body) = head.split_once(' ')?;
    let body = body.strip_prefix("distinct ").unwrap_or(body);
    let labels = body
        .strip_prefix("tickets have labels ")
        .or_else(|| body.strip_prefix("tickets carry labels "))?;
    let mut values = labels
        .split(',')
        .map(|x| integer(x.trim()).map(i64::from))
        .collect::<Option<Vec<_>>>()?;
    if values.len() != read::number(n)? {
        return None;
    }
    let (draw, query) = rest.split_once(". ")?;
    let draw = read::prefix(draw, &["choose a uniform ", "draw a uniform "])?;
    let (size, tail) = draw.split_once("-ticket subset")?;
    let count = read::number(size)?;
    if count == 0 || count > values.len() || count > compile::AXES {
        return None;
    }
    let mut ids = Vec::new();
    if !tail.is_empty() {
        for id in tail
            .strip_prefix(" and sort its labels ")?
            .split("<=")
            .map(str::trim)
        {
            if id.len() != 1 || !id.as_bytes()[0].is_ascii_alphabetic() || ids.contains(&id) {
                return None;
            }
            ids.push(id)
        }
        if ids.len() != count {
            return None;
        }
    }
    // A permutation of physical tickets is a bijection on their k-subsets.
    // Pick indexes in increasing order so that x(i) is the i-th smallest mark.
    values.sort_unstable();
    let sample = Sample {
        count,
        domain: Domain::Values(values),
        sampling: Some(Sampling::Pick),
    };
    let (conditions, ask) = question(query)?;
    let mut constraints = Vec::new();
    for condition in conditions {
        let expr = sample
            .event(condition)
            .or_else(|| ranked(&ids, condition))?;
        constraints.push(Constraint::Formula(expr));
    }
    let goal = if let Some(s) = ask.strip_prefix("probability that ") {
        Goal::Probability(sample.event(s).or_else(|| ranked(&ids, s))?)
    } else {
        let s = ask.strip_prefix("expected ")?;
        let expr = if let Some((kind, labels)) = s.split_once(" of the ") {
            if read::number(labels.strip_suffix(" labels")?)? != count {
                return None;
            }
            sample.statistic(kind)?
        } else {
            let s = s.strip_prefix("value of ").unwrap_or(s);
            sample.statistic(s).or_else(|| ranked(&ids, s))?
        };
        Goal::Expectation(expr)
    };
    Some(sample.declaration(constraints, goal))
}

pub(super) fn infer(head: &str, rest: &str) -> Option<Declaration> {
    if let Some(groups) = head.strip_prefix("an urn has ") {
        urn(groups, &rest.to_ascii_lowercase())
    } else {
        tickets(head, rest)
    }
}
