//! Prove a finite box for integer folds from mandatory comparisons only.
//! Every original test remains in the fold. A probability event never
//! supplies bounds for its own denominator.
use super::{Compiler, Declaration, Domain, Goal, Names, Object, Unknown};

fn literal(s: &str) -> Option<i64> {
    let n = s
        .strip_prefix('(')
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or(s);
    n.parse().ok()
}

pub(super) fn project(c: &mut Compiler, d: &Declaration, facts: &[String]) -> Option<Vec<String>> {
    match d.goal {
        Goal::Count(_) | Goal::Impossible(true) if facts.iter().any(|f| f.contains(['<', '>'])) => {
            ()
        }
        Goal::Expectation(_) | Goal::Probability(_) | Goal::Sum(_) => (),
        _ => return None,
    }
    let mut vars = Names::new();
    for (name, x) in &d.unknowns {
        let domain = match x {
            Unknown::Scalar(Domain::Named(s))
            | Unknown::Object(Object::Function {
                to: Domain::Named(s),
                ..
            }) => s,
            _ => return None,
        };
        let lo = match domain.as_str() {
            "integer" => i64::MIN,
            "positive_integer" => 1,
            "natural" => 0,
            _ => return None,
        };
        for cell in c.cells[name].values() {
            vars.insert(cell.clone(), (lo, i64::MAX));
        }
    }

    // Orient every edge as x + step <= y. Ignore compound expressions
    // for propagation, even if they look like a simpler constraint.
    let mut edges = Vec::new();
    for f in facts {
        let Some((a, op, b)) = super::comparison(f) else {
            continue;
        };
        if op == "!=" {
            continue;
        }
        let step = i64::from(matches!(op, "<" | ">"));
        let edge = if op.starts_with('>') { (b, a) } else { (a, b) };
        for (x, y) in std::iter::once(edge).chain((op == "=").then_some((b, a))) {
            match (vars.get_index_of(x), vars.get_index_of(y)) {
                (Some(i), Some(j)) => edges.push((i, j, step)),
                (Some(i), None) => {
                    if let Some(n) = literal(y) {
                        vars[i].1 = vars[i].1.min(n.checked_sub(step)?);
                    }
                }
                (None, Some(j)) => {
                    if let Some(n) = literal(x) {
                        vars[j].0 = vars[j].0.max(n.checked_add(step)?);
                    }
                }
                _ => (),
            }
        }
    }
    // A simple path has fewer edges than vertices. Further tightening
    // implies an inconsistent cycle. Decline instead of proving emptiness.
    for _ in 0..vars.len() {
        let mut changed = false;
        for &(i, j, step) in &edges {
            c.charge(0).ok()?;
            if vars[i].0 != i64::MIN && vars[i].0.checked_add(step)? > vars[j].0 {
                vars[j].0 = vars[i].0 + step;
                changed = true;
            }
            if vars[j].1 != i64::MAX && vars[j].1.checked_sub(step)? < vars[i].1 {
                vars[i].1 = vars[j].1 - step;
                changed = true;
            }
        }
        if !changed {
            return vars
                .into_iter()
                .map(|(name, (lo, hi))| {
                    let (lo, hi) = (i32::try_from(lo).ok()?, i32::try_from(hi).ok()?);
                    (lo <= hi).then(|| format!("{name} in {lo}..{hi}"))
                })
                .collect();
        }
    }
    None
}
