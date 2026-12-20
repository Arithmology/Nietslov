//! Convert local observations into whole polynomial conditions. No basis
//! coefficients, stationary points, or trial solutions enter the declaration.
use super::*;
use crate::Rational as Q;

fn bound(s: &str) -> Option<u8> {
    let n = number(optional(s.trim(), &["at most ", "<="]))?;
    (n <= 12).then_some(n as u8)
}

pub(super) fn family(ids: &[&str], n: u8) -> Declaration {
    let mut d = scalars(ids, "real", false);
    for p in d.unknowns.values_mut() {
        *p = Unknown::Object(Object::Polynomial {
            field: Field::Real,
            degree: None,
            max_degree: Some(n),
        });
    }
    d
}

fn interval(s: &str) -> Option<(Q, Q)> {
    let (a, b) = s
        .trim()
        .strip_prefix('[')?
        .strip_suffix(']')?
        .split_once(',')?;
    let (a, b) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (a < b).then_some((a, b))
}

fn range(s: &str) -> Option<(usize, usize)> {
    let (a, b) = split(s, &[" through ", " to "])?;
    let (a, b) = (number(a)?, number(b)?);
    (a <= b && b <= 128).then_some((a, b))
}

pub(super) fn coefficients(d: &mut Declaration, a: usize, b: usize, body: String) {
    d.constraints.push(Constraint::Each {
        forall: [("order".into(), format!("{a}..{b}"))].into(),
        filter: None,
        require: body,
    });
}

fn integral(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["evaluate ", "calculate ", "compute ", "find "])?;
    let s = optional(s, &["exactly "]);
    let s = prefix(
        s,
        &[
            "the definite integral from ",
            "the integral from ",
            "integral from ",
        ],
    )?;
    let (a, s) = s.split_once(" to ")?;
    let (b, s) = s.split_once(" of ")?;
    let (a, b) = (a.trim().parse::<Q>().ok()?, b.trim().parse::<Q>().ok()?);
    let (body, var) = s.rsplit_once(" d")?;
    let x = identifier(var)?;
    let expr = formula(&scalars(&[x], "real", false), &body.replace(" (", "*("))?;
    let mut d = scalars(&[], "real", false);
    d.goal = Goal::Evaluate(format!("integral({expr},{x},{a},{b})"));
    Some(d)
}

// Expand a given polynomial at its declared argument only. All other
// names, including the unknown factors, retain their original meaning.
fn vanishing(s: &str) -> Option<Declaration> {
    let (def, s) = prefix(s, &["let ", "define "])?.split_once(". ")?;
    let (lhs, rhs) = def.split_once('=')?;
    let (id, x) = lhs.trim().strip_suffix(')')?.split_once('(')?;
    let (id, x) = (identifier(id)?, identifier(x)?);
    let value = formula(&scalars(&[x], "real", false), rhs)?;
    let s = prefix(s, &["real polynomials "])?;
    let (vars, s) = split(s, &[" have degrees at most ", " have degree at most "])?;
    let (n, s) = s.split_once(", ")?;
    let mut d = family(&names(vars)?, bound(n)?);
    if id == x || d.unknowns.contains_key(x) || d.unknowns.contains_key(id) {
        return None;
    }
    let (facts, s) = s.split_once(", and all coefficients of degrees ")?;
    conditions(&mut d, facts)?;
    let (orders, s) = s.split_once(" in ")?;
    let (a, b) = range(orders)?;
    let (expr, ask) = s.split_once(" vanish. ")?;
    let mut scope = d.clone();
    scope.unknowns.extend(scalars(&[x], "real", false).unknowns);
    scope.given.insert(
        id.into(),
        Given::Map {
            parameter: x.into(),
            formula: value.clone(),
        },
    );
    let expr = formula(&scope, expr)?.replace(lhs.trim(), &format!("({value})"));
    if expr.contains(id) {
        return None;
    }
    coefficients(&mut d, a, b, format!("coefficient({expr},{x},order)=0"));
    conclusion(&mut d, ask)?;
    Some(d)
}

