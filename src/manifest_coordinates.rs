//! Read coordinate observations without choosing an elimination order.
//! Squared distances are nonnegative, so a stated absolute distance
//! can be squared without admitting either a new sign or a new point.
use super::*;
use crate::Rational;
use num_traits::Zero;

fn point(s: &str) -> Option<&str> {
    s.trim().strip_prefix('(')?.strip_suffix(')')
}

pub(super) fn points(s: &str, n: usize) -> Option<Vec<String>> {
    let text = s.replace(", and ", ",").replace(" and ", ",");
    let pts = goal::parts(&text, ',').ok()?;
    if pts.len() > 32 {
        return None;
    }
    pts.into_iter()
        .map(|p| {
            let xs = point(p)?
                .split(',')
                .map(|x| x.trim().parse::<Rational>().ok().map(|q| q.to_string()))
                .collect::<Option<Vec<_>>>()?;
            (xs.len() == n).then(|| format!("({})", xs.join(",")))
        })
        .collect()
}

fn coords(s: &str) -> Option<Vec<&str>> {
    let xs = names(point(s)?)?;
    (2..=16).contains(&xs.len()).then_some(xs)
}

fn list(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').flat_map(|x| x.split(" and ")).map(str::trim)
}

fn distances(
    d: &mut Declaration,
    center: &[&str],
    ps: &[String],
    values: &str,
    squared: bool,
) -> Option<()> {
    let entries = list(values).collect::<Vec<_>>();
    if entries.len() != ps.len() {
        return None;
    }
    for (p, s) in ps.iter().zip(entries) {
        let rhs = if !squared && s.starts_with('|') {
            let term = formula(d, s.strip_prefix('|')?.strip_suffix('|')?)?;
            format!("({term})^2")
        } else {
            let q = s.parse::<Rational>().ok()?;
            if q < Rational::zero() {
                return None;
            }
            if squared {
                q.to_string()
            } else {
                format!("({q})^2")
            }
        };
        d.constraints.push(Constraint::Formula(format!(
            "distance2(({}),{p})={rhs}",
            center.join(",")
        )));
    }
    Some(())
}

