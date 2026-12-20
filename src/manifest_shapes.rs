//! Translate metric observations into scalar equations. In particular
//! squaring a distance comparison needs a sign guard on the bound.
use super::*;

fn positive(s: &str) -> Option<Rational> {
    let x = s.trim().parse::<Rational>().ok()?;
    (x > Rational::zero()).then_some(x)
}

fn triangle(s: &str, q: &str) -> Option<Declaration> {
    let data = prefix(
        s,
        &["a right triangle has ", "a right-angled triangle has "],
    )?;
    let mut d = scalars(&["a", "b", "c"], "positive", false);
    d.constraints
        .push(Constraint::Formula("a^2+b^2=c^2".into()));
    let term = |id: &str| match id {
        "area" => Some("a*b/2"),
        "perimeter" => Some("a+b+c"),
        "hypotenuse" => Some("c"),
        "sum of its legs" | "sum of the legs" => Some("a+b"),
        "product of its legs" | "product of the legs" => Some("a*b"),
        _ => None,
    };
    for fact in data.split(" and ") {
        let (id, x) = fact.rsplit_once(' ')?;
        let lhs = term(id.strip_suffix(" of").unwrap_or(id))?;
        d.constraints
            .push(Constraint::Formula(format!("{lhs}={}", positive(x)?)));
    }
    let (goal, expr) = objective(q)?;
    d.goal = goal(term(optional(expr, &["its "]))?.into());
    Some(d)
}

fn rectangular(s: &str, q: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &[
            "a closed rectangular box has positive real side lengths ",
            "a rectangular box has positive real side lengths ",
        ],
    )?;
    let (vars, data) = s.split_once(". ")?;
    let vars = names(vars)?;
    if vars.len() != 3 {
        return None;
    }
    let mut d = scalars(&vars, "positive", false);
    conditions(
        &mut d,
        prefix(
            data,
            &["its material budget imposes ", "the sides satisfy "],
        )?,
    )?;
    let (goal, expr) = objective(q)?;
    let volume = vars.join("*");
    d.goal = goal(match optional(expr, &["its "]) {
        "squared volume" | "square of the volume" => format!("({volume})^2"),
        "volume" => volume,
        _ => return None,
    });
    Some(d)
}

fn tangent(s: &str, q: &str) -> Option<Declaration> {
    let (s, dim) = if let Some(s) = prefix(s, &["a circle has center "]) {
        (s, 2)
    } else {
        (prefix(s, &["a sphere has center "])?, 3)
    };
    let (p, rest) = s.split_once(", radius ")?;
    let (r, data) = rest.split_once(">0 and passes through ")?;
    let ids = coords(p)?;
    if ids.len() != dim {
        return None;
    }
    let axis = ids.iter().position(|&id| id == r)?;
    let data = points(data, dim)?;
    // The center has coordinate r along this axis. A point with
    // coordinate t>0 gives (r-t)^2 <= r^2, hence r >= t/2 > 0.
    // Only then is the unrestricted real image already the radius set.
    if !data.iter().any(|pt| {
        point(pt)
            .and_then(|v| v.split(',').nth(axis))
            .and_then(positive)
            .is_some()
    }) {
        return None;
    }
    let mut d = scalars(&ids, "real", false);
    for pt in data {
        d.constraints
            .push(Constraint::Formula(format!("distance2({p},{pt})={r}^2")));
    }
    let (goal, what) = objective(q)?;
    d.goal = match what {
        "all possible radii" | "all radii" => Goal::Image(r.into()),
        "radius" | "its radius" => goal(r.into()),
        _ => return None,
    };
    Some(d)
}

fn enclosing(s: &str, q: &str) -> Option<Declaration> {
    let (s, axes) = if let Some(s) = prefix(
        s,
        &["Closed balls in three dimensions have data (x,y,z,radius) "],
    ) {
        (s, &["x", "y", "z"][..])
    } else {
        (
            prefix(
                s,
                &["Closed disks in two dimensions have data (x,y,radius) "],
            )?,
            &["x", "y"][..],
        )
    };
    let data = points(s, axes.len() + 1)?;
    let (goal, query) = objective(q)?;
    let request = if axes.len() == 3 {
        "radius of a ball containing "
    } else {
        "radius of a disk containing "
    };
    let count = match prefix(query, &[request])? {
        "both" => 2,
        n => number(prefix(n, &["all "])?)?,
    };
    if data.is_empty() || count != data.len() {
        return None;
    }
    let mut d = scalars(axes, "real", false);
    d.unknowns.insert(
        "r".into(),
        Unknown::Scalar(Domain::Named("nonnegative".into())),
    );
    let center = axes.join(",");
    for p in data {
        let (pt, radius) = point(&p)?.rsplit_once(',')?;
        if radius.parse::<Rational>().ok()? < Rational::zero() {
            return None;
        }
        d.constraints.push(Constraint::Formula(format!(
            "distance2(({center}),({pt}))<=(r-{radius})^2"
        )));
        d.constraints
            .push(Constraint::Formula(format!("r>={radius}")));
    }
    d.goal = goal("r".into());
    Some(d)
}

pub(super) fn infer(s: &str, q: &str) -> Option<Declaration> {
    triangle(s, q)
        .or_else(|| rectangular(s, q))
        .or_else(|| tangent(s, q))
        .or_else(|| enclosing(s, q))
}
