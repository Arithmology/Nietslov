//! A name refers to one position of an ordered sample. Conditions and
//! observations use the same binding, independent of the sampling law.
use super::{
    bound, integer, interval, range, read, replacement, Constraint, Declaration, Goal, Sample,
    Sampling,
};

// Bind a position only after the scalar reader has accounted
// for every letter, operation and implicit multiplication.
pub(super) fn position(ids: &[&str], s: &str) -> Option<String> {
    bind(ids, s, |i| format!("x({})", i + 1))
}

pub(super) fn bind(ids: &[&str], s: &str, at: impl Fn(usize) -> String) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    let expr = read::formula(&read::scalars(ids, "integer", false), s)?;
    let mut result = String::new();
    for c in expr.chars() {
        if c.is_ascii_alphabetic() {
            let i = ids.iter().position(|id| id.starts_with(c))?;
            result.push_str(&at(i));
        } else {
            result.push(c)
        }
    }
    Some(result)
}

fn value(ids: &[&str], s: &str) -> Option<String> {
    if !s.starts_with('|') {
        return position(ids, s);
    }
    // A sum of absolute differences. No unmatched bar or implicit
    // disjunction can be interpreted as part of a magnitude.
    let mut terms = Vec::new();
    let mut rest = s;
    loop {
        let (expr, tail) = rest.strip_prefix('|')?.split_once('|')?;
        terms.push(format!("abs({})", position(ids, expr)?));
        if tail.is_empty() {
            return Some(terms.join("+"));
        }
        rest = tail.trim_start().strip_prefix('+')?.trim_start();
    }
}

fn event(sample: &Sample, ids: &[&str], s: &str) -> Option<String> {
    if let Some(e) = sample.event(s) {
        return Some(e);
    }
    if let Some((lhs, k)) = s.split_once(" divisible by ") {
        let n = integer(k)?;
        if n <= 0 {
            return None;
        }
        let x = value(ids, lhs.strip_suffix(" is").unwrap_or(lhs))?;
        return Some(format!("mod(abs({x}),{n})=0"));
    }
    if let Some((lhs, rhs)) = s.split_once(" is ") {
        let (op, k) = bound(rhs)?;
        return Some(format!("{}{op}{k}", value(ids, lhs)?));
    }
    let test = position(ids, s)?;
    test.contains(['<', '>', '=']).then_some(test)
}

fn draw(head: &str) -> Option<(Sample, Vec<&str>)> {
    let (k, tail) = read::prefix(head, &["draw "])?.split_once(' ')?;
    let (what, law) = tail.split_once(" in order, uniformly ")?;
    let (law, domain) = law.split_once(" from ")?;
    let sampling = replacement(law)?;
    let distinct = what.starts_with("different ");
    let ids = read::names(
        what.strip_prefix("different ")
            .unwrap_or(what)
            .strip_prefix("numbers ")?,
    )?;
    if ids.len() != read::number(k)? || distinct && sampling.is_none() {
        return None;
    }
    Some((
        Sample {
            count: ids.len(),
            domain: range(interval(domain)?),
            sampling,
        },
        ids,
    ))
}

fn permutation(head: &str) -> Option<(Sample, Vec<&str>, Option<&str>)> {
    let rest = read::prefix(
        head,
        &[
            "choose uniformly a permutation (",
            "choose a uniform permutation (",
        ],
    )?;
    let (names, tail) = rest.split_once(") of ")?;
    let ids = read::names(names)?;
    let (span, test) = tail
        .split_once(" such that ")
        .map_or((tail, None), |(a, b)| (a, Some(b)));
    let (lo, hi) = interval(span)?;
    if hi.abs_diff(lo) as usize != ids.len() - 1 {
        return None;
    }
    Some((
        Sample {
            count: ids.len(),
            domain: range((lo, hi)),
            sampling: Some(Sampling::Draw),
        },
        ids,
        test,
    ))
}

// Compare oriented differences only within a common separation. Reversing
// every orientation at once leaves the distinctness condition unchanged.
fn separations(n: usize, s: &str) -> Option<Vec<Constraint>> {
    let (var, rest) = s
        .strip_prefix("for each fixed spacing ")?
        .split_once(" from ")?;
    let names = read::names(var)?;
    if names.len() != 1 {
        return None;
    }
    let (span, tail) = rest.split_once(" the signed differences between entries ")?;
    if tail.strip_suffix(" places apart are pairwise distinct")? != var {
        return None;
    }
    let (lo, hi) = span.split_once(" to ")?;
    let (lo, hi) = (integer(lo)?, integer(hi)?);
    if lo > hi || lo < 1 || hi as usize >= n {
        return None;
    }
    let mut tests = vec![];
    for h in lo as usize..=hi as usize {
        if n - h < 2 {
            continue;
        }
        let diffs = (1..=n - h)
            .map(|i| format!("x({})-x({i})", i + h))
            .collect::<Vec<_>>();
        tests.push(Constraint::Formula(format!(
            "all_different({})",
            diffs.join(",")
        )));
    }
    Some(tests)
}

