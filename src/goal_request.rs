//! Recover a complete request from explicit mathematical roles. This pass
//! never sees a solution. The ordinary reader checks the resulting request.
use super::{clause, direct, list::fragments, Goal, Problem};

// Remove only paired, standalone math delimiters. Never concatenate tokens
// across a boundary or discard the text outside a formula.
fn spans(mut s: &str) -> Option<String> {
    let mut out = String::new();
    while let Some(i) = s.find(['$', '\\']) {
        out.push_str(&s[..i]);
        s = &s[i..];
        let (open, close) = if s.starts_with('$') {
            ("$", "$")
        } else if s.starts_with(r"\(") {
            (r"\(", r"\)")
        } else if s.starts_with(r"\[") {
            (r"\[", r"\]")
        } else {
            out.push('\\');
            s = &s[1..];
            continue;
        };
        if !out.is_empty() && !out.ends_with([' ', '\n', '\t', ':']) {
            return None;
        }
        let (math, tail) = s[open.len()..].split_once(close)?;
        if math.trim().is_empty()
            || math.contains('$')
            || (!tail.is_empty() && !tail.starts_with([' ', '\n', '\t', ',', ';', '.', '?', ':']))
        {
            return None;
        }
        out.push_str(math.trim());
        s = tail;
    }
    out.push_str(s);
    Some(out.split_whitespace().collect::<Vec<_>>().join(" "))
}

// Each binary phrase consumes exactly two quantities. An "and" not
// consumed here separates premises. Do not silently drop a third operand.
fn term(s: &str, depth: usize) -> Option<(String, Option<&str>)> {
    if depth > 12 {
        return None;
    }
    for (prefix, op) in [
        ("twice ", "2*"),
        ("half of ", "1/2*"),
        ("the square of ", "^2"),
        ("the cube of ", "^3"),
        ("the square root of ", "sqrt"),
        ("the absolute value of ", "abs"),
        ("the reciprocal of ", "1/"),
    ] {
        if let Some(t) = s.strip_prefix(prefix) {
            let (a, rest) = term(t, depth + 1)?;
            return Some((
                if op.starts_with('^') {
                    format!("({a}){op}")
                } else {
                    format!("{op}({a})")
                },
                rest,
            ));
        }
    }
    for (prefix, op) in [
        ("the sum of ", '+'),
        ("the product of ", '*'),
        ("the quotient of ", '/'),
    ] {
        if let Some(t) = s.strip_prefix(prefix) {
            let (a, rest) = term(t, depth + 1)?;
            let (b, rest) = term(rest?, depth + 1)?;
            return Some((format!("({a}){op}({b})"), rest));
        }
    }
    let (s, rest) = s
        .split_once(" and ")
        .map_or((s, None), |(a, b)| (a, Some(b)));
    if s.is_empty() || s.contains(['=', ';']) || fragments(s).count() != 1 {
        return None;
    }
    let atom = s
        .replace(" plus ", "+")
        .replace(" minus ", "-")
        .replace(" times ", "*")
        .replace(" divided by ", "/");
    // Inside a named phrase require an explicit group around a sum.
    // "twice 3 + 5" has two possible scopes for the multiplication.
    if depth > 0 {
        let mut nesting = 0;
        for (i, c) in atom.char_indices() {
            match c {
                '(' | '{' => nesting += 1,
                ')' | '}' => nesting -= 1,
                '+' | '-' if nesting == 0 && i != 0 => return None,
                _ => {}
            }
        }
    }
    Some((atom, rest))
}

fn quantity(s: &str) -> Option<String> {
    let (result, rest) = term(s, 0)?;
    rest.is_none().then_some(result)
}

fn equations(s: &str, declaration: bool) -> Option<String> {
    let mut rows = vec![];
    for pair in fragments(s) {
        let mut rest = pair
            .trim()
            .replace(" is equal to ", "=")
            .replace(" equals ", "=")
            .replace(" is ", "=");
        if declaration {
            rest = rest.replace(" be ", "=");
        }
        // Split each equality before assigning any remaining conjunctions
        // to the next row. Prefix terms may themselves consume conjunctions.
        let mut text = rest.as_str();
        loop {
            let (lhs, rhs) = text.split_once('=')?;
            let a = quantity(lhs.trim())?;
            let (b, rest) = term(rhs.trim(), 0)?;
            rows.push(format!("{a}={b}"));
            let Some(next) = rest else { break };
            text = next;
        }
    }
    Some(rows.join("; "))
}

fn interpreted(text: String, only: Option<&str>) -> Option<Problem> {
    if text.len() > 1024 {
        return None;
    }
    let mut p = direct(&text).ok()?;
    if let Some(name) = only {
        if name.len() != 1 || p.vars.len() != 1 || p.vars[0] != name {
            return None;
        }
    }
    p.interpretation = Some(text);
    Some(p)
}

fn proportion(base: &str, part: &str, percent: bool) -> Option<Problem> {
    // The unknown stays on the left. A vanishing base must not yield
    // a spurious answer by dividing both sides.
    if base.contains('p') || part.contains('p') {
        return None;
    }
    let factor = if percent { "p/100" } else { "p" };
    let (a, b) = (quantity(base)?, quantity(part)?);
    interpreted(
        format!("Determine p given ({factor})*({a})=({b})"),
        Some("p"),
    )
}

