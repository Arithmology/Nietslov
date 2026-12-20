//! Read a shape, a complete list of matrix observations and one query.
use super::*;
#[path = "manifest_left_action.rs"]
mod actions;
#[path = "manifest_matrix_relations.rs"]
mod relations;

fn label(s: &str) -> Option<&str> {
    (s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()).then_some(s)
}

fn array(d: &mut Declaration, s: &str) -> Option<()> {
    let (name, entries) = s.trim().split_once('=')?;
    let name = label(name.trim())?;
    if d.unknowns.contains_key(name) || d.given.contains_key(name) {
        return None;
    }
    let mut rows = vec![];
    let compact = entries.trim().replace("], [", "],[");
    for row in compact.strip_prefix("[[")?.strip_suffix("]]")?.split("],[") {
        let mut r = vec![];
        for entry in row.split(',').map(str::trim) {
            if let Ok(n) = entry.parse::<i64>() {
                r.push(Entry::Integer(n))
            } else {
                let x = label(entry)?;
                if x == name || d.given.contains_key(x) {
                    return None;
                }
                d.unknowns
                    .entry(x.into())
                    .or_insert_with(|| Unknown::Scalar(Domain::Named("real".into())));
                r.push(Entry::Symbol(x.into()));
            }
        }
        rows.push(r)
    }
    d.given.insert(name.into(), Given::Matrix { entries: rows });
    Some(())
}

fn dimension(s: &str) -> Option<(usize, usize, &str)> {
    let (rows, s) = s.split_once(" by ")?;
    let (cols, s) = s.split_once(' ')?;
    let (r, c) = (number(rows)?, number(cols)?);
    (r > 0 && c > 0 && r.checked_mul(c)? <= 4096).then_some((r, c, s))
}

fn symbol(d: &Declaration) -> Option<&str> {
    let mut ids = d
        .unknowns
        .iter()
        .filter_map(|(id, x)| {
            matches!(x, Unknown::Object(Object::Matrix { .. })).then_some(id.as_str())
        })
        .chain(
            d.given
                .iter()
                .filter_map(|(id, x)| matches!(x, Given::Matrix { .. }).then_some(id.as_str())),
        );
    let id = ids.next()?;
    ids.next().is_none().then_some(id)
}

fn operation(s: &str) -> Option<(&'static str, &str)> {
    for (name, verb) in [
        ("squared Frobenius norm", "frobenius2"),
        ("trace", "trace"),
        ("tr", "trace"),
        ("permanent", "permanent"),
        ("determinant", "det"),
        ("det", "det"),
    ] {
        if let Some(after) = s
            .strip_prefix(name)
            .filter(|x| x.is_empty() || x.starts_with([' ', '(']))
        {
            return Some((verb, optional(after.trim(), &["of "])));
        }
    }
    None
}

fn observe(d: &Declaration, s: &str) -> Option<String> {
    let s = optional(s, &["the "]);
    if let Some(t) = s.strip_prefix('(').and_then(|x| x.strip_suffix(")^2")) {
        let (op, body) = operation(t)?;
        let q = argument(d, op, body)?;
        return Some(format!("{q}^2"));
    }
    let (op, body) = operation(s)?;
    argument(d, op, body)
}

fn argument(d: &Declaration, op: &str, s: &str) -> Option<String> {
    let body = if s.is_empty() { symbol(d)? } else { s };
    let body = if body.starts_with('(') && super::super::compile::call(body).ok()?.1.is_empty() {
        &body[1..body.len() - 1]
    } else {
        body
    };
    Some(format!("{op}({})", formula(d, body)?))
}

fn facts(d: &mut Declaration, s: &str) -> Option<()> {
    if let Some(value) = prefix(s, &["Frobenius norm "]).and_then(|x| x.strip_suffix(" each")) {
        let square = number(value)?.checked_pow(2)?;
        for (id, m) in &d.unknowns {
            if !matches!(m, Unknown::Object(Object::Matrix { .. })) {
                return None;
            }
            d.constraints
                .push(Constraint::Formula(format!("frobenius2({id})={square}")));
        }
        return Some(());
    }
    for clause in s.replace(", and ", ",").replace(" and ", ",").split(',') {
        let x = clause.trim();
        let (lhs, rhs) =
            split(x, &[" equal to ", " equals ", "="]).or_else(|| x.rsplit_once(' '))?;
        let lhs = observe(d, lhs)?;
        let value = number(rhs)
            .map(|k| k.to_string())
            .or_else(|| rhs.parse::<i64>().ok().map(|x| x.to_string()))?;
        d.constraints
            .push(Constraint::Formula(format!("{lhs}={value}")));
    }
    Some(())
}