fn observe(
    sample: Sample,
    ids: &[&str],
    mut tests: Vec<Constraint>,
    rest: &str,
) -> Option<Declaration> {
    let ask = if let Some(given) = read::prefix(rest, &["given that ", "given also ", "given "]) {
        let (facts, ask) = given.split_once(", ")?;
        for fact in facts.split(" and ") {
            tests.push(Constraint::Formula(event(&sample, ids, fact)?));
        }
        ask
    } else {
        rest
    };
    let ask = read::prefix(ask, &["what is the ", "find the "])?;
    let goal = if let Some(test) = ask.strip_prefix("probability that ") {
        Goal::Probability(event(&sample, ids, test)?)
    } else {
        let expr = read::prefix(ask, &["expected value of ", "expectation of ", "expected "])?;
        Goal::Expectation(sample.statistic(expr).or_else(|| value(ids, expr))?)
    };
    Some(sample.declaration(tests, goal))
}

// An assignment of named tasks to all slots is a permutation of the
// slots. Its inverse is uniform too. Names refer to slot numbers.
fn slots(head: &str, rest: &str) -> Option<Declaration> {
    let (n, body) = head.split_once(" tasks ")?;
    let (alphabet, span) = body
        .strip_suffix(" in uniformly random order")?
        .split_once(" occupy slots ")?;
    let (lo, hi) = interval(span)?;
    let names = if let Some((a, b)) = alphabet.split_once(" through ") {
        if a.len() != 1 || b.len() != 1 {
            return None;
        }
        let (a, b) = (a.as_bytes()[0], b.as_bytes()[0]);
        if a > b || !(a..=b).all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        (a..=b)
            .map(|c| char::from(c).to_string())
            .collect::<Vec<_>>()
    } else {
        read::names(alphabet)?
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    let ids = names.iter().map(String::as_str).collect::<Vec<_>>();
    if ids.len() != read::number(n)? || hi.abs_diff(lo) as usize != ids.len() - 1 {
        return None;
    }
    let sample = Sample {
        count: ids.len(),
        domain: range((lo, hi)),
        sampling: Some(Sampling::Draw),
    };
    let slot = |s: &str| {
        let i = ids.iter().position(|&id| id == s)? + 1;
        Some(format!("x({i})"))
    };
    let mut tests = vec![];
    let ask = if let Some(s) = read::prefix(rest, &["condition on "]) {
        let (facts, ask) = s.split_once(". ")?;
        for fact in facts.split(", ") {
            let (before, after) = fact
                .strip_prefix("and ")
                .unwrap_or(fact)
                .split_once(" preceding ")?;
            let group = before.strip_suffix(" both");
            let first = read::names(group.unwrap_or(before))?;
            if group.is_some() && first.len() != 2 {
                return None;
            }
            let last = read::names(after)?;
            for a in first {
                for b in &last {
                    tests.push(Constraint::Formula(format!("{}<{}", slot(a)?, slot(b)?)));
                }
            }
        }
        ask
    } else {
        rest
    };
    let Some(definition) = read::prefix(ask, &["let "]) else {
        return observe(sample, &ids, tests, ask);
    };
    let (definition, ask) = definition.split_once(". ")?;
    let (name, expr) = definition.split_once(" be the ")?;
    if name.len() != 1 || !name.as_bytes()[0].is_ascii_alphabetic() || ids.contains(&name) {
        return None;
    }
    let endpoint = |s: &str| {
        let s = s.strip_prefix("the ").unwrap_or(s);
        let (op, group) = if let Some(g) = s.strip_prefix("earlier of ") {
            ("min", g)
        } else if let Some(g) = s.strip_prefix("later of ") {
            ("max", g)
        } else {
            return slot(s);
        };
        let (a, b) = group.split_once(" and ")?;
        Some(format!("{op}({},{})", slot(a)?, slot(b)?))
    };
    // Ties have one inclusive position, zero interior positions and
    // distance zero. Only subtraction preserves orientation.
    let span = if let Some(spec) = expr.strip_prefix("number of slots from ") {
        let (a, b) = spec
            .strip_suffix(", including both endpoints")?
            .split_once(" to ")?;
        format!("(abs({}-{})+1)", endpoint(b)?, endpoint(a)?)
    } else if let Some(spec) = expr.strip_prefix("number of slots strictly between ") {
        let (a, b) = spec.split_once(" and ")?;
        format!("max(0,abs({}-{})-1)", slot(a)?, slot(b)?)
    } else if let Some(spec) = expr.strip_prefix("absolute difference between the positions of ") {
        let (a, b) = spec.split_once(" and ")?;
        format!("abs({}-{})", slot(a)?, slot(b)?)
    } else {
        let (a, b) = expr
            .strip_prefix("position of ")?
            .split_once(" minus the position of ")?;
        format!("({}-{})", slot(a)?, slot(b)?)
    };
    let ask = read::prefix(ask, &["find the ", "what is the "])?;
    let ask = if tests.is_empty() {
        ask
    } else {
        ask.strip_prefix("conditional ").unwrap_or(ask)
    };
    let expr = read::prefix(ask, &["expectation of ", "expected value of "])?;
    let tail = expr.strip_prefix(name)?;
    let suffix = match tail {
        "" => "",
        " squared" | "^2" => "^2",
        " cubed" | "^3" => "^3",
        _ => return None,
    };
    Some(sample.declaration(tests, Goal::Expectation(format!("{span}{suffix}"))))
}

// Distinct scores identify the people. Each panel has its own pick
// binder. The two samples are allowed to overlap before conditioning.
fn panels(head: &str, rest: &str) -> Option<Declaration> {
    let (k, body) = read::prefix(head, &["two panels independently choose uniform "])?
        .split_once("-person subsets of ")?;
    let (n, span) = body.split_once(" people with distinct scores ")?;
    let (lo, hi) = interval(span)?;
    let k = read::number(k)?;
    let n = read::number(n)?;
    if k == 0 || k > n || k > super::compile::AXES / 2 || hi.abs_diff(lo) as usize != n - 1 {
        return None;
    }
    let sample = Sample {
        count: k,
        domain: range((lo, hi)),
        sampling: Some(Sampling::Pick),
    };
    let (facts, ask) = rest.split_once(". ")?;
    let total = |id: &str| format!("sum(i in 1..{k}: {id}(i))");
    // Comparing doubled medians avoids division at even sample sizes.
    let median = |id: &str| format!("({id}({})+{id}({}))", k.div_ceil(2), k / 2 + 1);
    let mut tests = vec![];
    for fact in facts.to_ascii_lowercase().split(" and ") {
        let s = fact.strip_prefix("the two ")?;
        let test = if let Some(t) = s.strip_prefix("score totals differ by ") {
            let (op, v) = bound(t)?;
            format!("abs({}-{}){op}{v}", total("x"), total("y"))
        } else {
            let op = match s {
                "panels have different median scores" => "!=",
                "panels have the same median score" => "=",
                _ => return None,
            };
            format!("{}{op}{}", median("x"), median("y"))
        };
        tests.push(Constraint::Formula(test));
    }
    let ask = read::prefix(
        ask,
        &[
            "what is the conditional probability that ",
            "find the conditional probability that ",
        ],
    )?;
    let event = match ask {
        "the panels have no member in common" | "the panels are disjoint" => {
            let ids = ["x", "y"]
                .into_iter()
                .flat_map(|id| (1..=k).map(move |i| format!("{id}({i})")))
                .collect::<Vec<_>>();
            format!("all_different({})", ids.join(","))
        }
        "the first panel has a greater total score" => format!("{}>{}", total("x"), total("y")),
        _ => return None,
    };
    let mut d = sample.declaration(tests, Goal::Probability(event));
    d.unknowns.insert("y".into(), d.unknowns["x"].clone());
    Some(d)
}

pub(super) fn infer(head: &str, rest: &str) -> Option<Declaration> {
    if let Some((sample, ids)) = draw(head) {
        return observe(sample, &ids, vec![], rest);
    }
    if let Some((sample, ids, condition)) = permutation(head) {
        let mut tests = vec![];
        if let Some(s) = condition {
            if s.starts_with("for each fixed spacing ") {
                tests = separations(ids.len(), s)?;
            } else {
                for fact in s.split(" and ") {
                    tests.push(Constraint::Formula(event(&sample, &ids, fact)?));
                }
            }
        }
        return observe(sample, &ids, tests, rest);
    }
    slots(head, rest).or_else(|| panels(head, rest))
}
