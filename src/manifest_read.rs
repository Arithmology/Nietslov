//! Recover a scalar declaration from the entire question. The language
//! is intentionally closed. An unconsumed word, ambiguous product or
//! unsupported qualification leaves the original statement to the reader.
use super::*;
#[path = "manifest_aggregates.rs"]
mod aggregates;
#[path = "manifest_arithmetic.rs"]
mod arithmetic;
#[path = "manifest_arrays.rs"]
mod arrays;
#[path = "manifest_coordinates.rs"]
mod coordinates;
#[path = "manifest_euclidean.rs"]
mod euclidean;
#[path = "manifest_functions.rs"]
mod functions;
#[path = "manifest_identity.rs"]
pub(super) mod identity;
#[path = "manifest_integers.rs"]
mod integers;
#[path = "manifest_matrix_read.rs"]
mod matrices;
#[path = "manifest_measurements.rs"]
mod measurements;
#[path = "manifest_moments.rs"]
mod moments;
#[path = "manifest_neighbors.rs"]
mod neighbors;
#[path = "manifest_networks.rs"]
mod networks;
#[path = "manifest_power_series.rs"]
pub(super) mod series;
#[path = "manifest_sums.rs"]
mod sums;
#[path = "manifest_transitions.rs"]
mod transitions;

pub(super) fn prefix<'a>(s: &'a str, choices: &[&str]) -> Option<&'a str> {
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

