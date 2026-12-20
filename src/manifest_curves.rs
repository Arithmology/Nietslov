//! Preserve the roles of the parameter, coordinates and unknowns. Read
//! directional derivatives as the linear term along the indicated line.
use super::*;
#[path = "manifest_branch.rs"]
mod branch;

fn formal(s: &str) -> Option<(&str, &str)> {
    let (id, t) = s.trim().strip_suffix(')')?.split_once('(')?;
    Some((identifier(id)?, identifier(t)?))
}

fn polynomial(s: &str, x: &str) -> Option<String> {
    let s = formula(&scalars(&[x], "real", false), s)?;
    goal::polynomial_terms(&s, &[x.into()]).ok()?;
    Some(s)
}

fn orbit(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["for the map ", "for the function "])?;
    let (def, s) = s.split_once(", take a real orbit of exact period ")?;
    let (head, expr) = def.split_once('=')?;
    let (f, x) = formal(head)?;
    let expr = polynomial(expr, x)?;
    let (n, s) = s.split_once(". Write ")?;
    let n = number(n)?;
    let (vars, s) = s.split_once(" for its ")?;
    let ids = names(vars)?;
    let (count, ask) = s.split_once(" consecutive points. ")?;
    if n != ids.len() || number(count)? != n || !(2..=8).contains(&n) || ids.contains(&f) || f == x
    {
        return None;
    }
    let mut d = scalars(&ids, "real", false);
    for (i, &id) in ids.iter().enumerate() {
        let next = ids[(i + 1) % n];
        d.constraints.push(Constraint::Formula(format!(
            "{next}={}",
            expr.replace(x, id)
        )));
        // The least period of a returning point divides n.
        if i != 0 && n % i == 0 {
            d.constraints
                .push(Constraint::Formula(format!("{}!={id}", ids[0])))
        }
    }
    conclusion(&mut d, ask)?;
    Some(d)
}

fn crossing(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["the planar curve ", "the plane curve "])?;
    let (def, s) = s.split_once(" meets itself at two distinct real parameters ")?;
    let (head, point) = def.split_once('=')?;
    let (id, t) = formal(head)?;
    let (x, y) = point
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')?
        .split_once(',')?;
    let (x, y) = (polynomial(x, t)?, polynomial(y, t)?);
    let (vars, ask) = s.split_once(". ")?;
    let [u, v] = names(vars)?.try_into().ok()?;
    if [u, v].contains(&t) || [t, u, v].contains(&id) {
        return None;
    }
    let ask = prefix(ask, &["find ", "determine ", "compute "])?
        .strip_prefix("the square of the determinant of its two velocity vectors ")?;
    if ask.replace(' ', "") != format!("{id}'({u}),{id}'({v})") {
        return None;
    }
    let mut d = scalars(&[u, v], "real", false);
    d.constraints.push(Constraint::Formula(format!("{u}!={v}")));
    for q in [&x, &y] {
        d.constraints.push(Constraint::Formula(format!(
            "{}={}",
            q.replace(t, u),
            q.replace(t, v)
        )));
    }
    let velocity =
        |q: &str, a: &str| format!("coefficient({},{t},1)", q.replace(t, &format!("({a}+{t})")));
    d.goal = Goal::Find(format!(
        "({}*{}-{}*{})^2",
        velocity(&x, u),
        velocity(&y, v),
        velocity(&x, v),
        velocity(&y, u)
    ));
    Some(d)
}

fn conic(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["the conic ", "a conic "])?;
    let (eq, s) = s.split_once(" passes through ")?;
    let (head, body) = eq.strip_suffix("=0")?.split_once('=')?;
    let (id, vars) = head.strip_suffix(')')?.split_once('(')?;
    let [x, y] = names(vars)?.try_into().ok()?;
    let (points, s) = s.split_once(". Its tangents at the first and last points meet at ")?;
    let points = coordinates::points(points.strip_prefix('[')?.strip_suffix(']')?, 2)?;
    let (point, ask) = s.split_once(". ")?;
    let [u, v] = names(point.strip_prefix('(')?.strip_suffix(')')?)?
        .try_into()
        .ok()?;
    let roles = [x, y, u, v, identifier(id)?];
    if roles
        .iter()
        .enumerate()
        .any(|(i, a)| roles[..i].contains(a))
        || points.len() < 2
    {
        return None;
    }
    let mut ids = vec![x, y];
    for (i, c) in body.char_indices().filter(|(_, c)| c.is_ascii_alphabetic()) {
        let a = &body[i..i + c.len_utf8()];
        if roles[2..].contains(&a) {
            return None;
        }
        if !ids.contains(&a) {
            ids.push(a)
        }
    }
    let body = formula(&scalars(&ids, "real", false), body)?;
    let (terms, _) = goal::polynomial_terms(
        &body,
        &ids.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
    )
    .ok()?;
    if terms.iter().map(|(m, _)| m[0] + m[1]).max() != Some(2) {
        return None;
    }
    let mut d = scalars(&ids[2..], "real", false);
    d.unknowns.extend(scalars(&[u, v], "real", false).unknowns);
    let h =
        ('a'..='z').find(|c| !body.contains(*c) && !point.contains(*c) && !vars.contains(*c))?;
    let eval = |a: &str, b: &str| {
        body.replace(x, &format!("({a})"))
            .replace(y, &format!("({b})"))
    };
    let mut normals = vec![];
    for (i, p) in points.iter().enumerate() {
        let (a, b) = p[1..p.len() - 1].split_once(',')?;
        d.constraints
            .push(Constraint::Formula(format!("{}=0", eval(a, b))));
        if i == 0 || i + 1 == points.len() {
            let derivative = |dx: &str, dy: &str| {
                format!(
                    "coefficient({},{h},1)",
                    eval(&format!("{a}+{h}*({dx})"), &format!("{b}+{h}*({dy})"))
                )
            };
            let tangent = derivative(&format!("{u}-({a})"), &format!("{v}-({b})"));
            d.constraints
                .push(Constraint::Formula(format!("{tangent}=0")));
            normals.push((derivative("1", "0"), derivative("0", "1")));
        }
    }
    // A unique intersection requires two independent normals.
    let [(a, b), (c, e)] = normals.try_into().ok()?;
    d.constraints
        .push(Constraint::Formula(format!("{a}*{e}-{b}*{c}!=0")));
    conclusion(&mut d, ask)?;
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    orbit(s)
        .or_else(|| conic(s))
        .or_else(|| crossing(s))
        .or_else(|| branch::infer(s))
}
