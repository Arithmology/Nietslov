//! Compile permutation-invariant pair observables without flattening
//! the vector axes. All binders must cover one complete index set.
use super::{call, comparison, goal, Compiler, Constraint, Declaration, Goal, Object, Unknown};
use crate::{
    goal::measure::design::{Sphere, Statistic},
    Rational as Q,
};
use num_traits::{One, Zero};

fn group(mut s: &str) -> &str {
    s = s.trim();
    while let Ok((inner, "")) = call(s) {
        s = inner.trim();
    }
    s
}
fn arguments<'a>(f: &str, s: &'a str) -> Option<Vec<&'a str>> {
    let (a, t) = call(group(s).strip_prefix(f)?.trim_start()).ok()?;
    if !t.trim().is_empty() {
        return None;
    }
    goal::parts(a, ',').ok()
}
fn vector<'a>(v: &str, s: &'a str) -> Option<&'a str> {
    let a = arguments(v, s)?;
    if a.len() != 1 {
        return None;
    }
    Some(group(a[0]))
}
fn pair(f: &str, v: &str, s: &str, a: &str, b: &str) -> bool {
    let Some(t) = arguments(f, s) else {
        return false;
    };
    if t.len() != 2 {
        return false;
    }
    let x = vector(v, t[0]);
    let y = vector(v, t[1]);
    (x == Some(a) && y == Some(b)) || (x == Some(b) && y == Some(a))
}
fn square(s: &str) -> Option<&str> {
    let (base, e) = group(s).rsplit_once('^')?;
    (group(e) == "2").then(|| group(base))
}
fn oriented<'a>(
    s: &'a str,
    number: impl Fn(&str) -> Option<Q>,
) -> Option<(&'a str, &'static str, Q)> {
    let (x, op, y) = comparison(group(s))?;
    if let Some(c) = number(group(y)) {
        return Some((group(x), op, c));
    }
    let reversed = match op {
        "<" => ">",
        ">" => "<",
        "<=" => ">=",
        ">=" => "<=",
        _ => op,
    };
    Some((group(y), reversed, number(group(x))?))
}

impl Compiler {
    fn all_pairs(&self, n: usize, axes: &[(&str, &str)], filter: &str) -> Option<()> {
        if axes.len() != 2 || axes[0].0 == axes[1].0 {
            return None;
        }
        for &(name, domain) in axes {
            self.bind(name).ok()?;
            if !self.axis(domain).ok()?.into_iter().eq(1..=n as i64) {
                return None;
            }
        }
        let (a, op, b) = comparison(group(filter))?;
        let (a, b) = (group(a), group(b));
        (matches!(op, "<" | ">")
            && ((a == axes[0].0 && b == axes[1].0) || (b == axes[0].0 && a == axes[1].0)))
            .then_some(())
    }
    pub(super) fn sphere(&self, d: &Declaration) -> Option<Sphere> {
        let (
            v,
            Unknown::Object(Object::Vectors {
                count: n,
                dimension: r,
            }),
        ) = d.unknowns.first()?
        else {
            return None;
        };
        // Preserve the coordinate proofs while the original model fits.
        if d.unknowns.len() != 1
            || !d.definitions.is_empty()
            || *n < 2
            || *r < 2
            || n.checked_mul(*r)? <= goal::MODEL_AXES
        {
            return None;
        }
        let (n, r) = (*n, *r);
        let number = |text: &str| {
            self.numbers
                .get(text)
                .map_or(text, String::as_str)
                .parse::<Q>()
                .ok()
        };
        let mut radius = None;
        let mut restrictions = vec![];
        for condition in &d.constraints {
            let Constraint::Each {
                forall,
                filter,
                require,
            } = condition
            else {
                return None;
            };
            let axes = forall
                .iter()
                .map(|(i, a)| (i.as_str(), a.as_str()))
                .collect::<Vec<_>>();
            let (x, op, t) = oriented(require, number)?;
            if let [(i, domain)] = axes.as_slice() {
                self.bind(i).ok()?;
                if filter.is_some()
                    || op != "="
                    || !self.axis(domain).ok()?.into_iter().eq(1..=n as i64)
                {
                    return None;
                }
                let norm = arguments("norm2", x)
                    .is_some_and(|ys| ys.len() == 1 && vector(v, ys[0]) == Some(*i))
                    || pair("dot", v, x, i, i);
                if !norm || t <= Q::zero() || radius.as_ref().is_some_and(|old| *old != t) {
                    return None;
                }
                radius = Some(t);
            } else {
                self.all_pairs(n, &axes, filter.as_deref()?)?;
                restrictions.push((x, op, t, axes[0].0, axes[1].0));
            }
        }
        let radius = radius?;
        let mut upper = Q::one();
        let mut strict = false;
        let mut projective = false;
        for (x, op, t, a, b) in restrictions {
            if square(x).is_some_and(|u| pair("dot", v, u, a, b))
                && op == "<"
                && t == &radius * &radius
            {
                projective = true;
                continue;
            }
            let (limit, open) = if pair("distance2", v, x, a, b) && matches!(op, ">" | ">=") {
                (Q::one() - t / (&radius + &radius), op == ">")
            } else if pair("dot", v, x, a, b) && matches!(op, "<" | "<=") {
                (t / &radius, op == "<")
            } else {
                return None;
            };
            if limit < upper {
                upper = limit;
                strict = open;
            } else if limit == upper {
                strict |= open;
            }
        }
        let (min, expression) = match &d.goal {
            Goal::Minimum(s) => (true, s),
            Goal::Maximum(s) => (false, s),
            _ => return None,
        };
        let outer = group(expression);
        let pos = outer.find('(')?;
        let op = outer[..pos].trim();
        let (inside, "") = call(&outer[pos..]).ok()? else {
            return None;
        };
        let (head, term) = inside.split_once(':')?;
        let (bindings, filter) = head.split_once(" where ")?;
        let axes = goal::parts(bindings, ',')
            .ok()?
            .into_iter()
            .map(|s| {
                let (i, a) = s.split_once(" in ")?;
                Some((i.trim(), a.trim()))
            })
            .collect::<Option<Vec<_>>>()?;
        self.all_pairs(n, &axes, filter)?;
        let is = |name: &str, s: &str| pair(name, v, s, axes[0].0, axes[1].0);
        let stat = match (min, op) {
            (true, "sum") => {
                let (num, den) = group(term).split_once('/')?;
                if number(group(num))? != Q::one() {
                    return None;
                }
                let (x, power) = if let Some((x, p)) = group(den).rsplit_once('^') {
                    (x, group(p).parse::<u8>().ok()?)
                } else {
                    (den, 1)
                };
                if !is("distance2", x) || power == 0 {
                    return None;
                }
                Statistic::Energy(power)
            }
            (false, "product") if is("distance2", term) => Statistic::DistanceProduct,
            (true, "max") if is("dot", square(term)?) => Statistic::Coherence,
            (false, "sum") => {
                let args = arguments("indicator", term)?;
                if args.len() != 1 {
                    return None;
                }
                let (expr, "=", t) = oriented(args[0], number)? else {
                    return None;
                };
                if !is("dot", expr) {
                    return None;
                }
                Statistic::Frequency((t / &radius).to_string())
            }
            _ => return None,
        };
        Some(Sphere {
            count: n,
            dimension: r,
            norm2: radius.to_string(),
            upper: upper.to_string(),
            strict,
            projective,
            stat,
        })
    }
}