fn identity(s: &str) -> Option<Declaration> {
    let (count, s) = s.split_once(" real polynomials ")?;
    let (vars, s) = s.split_once(" of degree ")?;
    let ids = names(vars)?;
    if number(count)? != ids.len() {
        return None;
    }
    let (degree, s) = s.split_once(" satisfy ")?;
    let n = bound(prefix(degree, &["at most ", "<="])?)?;
    let (eq, ask) = s.split_once(" identically. ")?;
    let (lhs, rhs) = eq.split_once('=')?;
    let x = identifier(lhs.split_once('(')?.1.split_once(')')?.0)?;
    let mut d = family(&ids, n);
    if d.unknowns.contains_key(x) {
        return None;
    }
    let mut terms = vec![];
    for term in goal::parts(lhs, '+').ok()? {
        let id = term.trim().strip_suffix(&format!("({x})^2"))?;
        if !d.unknowns.contains_key(id) {
            return None;
        }
        terms.push(format!("coefficient({term},{x},order)"));
    }
    let rhs = formula(&scalars(&[x], "real", false), rhs)?;
    let (terms_rhs, _) = goal::polynomial_terms(&rhs, &[x.into()]).ok()?;
    let top = terms_rhs
        .iter()
        .map(|(m, _)| m[0])
        .max()
        .unwrap_or(0)
        .max(2 * n as usize);
    if top > 128 {
        return None;
    }
    coefficients(
        &mut d,
        0,
        top,
        format!("{}=coefficient({rhs},{x},order)", terms.join("+")),
    );
    optimize(&mut d, ask)?;
    Some(d)
}

fn optimize(d: &mut Declaration, s: &str) -> Option<()> {
    d.goal = if let Some(s) = prefix(s, &["maximize "]) {
        Goal::Maximum(formula(d, s)?)
    } else if let Some(s) = prefix(s, &["minimize "]) {
        Goal::Minimum(formula(d, s)?)
    } else {
        return conclusion(d, s);
    };
    Some(())
}

fn approximation(s: &str) -> Option<Declaration> {
    let (target, s) = prefix(s, &["approximate "])?.split_once(" on ")?;
    let (ab, s) = s.split_once(" by a real polynomial ")?;
    let (a, b) = interval(ab)?;
    let (id, s) = s.split_once(" of degree ")?;
    let (n, s) = s.split_once(" with ")?;
    let n = bound(prefix(n, &["at most ", "<="])?)?;
    let mut d = family(&[identifier(id)?], n);
    let (facts, s) = s.split_once(" and integral ")?;
    conditions(&mut d, facts)?;
    let (value, ask) = s.split_once(". ")?;
    let value = value.parse::<Q>().ok()?;
    let (goal, expr) = objective(ask)?;
    let residual = expr.strip_prefix("integral of ")?;
    let (x, power) = target.split_once('^')?;
    let x = identifier(x)?;
    if x == id
        || !(1..=32).contains(&power.parse::<usize>().ok()?)
        || (residual != format!("({id}-{target})^2") && residual != format!("({target}-{id})^2"))
    {
        return None;
    }
    d.constraints.push(Constraint::Formula(format!(
        "integral({id}({x}),{x},{a},{b})={value}"
    )));
    d.goal = goal(format!("integral(({id}({x})-({target}))^2,{x},{a},{b})"));
    Some(d)
}

fn orthogonal(s: &str) -> Option<Declaration> {
    let (ab, s) = prefix(s, &["on "])?.split_once(" a real polynomial ")?;
    let (a, b) = interval(ab)?;
    let (id, s) = s.split_once(" of degree ")?;
    let (degree, s) = s.split_once(" has integral of ")?;
    let n = bound(prefix(degree, &["at most ", "<="])?)?;
    let mut d = family(&[identifier(id)?], n);
    let (norm, s) = s.split_once(" equal to ")?;
    if norm != format!("{id}^2") {
        return None;
    }
    let (value, s) = s.split_once(". The integrals of ")?;
    let value = number(value)?;
    let (product, s) = s.split_once(" vanish for ")?;
    let (idx, s) = s.split_once(" from ")?;
    let (orders, ask) = s.split_once(". ")?;
    let (lo, hi) = range(orders)?;
    let (x, j) = product.split_once('^')?;
    let x = identifier(x)?;
    if id == x || j != format!("{}{id}", identifier(idx)?) || idx == x || idx == id {
        return None;
    }
    d.constraints.push(Constraint::Formula(format!(
        "integral({id}({x})^2,{x},{a},{b})={value}"
    )));
    for k in lo..=hi {
        let w = if k == 0 {
            String::new()
        } else {
            format!("{x}^{k}*")
        };
        d.constraints.push(Constraint::Formula(format!(
            "integral({w}{id}({x}),{x},{a},{b})=0"
        )));
    }
    let body =
        prefix(ask, &["minimize the integral of "])?.strip_suffix(" on the same interval")?;
    let mut scope = d.clone();
    scope.unknowns.extend(scalars(&[x], "real", false).unknowns);
    let derivative = format!("{id}'");
    let explicit = format!("{id}'({x})");
    let body = if body.contains(&format!("{derivative}(")) {
        body.to_owned()
    } else {
        body.replace(&derivative, &explicit)
    };
    let expr = formula(&scope, &body)?;
    d.goal = Goal::Minimum(format!("integral({expr},{x},{a},{b})"));
    Some(d)
}

