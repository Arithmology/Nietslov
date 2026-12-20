//! Recover a scalar declaration from the entire question. The language
//! is intentionally closed. An unconsumed word, ambiguous product or
//! unsupported qualification leaves the original statement to the reader.
use super::*;
#[path = "manifest_functions.rs"]
mod functions;

fn prefix<'a>(s: &'a str, choices: &[&str]) -> Option<&'a str> {
    choices.iter().find_map(|x| {
        s.get(..x.len())?
            .eq_ignore_ascii_case(x)
            .then(|| s[x.len()..].trim_start())
    })
}
fn optional<'a>(s: &'a str, choices: &[&str]) -> &'a str {
    prefix(s, choices).unwrap_or(s)
}
fn split<'a>(s: &'a str, choices: &[&str]) -> Option<(&'a str, &'a str)> {
    choices
        .iter()
        .filter_map(|x| s.split_once(x))
        .min_by_key(|(a, _)| a.len())
        .map(|(a, b)| (a.trim(), b.trim()))
}

pub(super) fn normalize(s: &str) -> Option<String> {
    if s.len() > 4096 {
        return None;
    }
    let mut out = String::new();
    let mut exponent = false;
    for c in s.chars() {
        if let Some(i) = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|v| v == c) {
            if !exponent {
                out.push('^')
            }
            out.push((b'0' + i as u8) as char);
            exponent = true;
            continue;
        }
        exponent = false;
        match c {
            '−' => out.push('-'),
            '×' | '·' => out.push('*'),
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '≠' => out.push_str("!="),
            x if x.is_ascii() => out.push(x),
            _ => return None,
        }
    }
    let text = out.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(text.strip_suffix(['.', '?']).unwrap_or(&text).to_owned())
}

pub(super) fn number(s: &str) -> Option<usize> {
    [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ]
    .iter()
    .position(|x| x.eq_ignore_ascii_case(s))
    .or_else(|| s.parse().ok())
}

fn names(s: &str) -> Option<Vec<&str>> {
    let mut names = vec![];
    for id in s.split(',').flat_map(|x| x.split(" and ")).map(str::trim) {
        if id.len() != 1 || !id.as_bytes()[0].is_ascii_alphabetic() || names.contains(&id) {
            return None;
        }
        names.push(id);
    }
    (!names.is_empty()).then_some(names)
}

fn domain(s: &str) -> Option<(&str, &str, bool)> {
    let mut body = optional(s, &["a ", "an "]);
    let positive = prefix(body, &["strictly positive ", "positive "]);
    let nonnegative = prefix(body, &["nonnegative "]);
    let nonzero = prefix(body, &["nonzero "]);
    body = positive.or(nonnegative).or(nonzero).unwrap_or(body);
    if let Some(rest) = prefix(body, &["real numbers ", "real number ", "reals ", "real "]) {
        Some((
            rest,
            if positive.is_some() {
                "positive"
            } else if nonnegative.is_some() {
                "nonnegative"
            } else {
                "real"
            },
            nonzero.is_some(),
        ))
    } else {
        let rest = prefix(body, &["integers ", "integer "])?;
        Some((
            rest,
            if positive.is_some() {
                "positive_integer"
            } else if nonnegative.is_some() {
                "natural"
            } else {
                "integer"
            },
            nonzero.is_some(),
        ))
    }
}

fn scalars(ids: &[&str], kind: &str, nonzero: bool) -> Declaration {
    let unknowns = ids
        .iter()
        .map(|&id| (id.to_owned(), Unknown::Scalar(Domain::Named(kind.into()))))
        .collect();
    let constraints = if nonzero {
        ids.iter()
            .map(|x| Constraint::Formula(format!("{x}!=0")))
            .collect()
    } else {
        vec![]
    };
    Declaration {
        version: 1,
        statement: None,
        given: Names::new(),
        unknowns,
        constraints,
        goal: Goal::Count("all".into()),
    }
}

