//! Recover a typed model before search. Coordination can delimit objects,
//! operands or whole propositions. Retain all complete segmentations and
//! commit only when the bindings and the requested observation agree.
use super::{model, Problem};
use crate::goal::Clause;

type Words<'a> = &'a [&'a str];

struct Tokens<'a> {
    text: Vec<&'a str>,
    starts: Vec<usize>,
    ends: Vec<usize>,
    outer: Vec<bool>,
}

fn lex(text: &str) -> Option<Tokens<'_>> {
    if !text.is_ascii() {
        return None;
    }
    let mut t = Tokens {
        text: vec![],
        starts: vec![],
        ends: vec![],
        outer: vec![],
    };
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        if c.is_ascii_alphabetic() {
            while bytes.get(i).is_some_and(u8::is_ascii_alphabetic) {
                i += 1
            }
        } else if c.is_ascii_digit() {
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1
            }
            if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1
                }
            }
        } else if matches!(c, b'<' | b'>' | b'!') && bytes.get(i) == Some(&b'=') {
            i += 1
        } else if !b"()+-*/^=<>.?,;:".contains(&c) {
            return None;
        }
        // A grouped decimal literal could also look like a list.
        if c == b','
            && start > 0
            && bytes[start - 1].is_ascii_digit()
            && bytes
                .get(i..i + 3)
                .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
        {
            return None;
        }
        if c == b'(' {
            depth += 1
        }
        t.outer.push(depth == 0);
        if c == b')' {
            depth = depth.checked_sub(1)?
        }
        t.starts.push(start);
        t.ends.push(i);
        t.text.push(&text[start..i]);
        if t.text.len() > 128 || depth > 12 {
            return None;
        }
    }
    (depth == 0).then_some(t)
}

fn letter(x: &str) -> bool {
    x.len() == 1 && x.as_bytes()[0].is_ascii_alphabetic()
}
fn numeral(x: &str) -> bool {
    x.as_bytes().first().is_some_and(u8::is_ascii_digit)
}

