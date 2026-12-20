//! Polynomial data and unary functions. Only argument spelling and the
//! given mathematical roles enter the declaration.
use super::*;

fn identifier(s: &str) -> Option<&str> {
    (s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()).then_some(s)
}

fn equation_goal(s: &str, definition: Option<(&str, Given)>) -> Option<Declaration> {
    let s = prefix(
        s,
        &["find all real ", "find every real ", "determine all real "],
    )?;
    let (x, row) = split(s, &[" satisfying ", " with ", " such that "])?;
    let x = identifier(x)?;
    let mut d = scalars(&[x], "real", false);
    if let Some((id, value)) = definition {
        if id == x {
            return None;
        }
        d.given.insert(id.into(), value);
    }
    let equation = if row.contains('|') {
        let abs = |s: &str| {
            let inner = s.trim().strip_prefix('|')?.strip_suffix('|')?;
            Some(format!("abs({})", formula(&d, inner)?))
        };
        let (a, b) = row.split_once('=')?;
        format!("{}={}", abs(a)?, abs(b)?)
    } else {
        formula(&d, row)?
    };
    d.constraints.push(Constraint::Formula(equation));
    d.goal = Goal::Solve(x.into());
    Some(d)
}

fn defined(s: &str) -> Option<Declaration> {
    if let Some(def) = prefix(s, &["let ", "define "]) {
        let (def, goal) = def.split_once(". ")?;
        let (head, rhs) = def.split_once('=')?;
        let (id, x) = head.trim().strip_suffix(')')?.split_once('(')?;
        let id = identifier(id)?;
        let x = identifier(x)?;
        let value = formula(&scalars(&[x], "real", false), rhs)?;
        let def = Given::Map {
            parameter: x.into(),
            formula: value,
        };
        equation_goal(goal, Some((id, def)))
    } else {
        equation_goal(s, None)
    }
}

fn polynomial(s: &str) -> Option<Declaration> {
    let s = optional(s, &["a ", "an "]);
    let (field, s) = if let Some(s) = prefix(s, &["rational "]) {
        (Some(Field::Rational), s)
    } else if let Some(s) = prefix(s, &["real "]) {
        (Some(Field::Real), s)
    } else {
        (None, s)
    };
    let degree = ["constant ", "linear ", "quadratic ", "cubic ", "quartic "]
        .iter()
        .enumerate()
        .find_map(|(n, k)| Some((n as u8, prefix(s, &[k])?)));
    let body = prefix(degree.map_or(s, |(_, s)| s), &["polynomial "])?;
    let (spec, data) = split(body, &[" satisfies ", " has "])?;
    let (id, kind) = spec.split_once(' ').unwrap_or((spec, ""));
    let id = identifier(id)?;
    let (field, kind) = if let Some(t) = kind.strip_prefix("over the rationals") {
        if field.is_some() {
            return None;
        }
        (Field::Rational, t.trim())
    } else {
        (field.unwrap_or(Field::Real), kind)
    };
    let (degree, max_degree) = match degree {
        Some((d, _)) if kind.is_empty() => (Some(d), None),
        None => {
            let limit = prefix(kind, &["of degree "])?;
            if let Some(max) = prefix(limit, &["at most "]) {
                (None, Some(number(max)?.try_into().ok()?))
            } else {
                (Some(number(limit)?.try_into().ok()?), None)
            }
        }
        _ => return None,
    };
    let (facts, goal) = data.split_once(". ")?;
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Polynomial {
            field,
            degree,
            max_degree,
        }),
    );
    if let Some((row, range)) = facts.split_once(" for integers ") {
        let (a, b) = range.split_once(" through ")?;
        let var = identifier(row.strip_prefix(id)?.strip_prefix('(')?.split_once(')')?.0)?;
        if var == id {
            return None;
        }
        d.unknowns
            .insert(var.into(), Unknown::Scalar(Domain::Named("integer".into())));
        let require = formula(&d, row)?;
        d.unknowns.shift_remove(var);
        d.constraints.push(Constraint::Each {
            forall: Names::from([(
                var.into(),
                format!("{}..{}", a.parse::<i64>().ok()?, b.parse::<i64>().ok()?),
            )]),
            filter: None,
            require,
        });
    } else {
        conditions(&mut d, facts)?
    }
    conclusion(&mut d, goal)?;
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    polynomial(s)
        .or_else(|| defined(s))
        .or_else(|| sequence(s))
        .or_else(|| indexed::infer(s))
        .or_else(|| tables::infer(s))
        .or_else(|| observations::infer(s))
        .or_else(|| curves::infer(s))
}

