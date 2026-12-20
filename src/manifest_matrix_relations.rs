//! Infer complete matrices, their shapes and the equations they satisfy.
use super::*;

fn unknown(d: &mut Declaration, id: &str, rows: usize, columns: usize) -> Option<()> {
    let id = label(id)?;
    if d.given.contains_key(id) || d.unknowns.contains_key(id) {
        return None;
    }
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Matrix {
            rows,
            columns,
            domain: Domain::Named("real".into()),
            symmetric: false,
        }),
    );
    Some(())
}

fn rows(d: &mut Declaration, id: &str, s: &str) -> Option<(usize, usize)> {
    let entries = goal::parts(s, ',')
        .ok()?
        .into_iter()
        .map(|p| {
            Some(format!(
                "[{}]",
                p.trim().strip_prefix('(')?.strip_suffix(')')?
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    array(d, &format!("{id}=[{}]", entries.join(",")))?;
    let Given::Matrix { entries } = d.given.get(id)? else {
        return None;
    };
    let width = entries.first()?.len();
    entries
        .iter()
        .all(|r| r.len() == width)
        .then_some((entries.len(), width))
}

fn minors(s: &str) -> Option<Declaration> {
    let (m, n, s) = dimension(prefix(s, &["a real ", "the real "])?)?;
    let s = prefix(s, &["array has rows ", "matrix has rows "])?;
    let (data, s) = s.split_once(". Every ")?;
    let (k, l, s) = dimension(s)?;
    if k != l || k > m.min(n) {
        return None;
    }
    let ask = prefix(s, &["minor vanishes. ", "minor is zero. "])?;
    let id = ('A'..='Z').find(|x| !data.contains(*x))?.to_string();
    let mut d = scalars(&[], "real", false);
    if rows(&mut d, &id, data)? != (m, n) {
        return None;
    }
    d.constraints
        .push(Constraint::Formula(format!("minors_zero({id},{k})")));
    conclusion(&mut d, ask)?;
    Some(d)
}

fn distance(s: &str) -> Option<Declaration> {
    let (target, s) = prefix(s, &["let "])?.split_once(" have rows ")?;
    let (data, s) = s.split_once(". For real matrices ")?;
    let mut d = scalars(&[], "real", false);
    rows(&mut d, label(target)?, data)?;
    if !d.unknowns.is_empty() {
        return None;
    }
    let (vars, ask) = s.split_once(", ")?;
    for var in vars.split(" and ") {
        let (id, sz) = var.split_once(" of size ")?;
        let sz = format!("{sz} matrix");
        let (m, n, tail) = dimension(&sz)?;
        if tail != "matrix" {
            return None;
        }
        unknown(&mut d, id, m, n)?;
    }
    let (goal, expr) = objective(ask)?;
    let (lhs, rhs) = expr
        .strip_prefix("squared Frobenius distance from ")?
        .split_once(" to ")?;
    if rhs != target {
        return None;
    }
    let prod = formula(&d, lhs)?;
    d.goal = goal(format!("frobenius2(({prod})-{target})"));
    Some(d)
}

fn traceless(s: &str) -> Option<Declaration> {
    let (fixed, s) = s.split_once(". Real ")?;
    let (id, entries) = fixed.split_once("=diag(")?;
    let xs = entries
        .strip_suffix(')')?
        .split(',')
        .map(|x| x.trim().parse::<i64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let (m, n, s) = dimension(s)?;
    if m != n || m != xs.len() {
        return None;
    }
    let (vars, body) = s
        .strip_prefix("matrices ")?
        .split_once(" are traceless and satisfy ")?;
    let (data, ask) = body.split_once(". ")?;
    let mut d = scalars(&[], "real", false);
    let entries = xs
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            (0..m)
                .map(|j| Entry::Integer(if i == j { x } else { 0 }))
                .collect()
        })
        .collect();
    d.given.insert(label(id)?.into(), Given::Matrix { entries });
    for id in names(vars)? {
        unknown(&mut d, id, m, n)?;
        d.constraints
            .push(Constraint::Formula(format!("trace({id})=0")));
    }
    facts(&mut d, data)?;
    let (goal, expr) = objective(ask)?;
    d.goal = if let Some(expr) = expr.strip_prefix("complete set of values of ") {
        Goal::Image(observe(&d, expr)?)
    } else {
        goal(observe(&d, expr)?)
    };
    Some(d)
}

// Spaced factors in a matrix word retain their written order.
fn word(d: &Declaration, s: &str) -> Option<String> {
    formula(d, &s.split_whitespace().collect::<Vec<_>>().join("*"))
}
fn relation(s: &str) -> Option<Declaration> {
    let (fixed, s) = prefix(s, &["let "])?.split_once(" and let ")?;
    let (id, s) = s.split_once(" be a real ")?;
    let (m, n, s) = dimension(s)?;
    let s = s.strip_prefix("matrix of determinant ")?;
    let (det, s) = s.split_once(" with nonzero ")?;
    let det = det.parse::<i64>().ok()?;
    let (corner, s) = s.split_once(" entry. Suppose ")?;
    let (eq, ask) = s.split_once(". ")?;
    let (a, b) = eq.split_once('=')?;
    if m != n {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    array(&mut d, fixed)?;
    if !d.unknowns.is_empty() {
        return None;
    }
    unknown(&mut d, id, m, n)?;
    let (r, c) = match corner {
        "upper-left" => (1, 1),
        "upper-right" => (1, n),
        "lower-left" => (m, 1),
        "lower-right" => (m, n),
        _ => return None,
    };
    d.constraints
        .push(Constraint::Formula(format!("{id}({r},{c})!=0")));
    d.constraints
        .push(Constraint::Formula(format!("det({id})={det}")));
    d.constraints.push(Constraint::Formula(format!(
        "matrix_equal({},{})",
        word(&d, a)?,
        word(&d, b)?
    )));
    let (goal, q) = objective(ask)?;
    let (op, expr) = operation(q)?;
    let expr = word(&d, expr.trim().strip_prefix('(')?.strip_suffix(')')?)?;
    d.goal = goal(format!("{op}({expr})"));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    minors(s)
        .or_else(|| distance(s))
        .or_else(|| traceless(s))
        .or_else(|| relation(s))
}
