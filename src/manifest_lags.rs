//! Nonperiodic signals share the same lag products as coefficients of
//! P(z)P(1/z). A fixed endpoint in a difference is part of the row.
use super::*;

fn signal(s: &str) -> Option<Declaration> {
    let (tuple, s) =
        prefix(s, &["a real signal "])?.split_once(" has aperiodic autocorrelations ")?;
    let vars = names(tuple.strip_prefix('(')?.strip_suffix(')')?)?;
    let (data, s) = s.split_once(" at lags ")?;
    let (lags, s) = s.split_once(" respectively. ")?;
    let s=optional(s,&["The lag k autocorrelation is the sum of products of entries k positions apart, without wraparound. "]);
    let ys = values(data)?;
    let lags = list(lags).map(number).collect::<Option<Vec<_>>>()?;
    let mut d = scalars(&vars, "real", false);
    if lags.len() != ys.len() || !(2..=32).contains(&vars.len()) {
        return None;
    }
    for (lag, y) in lags.into_iter().zip(ys) {
        if lag >= vars.len() {
            return None;
        }
        d.constraints.push(Constraint::Formula(format!(
            "autocorrelation(({}),{lag})={y}",
            vars.join(",")
        )));
    }
    if let Some(expr) = prefix(s, &["find the complete set of possible values of "]) {
        d.goal = Goal::Image(formula(&d, expr)?);
    } else {
        conclusion(&mut d, s)?;
    }
    Some(d)
}

pub(super) fn laurent(s: &str) -> Option<Declaration> {
    let (lhs, s) = prefix(s, &["for a real coefficient polynomial "])?.split_once('=')?;
    let (p, z) = lhs.strip_suffix(')')?.split_once('(')?;
    if label(p)? == label(z)? {
        return None;
    }
    let (rhs, s) = s.split_once(" with sum of squared coefficients ")?;
    let (sum, ask) = s.split_once(", ")?;
    let sum = number(sum)?;
    let rhs = rhs.replace(['⋯', '…'], "...");
    let (initial, final_term) = rhs.split_once("+...+")?;
    let (constant, first) = initial.split_once('+')?;
    let x = label(constant.get(..1)?)?;
    if x == z || x == p {
        return None;
    }
    let digit = |c: char| -> Option<usize> {
        "₀₁₂₃₄₅₆₇₈₉".chars().position(|v| v == c)
    };
    let index = |t: &str| -> Option<usize> {
        let sub = t.strip_prefix(x)?;
        if let Some(n) = sub.strip_prefix('_') {
            return n.parse().ok();
        }
        let mut i = 0usize;
        for c in sub.chars() {
            i = i.checked_mul(10)?.checked_add(digit(c)?)?;
        }
        (!sub.is_empty()).then_some(i)
    };
    if index(constant)? != 0 || index(first.strip_suffix(z)?)? != 1 {
        return None;
    }
    let (last, power) = final_term.split_once(z)?;
    let n = index(last)?;
    if !(3..=31).contains(&n) || normalize(power)? != format!("^{n}") {
        return None;
    }
    let (goal, ask) = if let Some(rest) = prefix(ask, &["maximize "]) {
        (Goal::Maximum as Objective, rest)
    } else {
        (Goal::Minimum as Objective, prefix(ask, &["minimize "])?)
    };
    let (what, product) = prefix(ask, &["the square of the coefficient of "])?
        .split_once(" in the Laurent product ")?;
    if product != format!("{p}({z}){p}(1/{z})") {
        return None;
    }
    let term = normalize(what)?;
    let order = term.strip_prefix(z)?;
    let lag = if order.is_empty() {
        1
    } else {
        number(order.strip_prefix('^')?)?
    };
    if lag > n {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert(
        x.into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("0..{n}")),
            to: Domain::Named("real".into()),
            sampling: None,
        }),
    );
    let xs = (0..=n)
        .map(|j| format!("{x}({j})"))
        .collect::<Vec<_>>()
        .join(",");
    d.constraints
        .push(Constraint::Formula(format!("norm2(({xs}))={sum}")));
    d.goal = goal(format!("autocorrelation(({xs}),{lag})^2"));
    Some(d)
}