#[path = "manifest_curves.rs"]
mod curves;
#[path = "manifest_indexed.rs"]
mod indexed;
#[path = "manifest_polynomial_data.rs"]
mod observations;
#[path = "manifest_tables.rs"]
mod tables;

// Normalize subscript notation without renumbering the terms.
fn subscripts(s: &str, id: &str) -> Option<String> {
    let mut result = String::new();
    let mut rest = s;
    while let Some((before, after)) = rest.split_once('_') {
        if !before.ends_with(id) {
            return None;
        }
        result.push_str(before);
        if after.starts_with('(') {
            rest = after;
            continue;
        }
        let mut n = after.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 && after.as_bytes().first()?.is_ascii_alphabetic() {
            n = 1
        }
        if n == 0 {
            return None;
        }
        result.push_str(&format!("({})", &after[..n]));
        rest = &after[n..];
    }
    result.push_str(rest);
    Some(result)
}

fn sequence(s: &str) -> Option<Declaration> {
    let (kind, body) = if let Some(body) = prefix(
        s,
        &[
            "an integer sequence starts at ",
            "an integer sequence starts with ",
        ],
    ) {
        ("integer", body)
    } else {
        (
            "real",
            prefix(
                s,
                &["a sequence starts at ", "a sequence starts with ", "let "],
            )?,
        )
    };
    let (facts, question) = body.split_once(". ")?;
    let (values, step) = split(facts, &[" and satisfies ", " and "])?;
    let id = identifier(values.split_once('_')?.0)?;
    let mut initial = vec![];
    for chain in values.split(',') {
        let (vars, value) = chain.trim().rsplit_once('=')?;
        let value = value.trim().parse::<i64>().ok()?;
        for var in vars.split('=') {
            if var.trim() != format!("{id}_{}", initial.len() + 1) {
                return None;
            }
            initial.push(value);
        }
    }
    let (step, scope) = step
        .split_once(" for ")
        .map_or((step, None), |(a, b)| (a, Some(b)));
    let step = subscripts(step, id)?;
    let head = step
        .split_once('=')?
        .0
        .trim()
        .strip_prefix(id)?
        .strip_prefix('(')?
        .strip_suffix(')')?;
    let (index, offset) = if let Some((i, k)) = head.split_once('+') {
        (identifier(i)?, k.parse::<usize>().ok()?)
    } else {
        (identifier(head)?, 0)
    };
    if id == index || offset > initial.len() {
        return None;
    }
    let start = initial.len() + 1 - offset;
    let through = if let Some(scope) = scope {
        if let Some(i) = prefix(
            scope,
            &["every positive integer ", "all positive integers "],
        ) {
            if i != index || start != 1 {
                return None;
            }
            None
        } else {
            let bounds = scope.strip_prefix(index)?.strip_prefix(" from ")?;
            let (a, b) = bounds.split_once(" through ")?;
            if number(a)? != start {
                return None;
            }
            Some(number(b)?.checked_add(offset)?)
        }
    } else {
        None
    };
    let mut d = scalars(&[index], "integer", false);
    let seq = Sequence {
        domain: kind.into(),
        initial,
        index: index.into(),
        rule: String::new(),
        through,
    };
    d.unknowns
        .insert(id.into(), Unknown::Object(Object::Sequence(seq.clone())));
    let rule = formula(&d, &step)?;
    d.unknowns.shift_remove(index);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Sequence(Sequence { rule, ..seq })),
    );
    let (goal, expr) = objective(question)?;
    let target = if let Some(n) = expr
        .strip_prefix("sum of its first ")
        .and_then(|s| s.strip_suffix(" terms"))
    {
        format!("sum(slot in 1..{}: {id}(slot))", number(n)?)
    } else {
        formula(&d, &subscripts(expr, id)?)?
    };
    d.goal = goal(target);
    Some(d)
}