fn words(s: &str) -> Option<String> {
    (s.len() <= 4096).then(|| s.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub(super) fn normalize(s: &str) -> Option<String> {
    symbols(&words(s)?)
}

fn symbols(s: &str) -> Option<String> {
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
            'ʲ' => out.push_str("^j"),
            '’' => out.push(char::from(39)),
            '′' => out.push(char::from(39)),
            '−' => out.push('-'),
            '×' | '·' => out.push('*'),
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '≠' => out.push_str("!="),
            x if x.is_ascii() => out.push(x),
            _ => return None,
        }
    }
    if out.ends_with(['.', '?']) {
        out.pop();
    }
    Some(out)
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

pub(super) fn names(s: &str) -> Option<Vec<&str>> {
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
    if positive.is_none() && nonnegative.is_none() {
        if let Some(rest) = prefix(
            body,
            &[
                "rational numbers ",
                "rational number ",
                "rationals ",
                "rational ",
            ],
        ) {
            return Some((rest, "rational", nonzero.is_some()));
        }
    }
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

fn family(n: usize, kind: &str) -> Unknown {
    Unknown::Object(Object::Function {
        from: Axes::One(format!("1..{n}")),
        to: Domain::Named(kind.into()),
        sampling: None,
    })
}

pub(super) fn scalars(ids: &[&str], kind: &str, nonzero: bool) -> Declaration {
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
pub(super) fn formula(d: &Declaration, s: &str) -> Option<String> {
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
                Some(Unknown::Object(
                    Object::Polynomial { .. } | Object::Series { .. }
                ))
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
            if blank
                && !(last.is_ascii_digit()
                    && d.unknowns
                        .values()
                        .any(|u| matches!(u, Unknown::Object(Object::Series { .. }))))
            {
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
        "sum of squares" | "squared norm" | "sum of cubes" => {
            let p = if kind.ends_with("cubes") { 3 } else { 2 };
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
    if s.starts_with("sums of ") {
        return aggregates::powers(d, s);
    }
    // A named family of equations is descriptive only when the text
    // also supplies the individual relations in full.
    let s = prefix(s, &["the "])
        .and_then(|tail| {
            let tail = optional(tail, &["following ", "alternating "]);
            let tail = optional(tail, &["exchange ", "polynomial ", "linear "]);
            prefix(tail, &["relations ", "equations "])
        })
        .unwrap_or(s);
    for row in s.replace(", and ", ",").replace(" and ", ",").split(',') {
        let row = optional(row.trim(), &["checksum ", "calibration checksum "]);
        let x = aggregate(d, row)
            .or_else(|| arithmetic::test(d, row))
            .or_else(|| formula(d, row))?;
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
            "full set of possible values of ",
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
    if let Some(result) = aggregates::expression(d, optional(expr, &["the "])) {
        d.goal = goal(result);
        return Some(());
    }
    let expr = if let Some(product) = expr.strip_prefix("product ") {
        // A named product lists its factors explicitly and exactly once.
        if product.len() != d.unknowns.len() || !d.unknowns.keys().all(|id| product.contains(id)) {
            return None;
        }
        product
    } else {
        expr
    };
    d.goal = goal(formula(d, expr)?);
    Some(())
}

fn declared(s: &str) -> Option<Declaration> {
    let s = optional(s, &["for ", "among ", "let "]);
    let count = s
        .split_once(' ')
        .and_then(|(n, rest)| Some((number(n)?, rest)));
    let group = optional(
        optional(s, &["a ", "an "]),
        &["unknown ", "hidden ", "lost "],
    )
    .split_once(" of ")
    .and_then(|(label, rest)| Some((tuple_size(&format!("{label}s"))?, rest)));
    let count = count.or(group);
    let body = count.map_or(s, |(_, rest)| rest);
    let distinct = prefix(body, &["distinct "]);
    let (body, kind, nonzero) = domain(distinct.unwrap_or(body))?;
    let body = optional(body, &["readings ", "entries ", "measurements "]);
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
            ". They satisfy ",
        ],
    )?;
    let (fields, interval) = match fields.split_once(" each ").or_else(|| {
        let (ids, _) = fields.split_once(" between ")?;
        Some((ids, fields[ids.len()..].trim_start()))
    }) {
        Some((ids, bounds)) if kind == "integer" && !nonzero => {
            let (lo, hi) = if let Some(span) = bounds.strip_prefix("range from ") {
                span.split_once(" through ")?
            } else {
                bounds
                    .strip_prefix("between ")?
                    .strip_suffix(" inclusive")?
                    .split_once(" and ")?
            };
            let (lo, hi) = (lo.parse::<i32>().ok()?, hi.parse::<i32>().ok()?);
            if lo > hi {
                return None;
            }
            (
                optional(ids, &["settings ", "variables "]),
                Some(format!("{lo}..{hi}")),
            )
        }
        _ => (fields, None),
    };
    let ids = names(fields)?;
    if count.is_some_and(|(n, _)| n != ids.len()) {
        return None;
    }
    let (rows, _) = split(rest, &[". ", "; ", ", find ", ", determine ", ", what is "])?;
    let mut d = scalars(&ids, interval.as_deref().unwrap_or(kind), nonzero);
    if distinct.is_some() {
        if interval.is_none() || ids.len() < 2 {
            return None;
        }
        d.constraints.push(Constraint::Formula(format!(
            "all_different({})",
            ids.join(",")
        )));
    }
    conditions(&mut d, rows)?;
    let next = rest[rows.len()..].trim_start_matches(['.', ',', ';', ' ']);
    conclusion(&mut d, next)?;
    Some(d)
}

fn tuple_size(arity: &str) -> Option<usize> {
    let n = match arity {
        "pairs" => 2,
        "triples" => 3,
        "quadruples" => 4,
        "quintuples" => 5,
        "sextuples" => 6,
        _ => number(arity.strip_suffix("-tuples")?)?,
    };
    (1..=16).contains(&n).then_some(n)
}

// A single monotone chain fixes the roles of the variables. Commas
// belong to a number only inside a single bound, in groups of three.
fn ordered_chain(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["how many ", "count the ", "count "])?;
    let (s, kind, nz) = domain(optional(s, &["ordered "]))?;
    if !matches!(kind, "integer" | "natural" | "positive_integer") {
        return None;
    }
    let (arity, body) = s.split_once(' ')?;
    let n = tuple_size(arity)?;
    let (mut chain, rest) = split(body, &[" satisfy ", " satisfying "])?;
    let direction = chain.chars().find(|&c| c == '<' || c == '>')?;
    let mut ids = Vec::new();
    let mut tests = Vec::new();
    let mut previous = None;
    loop {
        let (atom, tail) = chain
            .split_once(direction)
            .map_or((chain, None), |(a, b)| (a, Some(b)));
        let atom = atom.trim();
        let value = if atom.len() == 1 && atom.as_bytes()[0].is_ascii_alphabetic() {
            if ids.contains(&atom) {
                return None;
            }
            ids.push(atom);
            atom.to_owned()
        } else {
            if previous.is_some() && tail.is_some() {
                return None;
            }
            if atom.contains(',') {
                let mut groups = atom.strip_prefix('-').unwrap_or(atom).split(',');
                if !(1..=3).contains(&groups.next()?.len())
                    || !groups.all(|x| x.len() == 3 && x.bytes().all(|c| c.is_ascii_digit()))
                {
                    return None;
                }
            }
            atom.replace(',', "").parse::<i32>().ok()?.to_string()
        };
        if let Some(lhs) = previous.take() {
            tests.push(Constraint::Formula(format!("{lhs}{value}")))
        }
        let Some(next) = tail else { break };
        let (eq, rhs) = next.strip_prefix('=').map_or(("", next), |x| ("=", x));
        previous = Some(format!("{value}{direction}{eq}"));
        chain = rhs;
    }
    if ids.len() != n {
        return None;
    }
    let mut d = scalars(&ids, kind, nz);
    d.constraints.extend(tests);
    conditions(&mut d, rest)?;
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
    let n = tuple_size(arity)?;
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
        .or_else(|| right.strip_suffix("? Repetitions are allowed"))
        .unwrap_or(right);
    if let Some(d) = aggregates::anonymous(n, kind, right) {
        return Some(d);
    }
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
    if let Some(d) = euclidean::extremum(goal, body) {
        return Some(d);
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
    let text = words(text)?;
    if let Some(s) = prefix(&text, &["for permutations "]) {
        return compile::permutations::infer(s);
    }
    let s = match symbols(&text) {
        Some(s) => s,
        None => return euclidean::subscripts(&text).or_else(|| measurements::subscripted(&text)),
    };
    arithmetic::infer(&s)
        .or_else(|| functions::infer(&s))
        .or_else(|| identity::infer(&s))
        .or_else(|| declared(&s))
        .or_else(|| tuples(&s))
        .or_else(|| integers::infer(&s))
        .or_else(|| ordered_chain(&s))
        .or_else(|| extremum(&s))
        .or_else(|| roots(&s))
        .or_else(|| coordinates::infer(&s))
        .or_else(|| euclidean::infer(&s))
        .or_else(|| matrices::infer(&s))
        .or_else(|| arrays::infer(&s))
        .or_else(|| measurements::infer(&s))
        .or_else(|| sums::infer(&s))
        .or_else(|| moments::infer(&s))
        .or_else(|| neighbors::infer(&s))
        .or_else(|| transitions::infer(&s))
        .or_else(|| networks::infer(&s))
        .or_else(|| series::infer(&s))
}
