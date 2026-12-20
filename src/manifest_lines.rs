//! An ordinary line and a perpendicular both specify an anchor and a
//! normal. Only attach a new point to a unique real intersection.
use super::*;

type Point = [Rational; 2];
struct Line<'a> {
    anchor: &'a Point,
    normal: Point,
}

fn label(s: &str) -> Option<&str> {
    (s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()).then_some(s)
}

fn labels(s: &str, n: usize) -> Option<Vec<&str>> {
    if s.len() != n || !s.is_ascii() {
        return None;
    }
    let mut ids = Vec::new();
    for i in 0..n {
        let id = label(&s[i..i + 1])?;
        if ids.contains(&id) {
            return None;
        }
        ids.push(id);
    }
    Some(ids)
}

fn line<'a>(s: &str, data: &'a Names<Point>) -> Option<Line<'a>> {
    let (a, pair) =
        if let Some(spec) = prefix(s, &["the perpendicular from ", "perpendicular from "]) {
            let (a, pair) = spec.split_once(" to ")?;
            (Some(data.get(a)?), pair)
        } else {
            (None, s)
        };
    let pair = labels(pair, 2)?;
    let (p, q) = (data.get(pair[0])?, data.get(pair[1])?);
    let (x, y) = (&q[0] - &p[0], &q[1] - &p[1]);
    Some(Line {
        anchor: a.unwrap_or(p),
        normal: if a.is_some() { [x, y] } else { [-y, x] },
    })
}

fn independent(a: &Point, b: &Point) -> bool {
    &a[0] * &b[1] != &a[1] * &b[0]
}

fn position(p: &Point) -> String {
    format!("({},{})", p[0], p[1])
}

fn locate(d: &mut Declaration, data: &Names<Point>, id: &str, description: &str) -> Option<String> {
    label(id)?;
    if data.contains_key(id) {
        return None;
    }
    let (x, y) = (format!("{id}x"), format!("{id}y"));
    for c in [&x, &y] {
        if d.unknowns
            .insert(c.clone(), Unknown::Scalar(Domain::Named("real".into())))
            .is_some()
        {
            return None;
        }
    }
    let p = format!("({x},{y})");
    if let Some(centers) = prefix(description, &["equidistant from "]) {
        let centers = names(centers)?
            .into_iter()
            .map(|k| data.get(k))
            .collect::<Option<Vec<_>>>()?;
        let a = position(centers.first()?);
        if centers.len() < 2 {
            return None;
        }
        for b in &centers[1..] {
            d.constraints.push(Constraint::Formula(format!(
                "distance2({p},{a})=distance2({p},{})",
                position(b)
            )));
        }
    } else {
        let (first, second) = description.split_once(" and ")?;
        let (a, b) = (line(first, data)?, line(second, data)?);
        if !independent(&a.normal, &b.normal) {
            return None;
        }
        for l in [a, b] {
            let [u, v] = l.anchor;
            d.constraints.push(Constraint::Formula(format!(
                "dot(({x}-({u}),{y}-({v})),{})=0",
                position(&l.normal)
            )));
        }
    }
    Some(p)
}

pub(super) fn infer(s: &str, q: &str) -> Option<Declaration> {
    let (s, triangle) = if let Some(s) = prefix(s, &["triangle "]) {
        let (vertices, s) = s.split_once(" has vertices ")?;
        (s, Some(labels(vertices, 3)?))
    } else {
        (prefix(s, &["let "])?, None)
    };
    let (definitions, facts) = s.split_once(". Let ")?;
    let mut data = Names::new();
    for row in goal::parts(definitions, ',').ok()? {
        let (id, xy) = row.trim().split_once('=')?;
        let (x, y) = point(xy)?.split_once(',')?;
        let p: Point = [x.trim().parse().ok()?, y.trim().parse().ok()?];
        if data.insert(label(id)?.to_owned(), p).is_some() {
            return None;
        }
    }
    if let Some(t) = triangle {
        let a = line(&t[..2].join(""), &data)?;
        let b = line(&t[1..].join(""), &data)?;
        if data.len() != 3 || !independent(&a.normal, &b.normal) {
            return None;
        }
    }
    let mut d = scalars(&[], "real", false);
    let mut positions: Names<_> = data
        .iter()
        .map(|(id, p)| (id.clone(), position(p)))
        .collect();
    for statement in facts.split(". Let ") {
        // Commas between point names in an equidistance statement
        // belong to that list, never to the list of intersections.
        let clauses = if statement.contains(" be equidistant from ") {
            vec![statement]
        } else {
            statement.split(", ").collect()
        };
        for (i, s) in clauses.iter().enumerate() {
            let (id, rest) = optional(s, &["and "]).split_once(' ')?;
            let spec = if i == 0 {
                if let Some(spec) = prefix(
                    rest,
                    &["be the intersection of lines ", "be the intersection of "],
                ) {
                    spec
                } else {
                    let spec = prefix(rest, &["be "])?;
                    prefix(spec, &["equidistant from "])?;
                    spec
                }
            } else {
                prefix(rest, &["of "])?
            };
            positions.insert(id.into(), locate(&mut d, &data, id, spec)?);
        }
    }
    let (goal, expr) = objective(q)?;
    let pos = |id: &str| positions.get(id);
    if let Some(ab) = prefix(expr, &["squared distance between "]) {
        let (a, b) = ab.split_once(" and ")?;
        d.goal = goal(format!("distance2({},{})", pos(a)?, pos(b)?));
    } else {
        let t = labels(prefix(expr, &["squared area of triangle "])?, 3)?;
        d.goal = goal(format!(
            "orient({},{},{})^2/4",
            pos(t[0])?,
            pos(t[1])?,
            pos(t[2])?
        ));
    }
    Some(d)
}