fn observed(s: &str, q: &str) -> Option<Declaration> {
    let s = prefix(s, &["a real point ", "a point ", "point "])?;
    if let Some((v, data)) = s.split_once(" has ") {
        let ids = coords(v)?;
        let squared = data.starts_with("squared ");
        let (values, ps) = prefix(optional(data, &["squared "]), &["distances "])?
            .split_once(" respectively from ")?;
        let ps = points(ps, ids.len())?;
        let mut d = scalars(&ids, "real", false);
        distances(&mut d, &ids, &ps, values, squared)?;
        conclusion(&mut d, q)?;
        return Some(d);
    }
    if let Some((id, data)) = s.split_once(" lies on ") {
        if names(id)?.len() != 1 {
            return None;
        }
        let (origin, r) = prefix(data, &["the circle centered at ", "a circle centered at "])?
            .split_once(" of radius ")?;
        let origin = points(origin, 2)?;
        if origin.len() != 1 || r.parse::<Rational>().ok()? <= Rational::zero() {
            return None;
        }
        let mut d = scalars(&["x", "y"], "real", false);
        distances(&mut d, &["x", "y"], &origin, r, false)?;
        let (goal, expr) = objective(q)?;
        // Unqualified names must not acquire an implicit binding.
        let mut term = String::new();
        let mut rest = expr;
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix(id).and_then(|v| v.strip_prefix('.')) {
                let c = after.chars().next()?;
                if !matches!(c, 'x' | 'y') {
                    return None;
                }
                term.push(c);
                rest = &after[1..];
            } else {
                let c = rest.chars().next()?;
                if c.is_ascii_alphabetic() {
                    return None;
                }
                term.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
        d.goal = goal(formula(&d, &term)?);
        return Some(d);
    }
    let (left, ps) = s.split_once(" is equidistant from ")?;
    let (v, eq) = split(left, &[" on the line ", " on the plane "])
        .map_or((left, None), |(v, e)| (v, Some(e)));
    let v = if let Some((id, v)) = v.split_once('=') {
        if names(id)?.len() != 1 {
            return None;
        }
        v
    } else {
        v
    };
    let ids = coords(v)?;
    if left.contains(" on the line ") && ids.len() != 2
        || left.contains(" on the plane ") && ids.len() != 3
    {
        return None;
    }
    let mut d = scalars(&ids, "real", false);
    if let Some(eq) = eq {
        conditions(&mut d, eq)?
    }
    let ps = points(ps, ids.len())?;
    if ps.len() < 2 {
        return None;
    }
    for p in &ps[1..] {
        d.constraints.push(Constraint::Formula(format!(
            "distance2({v},{p})=distance2({v},{})",
            ps[0]
        )));
    }
    conclusion(&mut d, q)?;
    Some(d)
}

fn circle(s: &str, q: &str) -> Option<Declaration> {
    if let Some(rest) = prefix(s, &["a circle passes through ", "a sphere passes through "]) {
        let ids = if s.to_ascii_lowercase().starts_with("a sphere") {
            vec!["x", "y", "z"]
        } else {
            vec!["x", "y"]
        };
        let ps = points(rest, ids.len())?;
        if ps.iter().all(|p| p == &ps[0]) {
            return None;
        }
        let (target, what) = objective(q)?;
        if !matches!(what, "its squared radius" | "the squared radius") {
            return None;
        }
        let mut d = scalars(&ids, "real", false);
        d.unknowns
            .insert("s".into(), Unknown::Scalar(Domain::Named("real".into())));
        for p in ps {
            d.constraints.push(Constraint::Formula(format!(
                "distance2(({}),{p})=s",
                ids.join(",")
            )))
        }
        d.goal = target("s".into());
        return Some(d);
    }
    let dim = if s.to_ascii_lowercase().starts_with("an oriented circle ") {
        2
    } else {
        3
    };
    let s = prefix(
        s,
        &[
            "an oriented circle has center ",
            "an oriented sphere has center ",
        ],
    )?;
    let (v, rest) = s.split_once(" and signed radius ")?;
    let center = coords(v)?;
    if center.len() != dim {
        return None;
    }
    let (r, rest) = rest.split_once(". The distances from its center to ")?;
    let r = if let Some((r, scope)) = r.split_once(", with all ") {
        if number(scope.strip_suffix(" unknowns real")?)? != center.len() + 1 {
            return None;
        }
        r
    } else {
        r
    };
    let mut ids = center.clone();
    if names(r)?.len() != 1 || ids.contains(&r) {
        return None;
    }
    ids.push(r);
    let mut d = scalars(&ids, "real", false);
    let (ps, dist) = rest.split_once(" equal ")?;
    let ps = points(ps, center.len())?;
    distances(
        &mut d,
        &center,
        &ps,
        dist.strip_suffix(" respectively")?,
        false,
    )?;
    conclusion(&mut d, q)?;
    Some(d)
}

#[path = "manifest_lines.rs"]
mod lines;
#[path = "manifest_shapes.rs"]
mod shapes;

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(d) = shapes::tetrahedra(s) {
        return Some(d);
    }
    let (facts, q) = s.rsplit_once(". ")?;
    observed(facts, q)
        .or_else(|| circle(facts, q))
        .or_else(|| shapes::infer(facts, q))
        .or_else(|| lines::infer(facts, q))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inline_coordinates_keep_signs_and_dimensions() -> Result<()> {
        let request = |s: &str| Manifest::from_value(&json!({"version":1,"goal":{"evaluate":s}}));
        let m = request("dot((-2,1/2),(2+1,4))+norm2((-2,1))")?;
        let c = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
        assert!(c.verify_against(&m, None)?);
        assert!(matches!(c.proof.answer,goal::Answer::Value{value} if value=="1"));
        for bad in [
            "distance2((1,2),(1,2,3))",
            "norm2((1,))",
            "norm2((x,1))",
            "dot((1,2),(3,4)junk)",
        ] {
            assert!(request(bad)?.compile().is_err(), "{bad}");
        }
        Ok(())
    }

    #[test]
    fn reject_invalid_or_incomplete_geometric_data() -> Result<()> {
        for text in [
            "A real point (x,y) has distances -3,5 respectively from (0,0), (3,4). Find x.",
            "A real point (x,y) has squared distances 1,4 respectively from (0,0). Find x.",
            "A point P lies on the circle centered at (0,0) of radius -1. What is the maximum of P.x?",
            "A point P lies on the circle centered at (0,0) of radius 1. What is the maximum of Q.x?",
            "A point P lies on the circle centered at (0,0) of radius 1. What is the maximum of P.x+y?",
            "A circle passes through (0,0), (1,0) and (1,0,2). What is its squared radius?",
            "An oriented circle has center (x,y,z) and signed radius r. The distances from its center to (0,0,1) equal |r| respectively. Determine r.",
        ]{
            let m=Manifest::Statement{version:1,statement:text.into()};
            let d=m.discover(goal::DEFAULT_BUDGET)?;
            assert!(d.inferred.is_none() && d.certificate().is_none(),"{text}")
        }
        Ok(())
    }
}