fn header(s: &str) -> Option<(Declaration, &str)> {
    let mut d = scalars(&[], "real", false);
    let s = optional(s, &["for ", "let "]);
    let s = optional(s, &["a ", "an ", "the ", "arbitrary "]);
    let s = prefix(s, &["real "])?;
    if let Some(s) = prefix(s, &["matrix "]) {
        let (entries, f) = s.split_once(" has ")?;
        array(&mut d, entries)?;
        return Some((d, f));
    }
    let sym = prefix(s, &["symmetric "]);
    let (rows, columns, rest) = dimension(sym.unwrap_or(s))?;
    let mut ids = vec![];
    let facts = if let Some(rest) = prefix(rest, &["matrix "]) {
        let (id, rest) = split(rest, &[" has ", " with "])?;
        ids.push(label(id)?);
        rest
    } else {
        let rest = prefix(rest, &["matrices "])?;
        if let Some((names, facts)) = split(rest, &[" satisfy ", " with ", " of "]) {
            ids = super::names(names)?;
            facts
        } else {
            let (names, facts) = rest.split_once(", ")?;
            ids = super::names(names)?;
            facts
        }
    };
    for id in ids {
        d.unknowns.insert(
            id.into(),
            Unknown::Object(Object::Matrix {
                rows,
                columns,
                symmetric: sym.is_some(),
                domain: Domain::Named("real".into()),
            }),
        );
    }
    Some((d, facts))
}

fn extremal(s: &str) -> Option<Declaration> {
    let (goal, expr) = objective(s)?;
    let (op, tail) = split(expr, &[" of a ", " of an "])?;
    let (rows, columns, rest) = dimension(tail)?;
    let rest = prefix(
        rest,
        &[
            "matrix whose entries are all either ",
            "matrix with entries either ",
        ],
    )?;
    let (a, b) = rest.split_once(" or ")?;
    let (a, b) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
    if a == b {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        "A".into(),
        Unknown::Object(Object::Matrix {
            rows,
            columns,
            symmetric: false,
            domain: Domain::Values(vec![a, b]),
        }),
    );
    d.goal = goal(observe(&d, op)?);
    Some(d)
}

// An indexed list can be quantified by a pair of subscripts. Retain all
// entries and expand only a complete sum over the declared labels.
fn indexed(head: &str, query: &str) -> Option<Declaration> {
    let (list, s) = prefix(head, &["let "])?.split_once(" be ")?;
    let names = list.split(',').map(str::trim).collect::<Vec<_>>();
    let prefix_ = label(names.first()?.split_once('_')?.0)?;
    if !(2..=16).contains(&names.len())
        || names
            .iter()
            .enumerate()
            .any(|(i, name)| *name != format!("{prefix_}_{}", i + 1))
    {
        return None;
    }
    let s = prefix(s, &["real "])?;
    let symmetric = prefix(s, &["symmetric "]);
    let (rows, columns, rest) = dimension(symmetric.unwrap_or(s))?;
    let size = number(prefix(
        rest,
        &[
            "matrices with sum of their squared Frobenius norms equal to ",
            "matrices with total squared Frobenius norm ",
        ],
    )?)?;
    let (which, expr) = objective(query)?;
    let (filter, body) = prefix(expr, &["the sum over ", "sum over "])?
        .split_once(" of the squared Frobenius norms of ")?;
    let (i, j) = filter.split_once('<')?;
    let (i, j) = (label(i)?, label(j)?);
    if i == j {
        return None;
    }
    let left = format!("{prefix_}_{i}");
    let right = format!("{prefix_}_{j}");
    let mut definition = scalars(&[], "real", false);
    let mut squares = Vec::new();
    let mut terms = Vec::new();
    for (offset, &x) in names.iter().enumerate() {
        definition.unknowns.insert(
            x.into(),
            Unknown::Object(Object::Matrix {
                rows,
                columns,
                domain: Domain::Named("real".into()),
                symmetric: symmetric.is_some(),
            }),
        );
        squares.push(format!("frobenius2({x})"));
        for &y in &names[offset + 1..] {
            let mut word = String::new();
            for symbol in body.split_whitespace() {
                match symbol {
                    "+" | "-" if !word.is_empty() && !word.ends_with(['+', '-']) => {
                        word.push_str(symbol)
                    }
                    _ => {
                        if !word.is_empty() && !word.ends_with(['+', '-']) {
                            word.push('*')
                        }
                        word.push_str(if symbol == left {
                            x
                        } else if symbol == right {
                            y
                        } else {
                            return None;
                        });
                    }
                }
            }
            if word.is_empty() || word.ends_with(['+', '-']) {
                return None;
            }
            terms.push(format!("frobenius2({word})"));
        }
    }
    definition
        .constraints
        .push(Constraint::Formula(format!("{}={size}", squares.join("+"))));
    definition.goal = which(terms.join("+"));
    Some(definition)
}