fn article(s: Words<'_>) -> Words<'_> {
    match s {
        ["a" | "A" | "an" | "the", rest @ ..] if !rest.is_empty() => rest,
        _ => s,
    }
}

fn arity(w: &str) -> Option<usize> {
    Some(match w {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        _ => w.parse().ok().filter(|n| (1..=8).contains(n))?,
    })
}

fn names(s: Words<'_>) -> Option<Vec<String>> {
    let mut out = vec![];
    let mut s = s;
    loop {
        let (x, tail) = s.split_first()?;
        if !letter(x) || out.iter().any(|a| a == x) {
            return None;
        }
        out.push(x.to_string());
        s = match tail {
            [] => return Some(out),
            [",", "and", more @ ..] | ["," | "and", more @ ..] => more,
            _ => return None,
        };
    }
}

#[derive(Clone, Default)]
struct Scope {
    rows: Vec<String>,
    group: Vec<String>,
    other_group: bool,
    have: bool,

    poly: Vec<(String, usize, bool)>,
    points: Vec<String>,
}

impl Scope {
    fn number_group(&mut self, phrase: Words<'_>, explicit: Option<Vec<String>>) -> Option<()> {
        if !self.group.is_empty() {
            return None;
        }
        let s = article(phrase);
        let (count, s) = if let Some(n) = s.first().and_then(|x| arity(x)) {
            (Some(n), &s[1..])
        } else {
            (None, s)
        };
        let distinct = s.starts_with(&["distinct"]) || s.starts_with(&["different"]);
        let s = if distinct { &s[1..] } else { s };
        let (positive, s) = if let ["positive", rest @ ..] = s {
            (true, rest)
        } else {
            (false, s)
        };
        let end = s
            .iter()
            .position(|x| matches!(*x, "numbers" | "integers" | "reals" | "number" | "integer"))?;
        let domain = match &s[..=end] {
            ["numbers" | "number" | "reals"] | ["real", "numbers" | "number"] => "real",
            ["integers" | "integer"] => "integer",
            ["whole", "numbers" | "number"] | ["nonnegative", "integers" | "integer"] => "natural",
            ["nonnegative", "real", "numbers" | "number"]
            | ["nonnegative", "numbers" | "number"] => "nonnegative",
            _ => return None,
        };
        let xs = match (&s[end + 1..], explicit) {
            ([], None) => (0..count?).map(|i| format!("u{i}")).collect(),
            ([], Some(xs)) => xs,
            (tail, None) => names(tail)?,
            _ => return None,
        };
        if count.is_some_and(|n| n != xs.len())
            || (xs.len() == 1) != matches!(s[end], "number" | "integer")
        {
            return None;
        }
        let kind = if positive && domain == "real" {
            "positive"
        } else {
            domain
        };
        self.rows.push(format!("{kind} {}", xs.join(",")));
        for (i, x) in xs.iter().enumerate() {
            if positive && kind != "positive" {
                self.rows.push(format!("{x}>0"))
            }
            if distinct {
                for y in &xs[..i] {
                    self.rows.push(format!("{x}!={y}"))
                }
            }
        }
        self.group = xs;
        Some(())
    }

    fn polynomial(&mut self, s: Words<'_>, explicit: Option<&str>) -> Option<()> {
        let s = article(s);
        let s = s
            .strip_suffix(&["with", "real", "coefficients"])
            .unwrap_or(s);
        let (degree, s) = match s {
            ["quadratic", tail @ ..] => ("2", tail),
            ["cubic", tail @ ..] => ("3", tail),
            ["quartic", tail @ ..] => ("4", tail),
            ["linear", tail @ ..] => ("1", tail),
            _ => ("", s),
        };
        if degree == "1" && !s.starts_with(&["polynomial"]) {
            return None;
        }
        let s = match s {
            ["polynomial", "function", rest @ ..] | ["function" | "polynomial", rest @ ..] => rest,
            _ => return None,
        };
        let (f, tail) = match explicit {
            Some(f) => (f, s),
            None => match s {
                [f, "(", "x", ")", rest @ ..] | [f, rest @ ..] => (*f, rest),
                _ => return None,
            },
        };
        if !letter(f) {
            return None;
        }
        let (d, limit) = match tail {
            [] if !degree.is_empty() => (degree, false),
            ["of", "degree", d] if degree.is_empty() => (*d, false),
            ["of", "degree", "at", "most", d] if degree.is_empty() => (*d, true),
            _ => return None,
        };
        let d = d.parse::<usize>().ok()?;
        if d > 7 {
            return None;
        }
        self.poly.push((f.to_string(), d, limit));
        self.rows
            .push(format!("poly {f} {}{d}", if limit { "<=" } else { "" }));
        Some(())
    }

    // Only explicit mathematical tokens enter the term parser. No raw
    // prose fragment can inject a declaration or an extra constraint.
    fn math(&self, s: Words<'_>) -> Option<String> {
        let mut out = String::new();
        let mut number = false;
        for &x in s {
            if letter(x) {
                if number {
                    if s.contains(&"/") {
                        return None;
                    }
                    out.push('*')
                } else if out.ends_with(|c: char| c.is_ascii_alphabetic() || c == ')') {
                    return None;
                }
                if !self.group.iter().any(|v| v == x) && !self.poly.iter().any(|(v, ..)| v == x) {
                    return None;
                }
            } else if numeral(x) {
                if number || out.ends_with(|c: char| c.is_ascii_alphabetic()) {
                    return None;
                }
            } else if !matches!(x, "+" | "-" | "*" | "/" | "^" | "(" | ")") {
                return None;
            }
            number = numeral(x);
            out.push_str(x);
        }
        (!out.is_empty()).then_some(out)
    }

    fn reference(&self, s: Words<'_>) -> bool {
        if self.group.len() < 2 {
            return false;
        }
        match s {
            ["their" | "them"] | ["the", "numbers"] => {
                !self.other_group && self.poly.is_empty() && self.points.is_empty()
            }
            ["the", n, "numbers"] => !self.other_group && arity(n) == Some(self.group.len()),
            _ => names(s).is_some_and(|xs| {
                xs.len() == self.group.len() && xs.iter().all(|x| self.group.contains(x))
            }),
        }
    }

    fn aggregate(&mut self, op: &str, items: Words<'_>) -> Option<String> {
        let op = match op {
            "average" => "mean",
            "sum" | "product" | "mean" => op,
            _ => return None,
        };
        let (items, power) = match items {
            ["the", "squares", "of", s @ ..] | ["squares", "of", s @ ..] => (s, "^2"),
            ["the", "cubes", "of", s @ ..] | ["cubes", "of", s @ ..] => (s, "^3"),
            ["their", "squares"] => (&items[..1], "^2"),
            ["their", "cubes"] => (&items[..1], "^3"),
            _ => (items, ""),
        };
        let xs = if self.reference(items) {
            self.group.clone()
        } else {
            let mut xs = vec![];
            let mut rest = items;
            while let Some(i) = rest.iter().position(|&x| matches!(x, "," | "and")) {
                xs.push(self.math(&rest[..i])?);
                rest = if rest[i..].starts_with(&[",", "and"]) {
                    &rest[i + 2..]
                } else {
                    &rest[i + 1..]
                };
            }
            xs.push(self.math(rest)?);
            if xs.len() < 2 {
                return None;
            }
            // A second list creates a competing plural antecedent.
            self.other_group = true;
            xs
        };
        let args = xs
            .iter()
            .map(|x| format!("({x}){power}"))
            .collect::<Vec<_>>()
            .join(",");
        Some(format!("{op}({args})"))
    }

    fn point(&self, name: &str) -> bool {
        self.points.iter().any(|a| a == name)
    }

    fn quantity(&mut self, s: Words<'_>) -> Option<String> {
        let s = s.strip_prefix(&["the"]).unwrap_or(s);
        match s {
            ["value", "of", rest @ ..] => self.quantity(rest),
            ["square" | "cube", "of", rest @ ..] | ["twice", rest @ ..] => {
                // Decline uncertain scope, e.g. "twice x+y".
                if rest.iter().any(|x| matches!(*x, "+" | "-" | "*" | "/")) {
                    return None;
                }
                let arg = self.quantity(rest)?;
                Some(match s[0] {
                    "twice" => format!("2*({arg})"),
                    "square" => format!("({arg})^2"),
                    _ => format!("({arg})^3"),
                })
            }
            ["their", op] => self.aggregate(op, &s[..1]),
            ["leading", "coefficient", "of", f] | ["constant", "term", "of", f] => {
                let (_, d, bound) = self.poly.iter().find(|(name, ..)| name == f)?;
                let k = if s[0] == "constant" {
                    0
                } else if *bound {
                    return None;
                } else {
                    *d
                };
                Some(format!("{f}[{k}]"))
            }
            ["coefficient", "of", "x", "in", f]
            | ["coefficient", "of", "x", "in", f, "(", "x", ")"]
                if letter(f) =>
            {
                Some(format!("{f}[1]"))
            }
            ["coefficient", "of", "x", "^", k, "in", f]
            | ["coefficient", "of", "x", "^", k, "in", f, "(", "x", ")"]
                if letter(f) =>
            {
                Some(format!("{f}[{}]", k.parse::<usize>().ok()?))
            }
            [axis, "-", "coordinate", "of", p] | [axis, "coordinate", "of", p]
                if matches!(*axis, "x" | "y") && self.point(p) =>
            {
                Some(format!("{p}.{axis}"))
            }
            [op, "of", items @ ..] => self.aggregate(op, items),
            _ => self.math(s),
        }
    }

    fn declaration(&mut self, s: Words<'_>) -> Option<()> {
        match s {
            [f, "(", "x", ")", "is" | "be", kind @ ..] => self.polynomial(kind, Some(f)),
            [p, "=" | "is" | "be", "(", xy @ .., ")"]
                if letter(p) && p.as_bytes()[0].is_ascii_uppercase() =>
            {
                let comma = xy.iter().position(|x| *x == ",")?;
                let x = self.math(&xy[..comma])?;
                let y = self.math(&xy[comma + 1..])?;
                self.rows.push(format!("point {p}={x},{y}"));
                self.points.push(p.to_string());
                Some(())
            }
            _ => {
                if let Some(i) = s.iter().position(|x| matches!(*x, "are" | "is" | "be")) {
                    let xs = names(&s[..i])?;
                    let kind = &s[i + 1..];
                    if let [f] = &xs[..] {
                        if self.polynomial(kind, Some(f)).is_some() {
                            return Some(());
                        }
                    }
                    if matches!(kind, ["points"]) || xs.len() == 1 && matches!(kind, ["a", "point"])
                    {
                        for x in xs {
                            self.rows.push(format!("point {x}"));
                            self.points.push(x)
                        }
                        return Some(());
                    }
                    return self.number_group(kind, Some(xs));
                }
                self.polynomial(s, None)
                    .or_else(|| self.number_group(s, None))
            }
        }
    }

    fn geometry(&mut self, s: Words<'_>) -> Option<()> {
        match s {
            [a, ",", b, ",", "and", c, "are", "collinear"]
            | [a, ",", b, "and", c, "are", "collinear"]
                if [a, b, c].iter().all(|p| self.point(p)) =>
            {
                self.rows.push(format!("collinear({a},{b},{c})"));
            }
            [m, "is" | "be", "the", "midpoint", "of", a, "and", b]
                if letter(m) && self.point(a) && self.point(b) =>
            {
                if !self.point(m) {
                    self.rows.push(format!("point {m}"));
                    self.points.push(m.to_string())
                }
                self.rows.push(format!("midpoint({a},{b},{m})"));
            }
            ["distance", "between", a, "and", b, "is", d @ ..]
                if self.point(a) && self.point(b) =>
            {
                let d = self.quantity(d)?;
                self.rows.push(format!("distance({a},{b},{d})"));
            }
            _ => return None,
        }
        Some(())
    }

    fn observation(&mut self, s: Words<'_>) -> Option<String> {
        let s = s.strip_prefix(&["the"]).unwrap_or(s);
        if let ["distance", "between", a, "and", b] = s {
            if !self.point(a) || !self.point(b) {
                return None;
            }
            self.rows.push("nonnegative length".to_string());
            self.rows.push(format!("distance({a},{b},length)"));
            return Some("length".into());
        }
        self.quantity(s)
    }

    fn fact(&mut self, s: Words<'_>, coordinated: bool) -> Option<()> {
        let inherit = coordinated && self.have;
        self.have = false;
        let s = match s {
            ["given" | "suppose", "that", rest @ ..]
            | ["let" | "if" | "given" | "suppose", rest @ ..] => rest,
            _ => s,
        };
        if self.declaration(s).is_some()
            || self
                .geometry(s.strip_prefix(&["the"]).unwrap_or(s))
                .is_some()
        {
            return Some(());
        }
        if let Some(i) = s
            .iter()
            .position(|x| matches!(*x, "satisfy" | "satisfies" | "such" | "where" | "with"))
        {
            let rest = if s[i] == "such" {
                s[i + 1..].strip_prefix(&["that"])?
            } else {
                &s[i + 1..]
            };
            self.declaration(&s[..i])?;
            return self.comparison(rest);
        }
        if let Some(i) = s.iter().position(|x| *x == "have") {
            if !self.reference(&s[..i]) {
                self.number_group(&s[..i], None)?
            }
            return self.property(&s[i + 1..]);
        }
        if inherit && self.property(s).is_some() {
            return Some(());
        }
        self.comparison(s)
    }

    fn property(&mut self, s: Words<'_>) -> Option<()> {
        let [op, "of", v @ ..] = article(s) else {
            return None;
        };
        let lhs = self.aggregate(op, &["their"])?;
        let v = self.quantity(v)?;
        self.rows.push(format!("{lhs}={v}"));
        self.have = true;
        Some(())
    }

    fn comparison(&mut self, s: Words<'_>) -> Option<()> {
        let i = s
            .iter()
            .position(|x| matches!(*x, "=" | "equals" | "is" | "<" | ">" | ">=" | "<=" | "!="))?;
        let lhs = &s[..i];
        let op = match s[i] {
            "is" | "equals" => "=",
            x => x,
        };

        let lhs = if let Some(value) = self.quantity(lhs) {
            value
        } else {
            let [op, "of", group @ ..] = lhs.strip_prefix(&["the"]).unwrap_or(lhs) else {
                return None;
            };
            self.number_group(group, None)?;
            self.aggregate(op, &["their"])?
        };
        let rhs = self.quantity(&s[i + 1..])?;
        self.rows.push(format!("{lhs}{op}{rhs}"));
        Some(())
    }
}

fn target(s: Words<'_>) -> Option<Words<'_>> {
    match s {
        ["what", "is", rest @ ..]
        | ["calculate" | "compute" | "find" | "determine" | "evaluate", rest @ ..] => Some(rest),
        _ => None,
    }
}

impl Tokens<'_> {
    fn clause(&self, i: usize, j: usize, statements: &[String]) -> Clause {
        Clause {
            start: self.starts[i],
            end: self.ends[j - 1],
            statements: statements.to_vec(),
        }
    }

    fn recover(&self) -> Option<(String, Vec<Clause>)> {
        let n = self.text.len();
        let mut states = vec![(0, Scope::default(), vec![])];
        let mut remaining = 512usize;
        let mut only = None;
        while let Some((i, scope, clauses)) = states.pop() {
            if i >= n {
                continue;
            }
            if let Some(query) = target(&self.text[i..]) {
                if scope.rows.is_empty() {
                    continue;
                }
                let mut scope = scope;
                let before = scope.rows.len();
                let Some(x) = scope.observation(query) else {
                    continue;
                };
                scope.rows.push(format!("find {x}"));
                let model = scope.rows.join("; ");
                if let Some((old, _)) = &only {
                    if old != &model {
                        return None;
                    }
                } else {
                    let mut evidence = clauses;
                    evidence.push(self.clause(i, n, &scope.rows[before..]));
                    only = Some((model, evidence));
                }
                continue;
            }
            // A conjunction or comma may belong inside the current phrase.
            // A full stop or semicolon always closes the current premise.
            for j in i + 1..n {
                if !self.outer[j] || !matches!(self.text[j], "." | ";" | "," | "and") {
                    continue;
                }
                remaining = remaining.checked_sub(1)?;
                let mut next = scope.clone();
                if next
                    .fact(&self.text[i..j], i > 0 && self.text[i - 1] == "and")
                    .is_some()
                {
                    let mut evidence = clauses.clone();
                    evidence.push(self.clause(i, j, &next.rows[scope.rows.len()..]));
                    states.push((j + 1, next, evidence));
                }
                if matches!(self.text[j], "." | ";") {
                    break;
                }
            }
        }
        only
    }
}

pub(super) fn read(text: &str) -> Option<Problem> {
    let s = text.trim_end();
    let mut tokens = lex(s.strip_suffix(['.', '?']).unwrap_or(s))?;
    let lower = text.to_ascii_lowercase();
    for (i, x) in tokens.text.iter_mut().enumerate() {
        if x.len() > 1 {
            *x = &lower[tokens.starts[i]..tokens.ends[i]]
        }
    }
    let (body, clauses) = tokens.recover()?;
    if body.len() + 6 > 1024 {
        return None;
    }
    let mut problem = model::read(&body).ok()?;
    problem.interpretation = Some(format!("Model {body}"));
    problem.clauses = clauses;
    Some(problem)
}
