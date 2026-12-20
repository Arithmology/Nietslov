//! Observations in rows share an argument. Preserve its pairing with every
//! column, including repeated arguments and weights, in the declaration.
use super::*;

fn numbers(s: &str) -> Option<Vec<i64>> {
    s.split(',').map(|x| x.trim().parse().ok()).collect()
}

fn pairs(s: &str) -> Option<Vec<Vec<i64>>> {
    let s = if let Some(s) = s.strip_prefix('[') {
        s.strip_suffix(']')?
    } else {
        s
    };
    coordinates::points(s, 2)?
        .into_iter()
        .map(|p| numbers(&p[1..p.len() - 1]))
        .collect()
}

fn table(d: &mut Declaration, rows: Vec<Vec<i64>>) -> Option<String> {
    if rows.is_empty() || rows.len() > 64 || rows.iter().any(|r| r.len() != rows[0].len()) {
        return None;
    }
    let id = ["D", "data", "rows"]
        .into_iter()
        .find(|&x| !d.unknowns.contains_key(x))?;
    let entries = rows
        .into_iter()
        .map(|row| row.into_iter().map(Entry::Integer).collect())
        .collect();
    d.given.insert(id.into(), Given::Matrix { entries });
    Some(id.to_string())
}

fn polys(ids: &[&str], n: u8, exact: bool) -> Option<Declaration> {
    if n > 7 {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    for &id in ids {
        let p = Object::Polynomial {
            field: Field::Real,
            degree: exact.then_some(n),
            max_degree: (!exact).then_some(n),
        };
        if d.unknowns.insert(id.into(), Unknown::Object(p)).is_some() {
            return None;
        }
    }
    Some(d)
}

fn degree(kind: &str) -> Option<u8> {
    match kind {
        "linear" => Some(1),
        "quadratic" => Some(2),
        "cubic" => Some(3),
        _ => None,
    }
}

// Read a full polynomial in the given parameter. There must be exactly
// one independent coefficient per power and no additional terms.
fn family(rhs: &str, x: &str, n: u8) -> Option<String> {
    let mut coeffs = vec![None; n as usize + 1];
    let mut seen = Vec::new();
    for term in rhs.split('+') {
        let term = term.trim();
        let c = identifier(term.get(..1)?)?;
        if c == x || seen.contains(&c) {
            return None;
        }
        seen.push(c);
        let k = if term.len() == 1 {
            0
        } else {
            let rest = optional(&term[1..], &["*"]).strip_prefix(x)?;
            if rest.is_empty() {
                1
            } else {
                rest.strip_prefix('^')?
                    .parse::<usize>()
                    .ok()
                    .filter(|&k| k > 0)?
            }
        };
        if coeffs.get_mut(k)?.replace(c).is_some() {
            return None;
        }
    }
    if seen.len() != coeffs.len() {
        return None;
    }
    Some(coeffs[n as usize]?.into())
}

fn fit(s: &str) -> Option<Declaration> {
    let (kind, rest) = prefix(s, &["Fit a real "])?.split_once(' ')?;
    let n = degree(kind)?;
    let (eq, rest) = rest.split_once(" to the points ")?;
    let (y, rhs) = eq.split_once('=')?;
    if y != "y" || rhs.contains(y) {
        return None;
    }
    family(rhs, "x", n)?;
    let (setup, rest) = rest.split_once(". ")?;
    let (points, weights) = setup.split_once(" using weights ")?;
    let mut rows = pairs(points)?;
    let weights = numbers(weights.strip_suffix(" respectively")?)?;
    if rows.len() != weights.len() || weights.iter().any(|&v| v <= 0) {
        return None;
    }
    for (row, w) in rows.iter_mut().zip(weights) {
        row.push(w)
    }
    let mut d = polys(&["p"], n, true)?;
    let range = rows.len();
    let data = table(&mut d, rows)?;
    let ask = if let Some(r) = prefix(rest, &["The curve must also pass through "]) {
        let (p, ask) = r.split_once(". ")?;
        for row in pairs(p)? {
            d.constraints
                .push(Constraint::Formula(format!("p({})={}", row[0], row[1])))
        }
        ask
    } else {
        rest
    };
    if !ask.eq_ignore_ascii_case("Find the minimum weighted sum of squared vertical errors") {
        return None;
    }
    d.goal = Goal::Minimum(format!(
        "sum(row in 1..{range}: {data}(row,3)*(p({data}(row,1))-{data}(row,2))^2)"
    ));
    Some(d)
}

fn uniform(s: &str) -> Option<Declaration> {
    let (model, rest) =
        prefix(s, &["Over all real "])?.split_once("polynomials of degree at most ")?;
    let (n, points) = rest.split_once(", minimize the largest absolute vertical error on the ")?;
    let n = number(n)?.try_into().ok()?;
    if !model.is_empty() && degree(model.trim())? != n {
        return None;
    }
    let (k, pts) = points.split_once(" points ")?;
    let rows = pairs(pts.strip_suffix(". Give the optimal error").unwrap_or(pts))?;
    let size = rows.len();
    if number(k)? != size {
        return None;
    }
    let mut d = polys(&["p"], n, false)?;
    let data = table(&mut d, rows)?;
    d.goal = Goal::Minimum(format!(
        "max(row in 1..{size}: abs(p({data}(row,1))-{data}(row,2)))"
    ));
    Some(d)
}

fn observations(
    mut d: Declaration,
    x: &str,
    values: Vec<i64>,
    obs: Vec<(&str, Vec<i64>)>,
    ask: &str,
) -> Option<Declaration> {
    identifier(x)?;
    if d.unknowns.contains_key(x) {
        return None;
    }
    let n = values.len();
    let mut rows = values.into_iter().map(|v| vec![v]).collect::<Vec<_>>();
    d.unknowns
        .insert(x.into(), Unknown::Scalar(Domain::Named("integer".into())));
    let mut expressions = Vec::new();
    for (lhs, column) in obs {
        if column.len() != n || lhs.contains(['=', '<', '>', '!']) {
            return None;
        }
        expressions.push(formula(&d, lhs)?);
        for (row, v) in rows.iter_mut().zip(column) {
            row.push(v)
        }
    }
    d.unknowns.shift_remove(x);
    let data = table(&mut d, rows)?;
    for (j, expr) in expressions.into_iter().enumerate() {
        let lhs = expr.replace(x, &format!("{data}(row,1)"));
        d.constraints.push(Constraint::Each {
            forall: Names::from([("row".into(), format!("1..{n}"))]),
            filter: None,
            require: format!("{lhs}={data}(row,{})", j + 2),
        });
    }
    conclusion(&mut d, ask)?;
    Some(d)
}

fn simultaneous(s: &str) -> Option<Declaration> {
    let (ids, rest) =
        prefix(s, &["Polynomials ", "Real polynomials "])?.split_once(" have degree at most ")?;
    let (n, rest) = rest.split_once(". For ")?;
    let d = polys(&names(ids)?, number(n)?.try_into().ok()?, false)?;
    let (x, rest) = rest.split_once('=')?;
    let (values, rest) = rest.split_once(" in order, ")?;
    let (columns, ask) = rest.split_once(". ")?;
    let obs = columns
        .split(" and ")
        .map(|column| {
            let (expr, values) = column.split_once(" has values ")?;
            Some((expr, numbers(values)?))
        })
        .collect::<Option<_>>()?;
    observations(d, x, numbers(values)?, obs, ask)
}

fn iterate(s: &str) -> Option<Declaration> {
    let (kind, rest) = prefix(s, &["A real "])?.split_once(' ')?;
    let n = degree(kind)?;
    let (lhs, rest) = rest.split_once('=')?;
    let (id, x) = lhs.strip_suffix(')')?.split_once('(')?;
    identifier(id)?;
    identifier(x)?;
    let (rhs, rest) = rest.split_once(" with ")?;
    let (lead, rest) = rest.split_once(" nonzero has second iterate ")?;
    if lead != family(rhs, x, n)? || rhs.contains(id) {
        return None;
    }
    let (expr, rest) = rest.split_once(" taking the values ")?;
    if expr != format!("{id}({id}({x}))") {
        return None;
    }
    let (outputs, rest) = rest.split_once(" at ")?;
    let (values, ask) = rest.split_once(" respectively. ")?;
    let values = values.strip_prefix(x)?.strip_prefix('=')?;
    observations(
        polys(&[id], n, true)?,
        x,
        numbers(values)?,
        vec![(expr, numbers(outputs)?)],
        ask,
    )
}

#[path = "manifest_decisions.rs"]
mod decisions;

pub(super) fn infer(s: &str) -> Option<Declaration> {
    fit(s)
        .or_else(|| uniform(s))
        .or_else(|| simultaneous(s))
        .or_else(|| iterate(s))
        .or_else(|| decisions::infer(s))
}
