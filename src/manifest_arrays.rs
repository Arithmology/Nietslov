//! Recover ordered lines of a finite array. Named cells remain the
//! original unknowns. Row shape determines which cells share a column.
use super::*;

type Rows<'a> = Vec<Vec<&'a str>>;

fn line(d: &mut Declaration, predicate: &str, entries: &[&str]) {
    if entries.len() > 1 {
        d.constraints.push(Constraint::Formula(format!(
            "{predicate}({})",
            entries.join(",")
        )));
    }
}

fn lines(d: &mut Declaration, rows: &Rows<'_>, across: &str, down: &str) {
    for row in rows {
        line(d, across, row);
    }
    for j in 0..rows[0].len() {
        let col = rows
            .iter()
            .filter_map(|row| row.get(j).copied())
            .collect::<Vec<_>>();
        line(d, down, &col);
    }
}

pub(super) fn named(rows: &[Vec<&str>], domain: Domain) -> Option<Declaration> {
    let ids = rows.iter().flatten().copied().collect::<Vec<_>>();
    let mut d = scalars(&ids, "integer", false);
    if d.unknowns.len() != ids.len() {
        return None;
    }
    for x in d.unknowns.values_mut() {
        *x = Unknown::Scalar(domain.clone());
    }
    Some(d)
}

fn order(s: &str) -> Option<&'static str> {
    Some(match s {
        "weakly increasing" | "nondecreasing" => "nondecreasing",
        "weakly decreasing" | "nonincreasing" => "nonincreasing",
        "strictly increasing" => "strictly_increasing",
        "strictly decreasing" => "strictly_decreasing",
        _ => return None,
    })
}

pub(super) fn groups(s: &str) -> Option<Rows<'_>> {
    s.strip_prefix('(')?
        .strip_suffix(')')?
        .split("),(")
        .map(names)
        .collect()
}

fn question(d: &mut Declaration, s: &str) -> Option<()> {
    if s.eq_ignore_ascii_case("how many such arrays are there") {
        return Some(());
    }
    let ask = prefix(
        s,
        &[
            "compute the ",
            "determine the ",
            "find the ",
            "what is the ",
        ],
    )?;
    d.goal = if let Some(expr) = ask.strip_prefix("sum of ") {
        Goal::Sum(formula(d, expr.strip_suffix(" over these arrays")?)?)
    } else {
        Goal::Expectation(formula(d, prefix(ask, &["mean of ", "expectation of "])?)?)
    };
    Some(())
}

fn aligned(body: &str) -> Option<Declaration> {
    let (widths, rest) = body.split_once(" with rows ")?;
    let widths = widths
        .split(',')
        .map(|s| number(s.trim()))
        .collect::<Option<Vec<_>>>()?;
    let (cells, rest) = rest.split_once(". Entries lie in {")?;
    let rows = groups(cells)?;
    if rows.iter().map(Vec::len).ne(widths.iter().copied())
        || widths.windows(2).any(|p| p[0] < p[1])
    {
        return None;
    }
    let (domain, rest) = rest.split_once("}. Rows are ")?;
    let (across, rest) = rest.split_once(" and columns ")?;
    let (down, rest) = rest.split_once(" downwards. ")?;
    let mut d = named(&rows, sampling::set(domain)?)?;
    lines(&mut d, &rows, order(across)?, order(down)?);
    let ask = if let Some(s) = prefix(rest, &["keep arrays with "]) {
        let (facts, ask) = s.split_once(". ")?;
        conditions(&mut d, optional(facts, &["entry "]))?;
        ask
    } else {
        rest
    };
    question(&mut d, ask)?;
    Some(d)
}

fn partitions(body: &str) -> Option<Declaration> {
    let (shape, rest) = body.split_once(" box have rows ")?;
    let (n, shape) = shape.split_once(" by ")?;
    let (m, h) = shape.split_once(" by ")?;
    let (n, m, h) = (number(n)?, number(m)?, number(h)?);
    let (cells, rest) = rest.split_once(" of integers from 0 to ")?;
    let (limit, rest) = rest.split_once(", weakly decreasing rightwards and downwards. ")?;
    let rows = groups(cells)?;
    if rows.len() != n
        || rows.iter().any(|r| r.len() != m)
        || number(limit)? != h
        || h > i32::MAX as usize
    {
        return None;
    }
    let mut d = named(&rows, Domain::Named(format!("0..{h}")))?;
    lines(&mut d, &rows, "nonincreasing", "nonincreasing");
    let ask = if let Some(s) = prefix(rest, &["among those of volume "]) {
        let (v, ask) = s.split_once(", ")?;
        let volume = aggregate(&d, &format!("sum {}", number(v)?))?;
        d.constraints.push(Constraint::Formula(volume));
        ask
    } else {
        rest
    };
    if let Some(text) = ask.strip_suffix(" with each plane partition equally likely") {
        question(&mut d, text)?;
        if !matches!(d.goal, Goal::Expectation(_)) {
            return None;
        }
    } else {
        question(&mut d, ask)?;
    }
    Some(d)
}