fn bounded(s: &str) -> Option<Declaration> {
    let (n, m, body) = dimension(prefix(s, &["Consider the "])?)?;
    let (cells, rest) = body
        .strip_prefix("integer matrices ")?
        .split_once(" with entries from ")?;
    let (bounds, rest) = rest.split_once(" inclusive. Among those with ")?;
    let (lo, hi) = bounds.split_once(" through ")?;
    let (lo, hi) = (lo.parse::<i32>().ok()?, hi.parse::<i32>().ok()?);
    if lo > hi || n != m {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    array(&mut d, &format!("A={cells}"))?;
    let Given::Matrix { entries } = &d.given["A"] else {
        return None;
    };
    if entries.len() != n || entries.iter().any(|row| row.len() != m) || d.unknowns.len() != n * m {
        return None;
    }
    for x in d.unknowns.values_mut() {
        *x = Unknown::Scalar(Domain::Named(format!("{lo}..{hi}")))
    }
    let (facts, ask) = rest.split_once(", how many have ")?;
    let test = |s: &str| -> Option<String> {
        match s {
            "positive determinant" => return Some("det(A)>0".into()),
            "coprime trace and absolute determinant" => {
                return Some("gcd(trace(A),abs(det(A)))=1".into())
            }
            _ => {}
        }
        let (op, rest) = if let Some(r) = s.strip_prefix("trace ") {
            ("trace", r)
        } else if let Some(r) = s.strip_prefix("determinant ") {
            ("det", r)
        } else {
            let (k, r) = s
                .strip_prefix("sum of squares of all ")?
                .split_once(" entries ")?;
            if number(k)? != n * m {
                return None;
            }
            ("frobenius2", r)
        };
        let (op2, value) = if let Some(v) = rest.strip_prefix("at least ") {
            (">=", v)
        } else {
            ("<=", rest.strip_prefix("at most ")?)
        };
        Some(format!("{op}(A){op2}{}", value.parse::<i32>().ok()?))
    };
    for fact in facts.replace(", and ", ", ").split(", ").chain([ask]) {
        d.constraints.push(Constraint::Formula(test(fact)?));
    }
    Some(d)
}

fn stochastic(s: &str) -> Option<Declaration> {
    let (n, m, s) = dimension(prefix(s, &["among nonnegative real "])?)?;
    let (a, s) = s
        .strip_prefix("matrices ")?
        .split_once(" in which every row and column sums to ")?;
    let id = label(a)?;
    if n != m || n > 6 || matches!(id, "i" | "j" | "p") {
        return None;
    }
    let (total, query) = s.split_once(", ")?;
    let total = number(total)?;
    let (goal, expr) = objective(query)?;
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Matrix {
            rows: n,
            columns: n,
            domain: Domain::Named("nonnegative".into()),
            symmetric: false,
        }),
    );
    for indices in ["i,j", "j,i"] {
        d.constraints.push(Constraint::Each {
            forall: Names::from([("i".into(), format!("1..{n}"))]),
            filter: None,
            require: format!("sum(j in 1..{n}:{id}({indices}))={total}"),
        });
    }
    let expansion = format!(
        "sum over permutations p of {{1,...,{n}}} of the product over i=1,...,{n} of {id}_(i,p(i))"
    );
    d.goal = goal(if expr == expansion {
        format!("permanent({id})")
    } else {
        observe(&d, expr)?
    });
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if s.contains(" algebra ") {
        return actions::infer(s);
    }
    if !s.contains("matri") && !s.contains(" array ") {
        return None;
    }
    if let Some(d) = stochastic(s)
        .or_else(|| bounded(s))
        .or_else(|| extremal(s))
        .or_else(|| relations::infer(s))
    {
        return Some(d);
    }
    let (head, q) = split(s, &[". ", ", what is ", ", find ", ", determine "])?;
    let q = if s[head.len()..].starts_with(',') {
        s[head.len() + 2..].trim()
    } else {
        q
    };
    if let Some(d) = indexed(head, q) {
        return Some(d);
    }
    let (mut d, clause) = header(head)?;
    let question = if let Some(body) = q.strip_suffix(", where I is the identity") {
        if d.unknowns.len() != 1 || d.unknowns.contains_key("I") || d.given.contains_key("I") {
            return None;
        }
        let n = match d.unknowns.values().next()? {
            Unknown::Object(Object::Matrix { rows, columns, .. }) if rows == columns => *rows,
            _ => return None,
        };
        let entries = (0..n)
            .map(|i| (0..n).map(|j| Entry::Integer(i64::from(i == j))).collect())
            .collect();
        d.given.insert("I".into(), Given::Matrix { entries });
        body
    } else {
        q
    };
    facts(&mut d, clause)?;
    let (goal, expr) = objective(question)?;
    d.goal = goal(observe(&d, expr)?);
    Some(d)
}