fn path(a: &str, xs: &[&str], b: &str) -> Option<Declaration> {
    let mut d = scalars(xs, "real", false);
    let mut row = vec![Entry::Integer(a.parse().ok()?)];
    row.extend(xs.iter().map(|&x| Entry::Symbol(x.into())));
    row.push(Entry::Integer(b.parse().ok()?));
    d.given
        .insert("path".into(), Given::Matrix { entries: vec![row] });
    Some(d)
}

fn energy(s: &str) -> Option<Declaration> {
    let (n, s) = s.split_once(" real displacements ")?;
    let (vars, s) = s.split_once(" lie between endpoints ")?;
    let vars = names(vars)?;
    if number(n)? != vars.len() {
        return None;
    }
    let (ends, s) = s.split_once(". Here only the endpoints are fixed, with no bounds on the ")?;
    let (a, b) = ends.split_once(" and ")?;
    let mut d = path(a, &vars, b)?;
    let (m, s) =
        s.split_once(" interior displacements. The successive springs have stiffnesses ")?;
    if number(m)? != vars.len() {
        return None;
    }
    let (weights, s) = s.split_once(
        " and energy equal to stiffness times the squared displacement difference. Impose ",
    )?;
    let row = list(weights)
        .map(|v| v.parse::<i64>().ok().filter(|w| *w > 0).map(Entry::Integer))
        .collect::<Option<Vec<_>>>()?;
    let n = row.len();
    if n != vars.len() + 1 {
        return None;
    }
    d.given
        .insert("stiffness".into(), Given::Matrix { entries: vec![row] });
    let (relations, q) = s.split_once(". ")?;
    conditions(&mut d, relations)?;
    let (goal, what) = objective(q)?;
    if what != "total energy" {
        return None;
    }
    d.goal = goal(format!(
        "sum(i in 1..{n}: stiffness(1,i)*(path(1,i+1)-path(1,i))^2)"
    ));
    Some(d)
}

fn curvature(s: &str) -> Option<Declaration> {
    let (row, s) = prefix(s, &["a position sequence is ("])?
        .split_once("), with real interior entries. The sum of the ")?;
    let (a, row) = row.split_once(',')?;
    let (vars, b) = row.rsplit_once(',')?;
    let vars = names(vars)?;
    let mut d = path(a.trim(), &vars, b.trim())?;
    let (n, s) = s.split_once(" interior positions is ")?;
    let n = number(n)?;
    if n != vars.len() {
        return None;
    }
    let (sum, s) = s.split_once(", their first moment ")?;
    let sum = sum.parse::<Rational>().ok()?;
    let (expr, s) = s.split_once(" is ")?;
    let (value, s) = s.split_once(", and ")?;
    let value = value.parse::<Rational>().ok()?;
    let moment = vars
        .iter()
        .enumerate()
        .map(|(j, x)| {
            if j == 0 {
                x.to_string()
            } else {
                format!("{}*{x}", j + 1)
            }
        })
        .collect::<Vec<_>>()
        .join("+");
    if formula(&d, expr)? != moment {
        return None;
    }
    d.constraints
        .push(Constraint::Formula(format!("{}={sum}", vars.join("+"))));
    d.constraints
        .push(Constraint::Formula(format!("{moment}={value}")));
    let (facts, ask) = s.split_once(". ")?;
    conditions(&mut d, facts)?;
    let (goal, what) = objective(ask)?;
    let count = prefix(what, &["maximum absolute second difference over the "])?
        .strip_suffix(" consecutive triples")?;
    if number(count)? != n {
        return None;
    }
    d.goal = goal(format!(
        "max(i in 1..{n}: abs(path(1,i+2)-2*path(1,i+1)+path(1,i)))"
    ));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    signal(s)
        .or_else(|| energy(s))
        .or_else(|| curvature(s))
        .or_else(|| laurent(s))
}