// Standard juxtaposition is unambiguous only for declared single letters.
// Do not join space-separated words or accept prose as an expression.
fn formula(d: &Declaration, s: &str) -> Option<String> {
    let s = s.trim();
    let mut out = String::new();
    let mut last = ' ';
    let mut blank = false;
    let mut depth = 0usize;
    for c in s.chars() {
        if c == ' ' {
            blank = true;
            continue;
        }
        if c == char::from(39)
            && matches!(
                d.unknowns.get(&last.to_string()),
                Some(Unknown::Object(Object::Polynomial { .. }))
            )
        {
            out.push(c);
            continue;
        }
        let atom = last.is_ascii_alphanumeric() || last == ')';
        if c.is_ascii_alphabetic()
            && !d.unknowns.contains_key(&c.to_string())
            && !d.given.contains_key(&c.to_string())
        {
            return None;
        }
        if c == '(' {
            depth += 1
        }
        if c == ')' {
            depth = depth.checked_sub(1)?
        }
        if depth > 16 || !(c.is_ascii_alphanumeric() || "()+-*/^=<>!".contains(c)) {
            return None;
        }
        let is_call = c == '('
            && (matches!(d.unknowns.get(&last.to_string()), Some(Unknown::Object(_)))
                || matches!(d.given.get(&last.to_string()), Some(Given::Map { .. })));
        if atom && (c.is_ascii_alphabetic() || c == '(') && !is_call {
            if blank {
                return None;
            }
            out.push('*');
        }
        if atom && c.is_ascii_digit() && (!last.is_ascii_digit() || blank) {
            return None;
        }
        out.push(c);
        last = c;
        blank = false;
    }
    (depth == 0 && !out.is_empty()).then_some(out)
}

fn aggregate(d: &Declaration, s: &str) -> Option<String> {
    let (kind, n) = split(s, &[" is ", " equals ", " equal to "]).or_else(|| s.rsplit_once(' '))?;
    let ids = d.unknowns.keys();
    let lhs = match kind {
        "sum" | "total" => ids.cloned().collect::<Vec<_>>().join("+"),
        "product" => ids.cloned().collect::<Vec<_>>().join("*"),
        "sum of squares" | "sum of cubes" => {
            let p = if kind.ends_with("squares") { 2 } else { 3 };
            ids.map(|x| format!("{x}^{p}"))
                .collect::<Vec<_>>()
                .join("+")
        }
        "sum of pairwise products" => {
            let mut terms = vec![];
            for (i, x) in ids.enumerate() {
                for y in d.unknowns.keys().take(i) {
                    terms.push(format!("{y}*{x}"));
                }
            }
            terms.join("+")
        }
        _ => return None,
    };
    let n = number(n).map(|v| v.to_string()).or_else(|| formula(d, n))?;
    Some(format!("{lhs}={n}"))
}

fn conditions(d: &mut Declaration, s: &str) -> Option<()> {
    for row in s.replace(", and ", ",").replace(" and ", ",").split(',') {
        let x = aggregate(d, row.trim()).or_else(|| formula(d, row))?;
        d.constraints.push(Constraint::Formula(x));
    }
    Some(())
}

type Objective = fn(String) -> Goal;

fn objective(s: &str) -> Option<(Objective, &str)> {
    let query = prefix(
        s,
        &[
            "what is ",
            "compute ",
            "calculate ",
            "find ",
            "determine ",
            "evaluate ",
        ],
    )?;
    let s = optional(query, &["the "]);
    let s = optional(s, &["exact "]);
    let s = optional(s, &["global "]);
    let extremum = if let Some(rest) = prefix(s, &["minimum ", "least ", "smallest "]) {
        Some((Goal::Minimum as Objective, rest))
    } else {
        prefix(s, &["maximum ", "greatest ", "largest "])
            .map(|rest| (Goal::Maximum as Objective, rest))
    };
    if let Some((goal, rest)) = extremum {
        return Some((
            goal,
            optional(optional(rest, &["possible "]), &["value of ", "of "]),
        ));
    }
    if let Some(expr) = prefix(
        s,
        &[
            "set of all possible values of ",
            "all possible values of ",
            "every possible value of ",
        ],
    ) {
        return Some((Goal::Image, expr));
    }
    Some((Goal::Find, optional(s, &["value of "])))
}

fn conclusion(d: &mut Declaration, question: &str) -> Option<()> {
    let (goal, expr) = objective(question)?;
    d.goal = goal(formula(d, expr)?);
    Some(())
}

fn declared(s: &str) -> Option<Declaration> {
    let s = optional(s, &["for ", "among ", "let "]);
    let count = s
        .split_once(' ')
        .and_then(|(n, rest)| Some((number(n)?, rest)));
    let (body, kind, nonzero) = domain(count.map_or(s, |(_, rest)| rest))?;
    let (fields, rest) = split(
        body,
        &[
            " have ",
            " has ",
            " satisfy ",
            " satisfies ",
            ", suppose ",
            " with ",
            " obey ",
        ],
    )?;
    let ids = names(fields)?;
    if count.is_some_and(|(n, _)| n != ids.len()) {
        return None;
    }
    let (rows, _) = split(rest, &[". ", "; ", ", find ", ", determine ", ", what is "])?;
    let mut d = scalars(&ids, kind, nonzero);
    conditions(&mut d, rows)?;
    let next = rest[rows.len()..].trim_start_matches(['.', ',', ';', ' ']);
    conclusion(&mut d, next)?;
    Some(d)
}