pub(super) fn read(input: &str, deferred: &mut Option<String>) -> Option<Problem> {
    let plain = spans(input.trim())?;
    let s = plain.strip_suffix(['.', '?']).unwrap_or(&plain);
    // A single anonymous quantity can be bound without identifying two
    // different unknowns. Keep this name disjoint from any input name.
    let bound;
    let anonymous = s.starts_with("A number ") || s.contains(" a number ");
    let s = if anonymous {
        let lower = s.strip_prefix("A number ").map(|t| format!("a number {t}"));
        let s = lower.as_deref().unwrap_or(s);
        if s.contains('z') || s.matches("a number").count() != 1 {
            return None;
        }
        bound = s.replace("a number", "z").replace("the number", "z");
        &bound
    } else {
        s
    };
    let mut facts = None;
    let mut declared = None;
    let (mut verb, mut body) = s.split_once(' ')?;
    let leading = verb.to_ascii_lowercase();
    if matches!(leading.as_str(), "if" | "given" | "suppose" | "let") {
        let (given, request) = clause(body).ok()?;
        let given = given.strip_prefix("that ").unwrap_or(given);
        facts = Some(equations(given, leading == "let")?);
        (verb, body) = request.split_once(' ')?;
    } else if leading == "real" {
        // Preserve the domain only when the declaration binds exactly
        // the names in the equations and observation.
        let (given, request) = clause(body).ok()?;
        let given = given.strip_prefix("numbers ").unwrap_or(given);
        let (names, rows) = given
            .split_once(" have ")
            .or_else(|| given.split_once(" satisfy "))?;
        let names = names.split(',').map(str::trim).collect::<Vec<_>>();
        if names
            .iter()
            .any(|s| s.len() != 1 || !s.as_bytes()[0].is_ascii_alphabetic())
        {
            return None;
        }
        declared = Some(names);
        facts = Some(equations(rows, false)?);
        (verb, body) = request.split_once(' ')?;
    } else if anonymous {
        let (given, request) = clause(s).ok()?;
        facts = Some(equations(given, false)?);
        (verb, body) = request.split_once(' ')?;
    }
    let verb = verb.to_ascii_lowercase();
    if facts.is_none() {
        if verb == "what" {
            for (prefix, percent) in [
                ("percent of ", true),
                ("percentage of ", true),
                ("fraction of ", false),
            ] {
                if let Some(data) = body.strip_prefix(prefix) {
                    let (base, part) = data.split_once(" is ")?;
                    return proportion(base, part, percent);
                }
            }
            if let Some(data) = body.strip_prefix("number is ") {
                return interpreted(format!("Compute {}", quantity(data)?), None);
            }
        }
        if let Some(pair) = s.strip_suffix("% of what number") {
            let (part, rate) = pair.split_once(" is ")?;
            if !rate.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
                return None;
            }
            return proportion(rate, part, true);
        }
        if verb == "solve" {
            let body = body
                .strip_prefix("the system of equations ")
                .or_else(|| body.strip_prefix("the equation "))
                .unwrap_or(body);
            if let Some((name, eq)) = body.strip_prefix("for ").and_then(|b| b.split_once(':')) {
                return interpreted(format!("Solve {}", eq.trim()), Some(name));
            }
            if let Some((eq, name)) = body.rsplit_once(" for ") {
                return interpreted(format!("Solve {eq}"), Some(name));
            }
            return interpreted(format!("Solve {body}"), None);
        }
        if matches!(verb.as_str(), "factor" | "expand" | "simplify") {
            let e = body
                .strip_prefix("the polynomial ")
                .or_else(|| body.strip_prefix("the expression "))
                .unwrap_or(body);
            return interpreted(format!("{verb} {e}"), None);
        }
        if verb == "find" {
            if let Some(e) = body
                .strip_prefix("the zeros of ")
                .or_else(|| body.strip_prefix("the roots of "))
            {
                let poly = e.strip_prefix("the polynomial ").unwrap_or(e);
                let p = interpreted(format!("Solve ({poly})=0"), None)?;
                return (p.vars.len() == 1).then_some(p);
            }
            if let Some(e) = body.strip_prefix("all solutions to ") {
                let eq = e.strip_prefix("the equation ").unwrap_or(e);
                return interpreted(format!("Solve {eq}"), None);
            }
        }
    }
    if verb == "what" {
        body = body.strip_prefix("is ")?;
    } else if !matches!(
        verb.as_str(),
        "compute" | "calculate" | "evaluate" | "find" | "determine"
    ) {
        return None;
    }
    for sep in [
        " given that ",
        " given ",
        " when ",
        " if ",
        " where ",
        " at ",
    ] {
        if let Some((query, givens)) = body.split_once(sep) {
            if facts.is_some() {
                return None;
            }
            facts = Some(equations(givens, false)?);
            body = query.trim_end_matches(',');
            break;
        }
    }
    let expr = quantity(body.strip_prefix("the value of ").unwrap_or(body))?;
    let (request, goal) = match facts {
        Some(rows) => (format!("Determine {expr} given {rows}"), Goal::Determine),
        None if verb != "determine" => (format!("Compute {expr}"), Goal::Value),
        None => return None,
    };
    if let Some(names) = declared {
        let p = interpreted(format!("{request} over the reals"), None)?;
        return (p.task == Goal::Determine
            && p.real_coordinates
            && p.vars.len() == names.len()
            && p.vars.iter().all(|v| names.contains(&v.as_str())))
        .then_some(p);
    }
    // Retain the complete reading on a failed polynomial lowering. Only a
    // request with explicit bindings can enter conditional projection.
    if goal == Goal::Determine && !anonymous && request.len() <= 1024 {
        let Ok(mut p) = direct(&request) else {
            *deferred = Some(request);
            return None;
        };
        p.interpretation = Some(request);
        return (p.task == goal).then_some(p);
    }
    let p = interpreted(request, anonymous.then_some("z"))?;
    (p.task == goal).then_some(p)
}
