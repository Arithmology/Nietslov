//! Positions in paths and cycles. Labels are retained unless the
//! question explicitly takes a quotient by rotations and reflections.
use super::{
    bound, integer,
    named::{bind, position},
    range,
    read::{self, names, number, prefix},
    set,
    Constraint::Formula,
    Declaration, Domain, Goal, Sample, Sampling,
};
use crate::manifest::{subsets, Unknown};

fn ordered(list: &str) -> Option<Vec<&str>> {
    let ids: Vec<_> = list.split('<').map(str::trim).collect();
    if ids.iter().enumerate().any(|(i, x)| {
        x.len() != 1 || !x.as_bytes()[0].is_ascii_alphabetic() || ids[..i].contains(x)
    }) {
        return None;
    }
    Some(ids)
}
fn pick(n: usize, limit: usize) -> Sample {
    Sample {
        count: n,
        domain: Domain::Named(format!("1..{limit}")),
        sampling: Some(Sampling::Pick),
    }
}
fn arcs(s: &str) -> Option<Declaration> {
    let (n, s) = prefix(s, &["on a regular "])?.split_once("-gon numbered 0 through ")?;
    let (last, s) = s.split_once(", choose ")?;
    let (k, s) = s.split_once(" other vertices ")?;
    let (ids, s) = s.split_once(" in addition to vertex 0. Require that the ")?;
    let (pairs_left, s) = s.split_once(" pairwise shorter arc lengths in edge units for the ")?;
    let (count, s) = s.split_once(" vertices are all distinct. What is the sum of ")?;
    let (expr, ending) = s.split_once(" over all such ")?;
    let (ids, n, k) = (ordered(ids)?, number(n)?, number(k)?);
    if !(3..=65536).contains(&n)
        || !(2..=10).contains(&k)
        || k >= n
        || ids.len() != k
        || number(last)? != n - 1
        || number(count)? != k + 1
        || number(pairs_left)? != k * (k + 1) / 2
    {
        return None;
    }
    let kind = ending.strip_suffix("? Keep labeled configurations distinct")?;
    if kind != "choices" && !matches!((k, kind), (2, "pairs") | (3, "triples") | (4, "quadruples"))
    {
        return None;
    }
    let mut arcs = vec![];
    let vertex = |i| {
        if i == 0 {
            "0".into()
        } else {
            format!("x({i})")
        }
    };
    subsets(k + 1, 2, |ij| {
        let a = vertex(ij[0]);
        let b = vertex(ij[1]);
        arcs.push(format!("min({b}-{a},{n}-{b}+{a})"));
        Some(())
    })?;
    Some(pick(k, n - 1).declaration(
        vec![Formula(format!("all_different({})", arcs.join(",")))],
        Goal::Sum(position(&ids, expr)?),
    ))
}
fn path(s: &str) -> Option<Declaration> {
    let (n,s)=prefix(s,&["consider paths of "])?.split_once(" steps, each +1 or -1, starting and ending at height zero and never going below zero. Number steps from 1. Write ")?;
    let (ids, s) = s.split_once(" for the up-step positions. Keep paths with ")?;
    let (expr, s) = s.split_once(" congruent to ")?;
    let (r, s) = s.split_once(" modulo ")?;
    let (k, s) = s.split_once(" and ")?;
    let (fact, s) = s.split_once(". Determine the sum of ")?;
    let target = s.strip_suffix(" over the remaining paths")?;
    let (n, k, r, ids) = (number(n)?, number(k)?, number(r)?, ordered(ids)?);
    if ids.len() * 2 != n || r >= k {
        return None;
    }
    // Nonnegative height is equivalent to seeing the jth rise no
    // later than step 2j-1. The complement is forced to be falls.
    let mut facts = (1..=ids.len())
        .map(|i| Formula(format!("x({i})<={}", 2 * i - 1)))
        .collect::<Vec<_>>();
    facts.push(Formula(format!("mod({},{k})={r}", position(&ids, expr)?)));
    facts.push(Formula(position(&ids, fact)?));
    Some(pick(ids.len(), n).declaration(facts, Goal::Sum(position(&ids, target)?)))
}
fn area(s: &str) -> Option<Declaration> {
    let (n,s)=prefix(s,&["length-"])?.split_once(" Catalan area sequences start with zero. Each entry at position k (numbered from 1) lies in 0 through k-1 and is an integer. Each later entry is at most one more than the previous entry. Among sequences whose sum is a multiple of ")?;
    let (k, q) = s.split_once(
        " and whose last entry is positive, find the sum, over all such sequences, of ",
    )?;
    let (n, k) = (number(n)?, number(k)?);
    if !(2..=32).contains(&n) || k == 0 {
        return None;
    }
    let mut d = read::scalars(&[], "integer", false);
    let mut terms = vec![];
    for i in 0..n {
        d.unknowns
            .insert(format!("a{i}"), Unknown::Scalar(range((0, i as i32))));
        terms.push(format!("a{i}"));
        if i != 0 {
            d.constraints.push(Formula(format!("a{i}<=a{}+1", i - 1)));
        }
    }
    let sum = terms.join("+");
    d.constraints.push(Formula(format!("mod({sum},{k})=0")));
    d.constraints.push(Formula(format!("a{}>0", n - 1)));
    d.goal = Goal::Sum(match q {
        "the square of the sum of their entries" => format!("({sum})^2"),
        "the sum of their entries" => sum,
        _ => return None,
    });
    Some(d)
}
fn energy(n: usize) -> String {
    format!("sum(i in 1..{n}:(x(i)-x(i%{n}+1))^2)")
}
fn bracelet(s: &str) -> Option<Declaration> {
    let (n, s) = s.split_once(" beads carry labels ")?;
    let (values, s) = s.split_once(" summing to ")?;
    let (total, s) = s.split_once(". The sum of squared label differences over the ")?;
    let (m, s) = s.split_once(" adjacent pairs, including the wraparound pair, is ")?;
    let (op,limit)=bound(s.strip_suffix(". Identify configurations under all rotations and reflections. How many different bracelets remain")?)?;
    let n = number(n)?;
    let Domain::Values(labels) = set(values)? else {
        return None;
    };
    if !(3..=32).contains(&n) || number(m)? != n || labels.len() < 2 {
        return None;
    }
    let total = integer(total)?;
    let base = labels.last()?.checked_sub(labels[0])?.checked_add(1)?;
    base.checked_pow(n as u32)?;
    // Base > maximum label difference. A common shift of the labels
    // has no effect on the ordering of words, including periodic ties.
    let word = |offset: usize, step: usize| {
        (0..n)
            .map(|i| {
                format!(
                    "{}*x({})",
                    base.pow((n - 1 - i) as u32),
                    1 + (offset + step * i) % n
                )
            })
            .collect::<Vec<_>>()
            .join("+")
    };
    let first = word(0, 1);
    let mut facts = vec![
        Formula(format!("sum(i in 1..{n}:x(i))={total}")),
        Formula(format!("{}{op}{limit}", energy(n))),
    ];
    for step in [1, n - 1] {
        for offset in 0..n {
            if step != 1 || offset != 0 {
                facts.push(Formula(format!("{first}<={}", word(offset, step))));
            }
        }
    }
    Some(
        Sample {
            count: n,
            domain: Domain::Values(labels),
            sampling: None,
        }
        .declaration(facts, Goal::Count("x".into())),
    )
}