fn triangle(body: &str) -> Option<Declaration> {
    let (base, rest) = body.split_once(". Its remaining rows from bottom to top are ")?;
    let (s, ask) =
        rest.split_once(". Each entry is between the two entries below it, endpoints included. ")?;
    let bottom = base.split(',').map(str::trim).collect::<Vec<_>>();
    let values = bottom
        .iter()
        .map(|x| x.parse::<i32>().ok())
        .collect::<Option<Vec<_>>>()?;
    let mut rows = vec![];
    for group in s.split(',') {
        let row = group.split('<').map(str::trim).collect::<Vec<_>>();
        if row
            .iter()
            .any(|x| x.len() != 1 || !x.as_bytes()[0].is_ascii_alphabetic())
        {
            return None;
        }
        rows.push(row);
    }
    if bottom.len() != rows.len() + 1 || values.windows(2).any(|p| p[0] >= p[1]) {
        return None;
    }
    let mut d = named(&rows, Domain::Named("integer".into()))?;
    // In two increasing rows, inclusive interlacing is exactly weak
    // order of the alternating entries, starting and ending below.
    let mut below = &bottom;
    for row in &rows {
        if row.len() + 1 != below.len() {
            return None;
        }
        line(&mut d, "strictly_increasing", row);
        let mut both = vec![below[0]];
        for (&x, &y) in row.iter().zip(&below[1..]) {
            both.extend([x, y]);
        }
        line(&mut d, "nondecreasing", &both);
        below = row;
    }
    question(&mut d, ask)?;
    matches!(d.goal, Goal::Expectation(_)).then_some(d)
}

// A line containing every alphabet member exactly once is equivalent
// to pairwise distinct entries only when the two sizes agree.
fn symbols(body: &str) -> Option<Declaration> {
    let (shape, rest) = body.split_once(" arrays of symbols ")?;
    let (r, c) = shape.split_once(" by ")?;
    let (rows, columns) = (number(r)?, number(c)?);
    if !(1..=compile::AXES).contains(&rows.saturating_mul(columns)) {
        return None;
    }
    let rest = rest
        .strip_suffix("? Rows, columns and symbols are labeled")
        .unwrap_or(rest);
    let (span, across, down, exact) = if let Some((span, rules)) = rest.split_once(" have ") {
        if let Some((a, b)) = rules.split_once(" entries in each row and ") {
            let rule = |s: &str| {
                if s == "pairwise distinct" {
                    Some("all_different")
                } else {
                    order(s)
                }
            };
            (
                span,
                rule(a)?,
                rule(b.strip_suffix(" entries in each column")?)?,
                false,
            )
        } else {
            let (a, b) = rules.split_once(" rows and ")?;
            (span, order(a)?, order(b.strip_suffix(" columns")?)?, false)
        }
    } else {
        let span = rest.strip_suffix(" contain each symbol once per row and once per column")?;
        (span, "all_different", "all_different", true)
    };
    let (lo, hi) = span.split_once(" through ")?;
    let (lo, hi) = (lo.parse::<i32>().ok()?, hi.parse::<i32>().ok()?);
    let alphabet = i64::from(hi) - i64::from(lo) + 1;
    if alphabet <= 0 || exact && (rows != columns || rows as i64 != alphabet) {
        return None;
    }
    let mut d = scalars(&[], "integer", false);
    d.unknowns.insert(
        "A".into(),
        Unknown::Object(Object::Matrix {
            rows,
            columns,
            domain: Domain::Named(format!("{lo}..{hi}")),
            symmetric: false,
        }),
    );
    for (count, len, rule, transpose) in
        [(rows, columns, across, false), (columns, rows, down, true)]
    {
        if len < 2 {
            continue;
        }
        let entries = (1..=len)
            .map(|k| {
                if transpose {
                    format!("A({k},i)")
                } else {
                    format!("A(i,{k})")
                }
            })
            .collect::<Vec<_>>();
        d.constraints.push(Constraint::Each {
            forall: [("i".into(), format!("1..{count}"))].into(),
            filter: None,
            require: format!("{rule}({})", entries.join(",")),
        });
    }
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(body) = prefix(s, &["how many ", "count "]) {
        return symbols(body);
    }
    if let Some(body) = prefix(s, &["consider all left-justified arrays of row lengths "]) {
        return aligned(&body.replace("), (", "),("));
    }
    if let Some(body) = prefix(s, &["plane partitions in a "]) {
        return partitions(&body.replace("), (", "),("));
    }
    triangle(prefix(
        s,
        &["choose uniformly a strict-row monotone triangle with bottom row "],
    )?)
}