// Counts require explicit order. The equation reader counts assignments,
// so an unrestricted variable can never disappear from the request.
fn tuples(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &["how many ordered ", "count the ordered ", "count ordered "],
    )?;
    let (left, right) = split(s, &[" satisfy ", " satisfying ", " have "])?;
    let left = left.strip_suffix(", allowing repetitions,").unwrap_or(left);
    let mut list = None;
    let head = if let Some((head, args)) = left.split_once(" (") {
        list = Some(names(args.strip_suffix(')')?)?);
        head
    } else {
        left
    };
    let (arity, kind) = if let Some((arity, kind)) = head.split_once(" of ") {
        (arity, kind)
    } else {
        let (kind, arity) = head.rsplit_once(' ')?;
        (arity, kind)
    };
    let n = match arity {
        "pairs" => 2,
        "triples" => 3,
        "quadruples" => 4,
        "quintuples" => 5,
        "sextuples" => 6,
        _ => number(arity.strip_suffix("-tuples")?)?,
    };
    if !(1..=16).contains(&n) {
        return None;
    }
    let kind = match kind {
        "positive integers" | "positive integer" => "positive_integer",
        "nonnegative integers" | "nonnegative integer" => "natural",
        _ => return None,
    };
    if let Some(ids) = list {
        if n != ids.len() {
            return None;
        }
        let mut d = scalars(&ids, kind, false);
        conditions(&mut d, right)?;
        return Some(d);
    }
    let right = right
        .strip_suffix(". Entries may repeat")
        .or_else(|| right.strip_suffix("? Entries may repeat"))
        .unwrap_or(right);
    let (expression, total) = split(right, &[" summing to ", " sum to "])?;
    let term = match expression {
        "reciprocals" => "1/x(j)",
        "squares" => "x(j)^2",
        "entries" => "x(j)",
        _ => return None,
    };
    let mut d = scalars(&[], kind, false);
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("1..{n}")),
            to: Domain::Named(kind.into()),
            sampling: None,
        }),
    );
    d.constraints.push(Constraint::Formula(format!(
        "sum(j in 1..{n}: {term})={}",
        number(total)?
    )));
    Some(d)
}

fn extremum(s: &str) -> Option<Declaration> {
    let (goal, body) = objective(s)?;
    if !matches!(goal(String::new()), Goal::Minimum(_) | Goal::Maximum(_)) {
        return None;
    }
    if let Some((expr, scope)) = body.split_once(" over ") {
        let (scope, facts) = split(scope, &[" subject to ", " satisfying ", " with "])?;
        let (ids, kind, nonzero) = domain(scope)?;
        let mut d = scalars(&names(ids)?, kind, nonzero);
        conditions(&mut d, facts)?;
        d.goal = goal(formula(&d, expr)?);
        return Some(d);
    }
    let (scope, facts) = split(body, &[" for which ", " such that "])?;
    let (target, kind, nz) = domain(scope)?;
    let (eq, extra) = split(facts, &[" with ", " for ", " has a "])?;
    let further = extra.replace(" solution ", " ");
    let (other, domain2, other_nz) = domain(&further).or_else(|| {
        let names = extra.strip_suffix(" positive integers")?;
        Some((names, "positive_integer", false))
    })?;
    if kind != domain2 || nz != other_nz || names(target)?.len() != 1 {
        return None;
    }
    let mut ids = names(other)?;
    if ids.contains(&target) {
        return None;
    }
    ids.push(target);
    let mut d = scalars(&ids, kind, nz);
    conditions(&mut d, eq)?;
    d.goal = goal(target.to_owned());
    Some(d)
}

fn roots(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &["find all real roots of ", "determine the real roots of "],
    )?;
    let s = s.strip_suffix(", in exact radical form").unwrap_or(s);
    let x = s.chars().find(char::is_ascii_alphabetic)?.to_string();
    let mut d = scalars(&[&x], "real", false);
    conditions(&mut d, s)?;
    d.goal = Goal::Solve(x);
    Some(d)
}

pub(super) fn infer(text: &str) -> Option<Declaration> {
    let s = normalize(text)?;
    functions::infer(&s)
        .or_else(|| declared(&s))
        .or_else(|| tuples(&s))
        .or_else(|| extremum(&s))
        .or_else(|| roots(&s))
}