fn cyclic(s: &str) -> Option<Declaration> {
    let (list, s) =
        prefix(s, &["for each labeled cyclic sequence ("])?.split_once(") with entries in {")?;
    let (values, s) = s.split_once("}, put ")?;
    let (c, s) = s.split_once(" equal to the sum of ")?;
    let (pair, s) = s.split_once(" over consecutive ordered pairs, including (")?;
    let (wrap, s) = s.split_once("), and ")?;
    let (e, s) = s.split_once(
        " equal to the sum of squared consecutive differences. Keep sequences with sum ",
    )?;
    let (total, s) = s.split_once(", sum of squares ")?;
    let (squares, s) = s.split_once(", ")?;
    let (first, s) = s.split_once(" and ")?;
    let (second, s) = s.split_once(". Find the sum of ")?;
    let query = s.strip_suffix(" over these sequences")?;
    let mut ids = names(list)?;
    let n = ids.len();
    if !(3..=32).contains(&n)
        || wrap != format!("{},{}", ids[n - 1], ids[0])
        || ids.contains(&"x")
        || ids.contains(&"y")
    {
        return None;
    }
    for id in [c, e] {
        if id.len() != 1 || !id.as_bytes()[0].is_ascii_alphabetic() || ids.contains(&id) {
            return None;
        }
        ids.push(id);
    }
    let term = bind(&["x", "y"], pair, |i| {
        if i == 0 {
            "x(i)".into()
        } else {
            format!("x(i%{n}+1)")
        }
    })?;
    if term.contains(['<', '>', '=', '!']) {
        return None;
    }
    let c_sum = format!("sum(i in 1..{n}:{term})");
    let formula = |expr: &str| {
        bind(&ids, expr, |i| {
            if i == n {
                c_sum.clone()
            } else if i == n + 1 {
                energy(n)
            } else {
                format!("x({})", i + 1)
            }
        })
    };
    let facts = vec![
        Formula(format!("sum(i in 1..{n}:x(i))={}", integer(total)?)),
        Formula(format!("sum(i in 1..{n}:x(i)^2)={}", integer(squares)?)),
        Formula(formula(first)?),
        Formula(formula(second)?),
    ];
    Some(
        Sample {
            count: n,
            domain: set(values)?,
            sampling: None,
        }
        .declaration(facts, Goal::Sum(formula(query)?)),
    )
}
pub(super) fn infer(s: &str) -> Option<Declaration> {
    arcs(s)
        .or_else(|| path(s))
        .or_else(|| area(s))
        .or_else(|| bracelet(s))
        .or_else(|| cyclic(s))
}