// A clamped C² spline interpolates both ends of each piece. Only the
// first and second derivatives need additional matching equations.
fn spline(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &[
            "a twice continuously differentiable cubic spline on ",
            "a C^2 cubic spline on ",
        ],
    )?;
    let (outer, s) = s.split_once(" consists of polynomials of degree at most ")?;
    let (n, s) = s.split_once(" on ")?;
    if number(n)? != 3 {
        return None;
    }
    let (pieces, s) = s.split_once(". It interpolates ")?;
    let (data, s) = s.split_once(" and has slopes ")?;
    let (slopes, ask) = s.split_once(" at the two endpoints. ")?;
    let (left, right) = slopes.split_once(" and ")?;
    let (a, b) = interval(outer)?;
    let (left, right) = (left.parse::<Q>().ok()?, right.parse::<Q>().ok()?);
    let bounds = prefix(
        ask,
        &[
            "find the integral of the square of its second derivative from ",
            "compute the integral of its squared second derivative from ",
        ],
    )?;
    let (lo, hi) = bounds.split_once(" to ")?;
    if lo.parse::<Q>().ok()? != a || hi.parse::<Q>().ok()? != b {
        return None;
    }
    let pts = coordinates::points(data, 2)?
        .into_iter()
        .map(|p| {
            let (x, y) = p[1..p.len() - 1].split_once(',')?;
            Some((x.parse::<Q>().ok()?, y.to_string()))
        })
        .collect::<Option<Vec<_>>>()?;
    let pieces = pieces
        .replace(", and ", ",")
        .replace(" and ", ",")
        .replace("],", "]|");
    let parts = pieces
        .split('|')
        .map(interval)
        .collect::<Option<Vec<_>>>()?;
    if parts.len() + 1 != pts.len()
        || parts.is_empty()
        || parts.len() > 4
        || pts.first()?.0 != a
        || pts.last()?.0 != b
    {
        return None;
    }
    let labels = (0..parts.len())
        .map(|i| format!("piece{i}"))
        .collect::<Vec<_>>();
    let mut d = family(&labels.iter().map(String::as_str).collect::<Vec<_>>(), 3);
    let mut integrals = vec![];
    let mut add = |s| d.constraints.push(Constraint::Formula(s));
    for (i, (lo, hi)) in parts.into_iter().enumerate() {
        if pts[i].0 != lo || pts[i + 1].0 != hi {
            return None;
        }
        let p = &labels[i];
        add(format!("{p}({lo})={}", pts[i].1));
        add(format!("{p}({hi})={}", pts[i + 1].1));
        if i > 0 {
            let prev = &labels[i - 1];
            for op in ["'", "''"] {
                add(format!("{prev}{op}({lo})={p}{op}({lo})"));
            }
        }
        integrals.push(format!("integral({p}''(x)^2,x,{lo},{hi})"));
    }
    add(format!("{}'({a})={left}", labels.first()?));
    add(format!("{}'({b})={right}", labels.last()?));
    d.goal = Goal::Find(integrals.join("+"));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    integral(s)
        .or_else(|| vanishing(s))
        .or_else(|| identity(s))
        .or_else(|| approximation(s))
        .or_else(|| orthogonal(s))
        .or_else(|| spline(s))
}
