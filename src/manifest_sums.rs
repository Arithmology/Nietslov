//! Indexed families. Only a declared cyclic convention permits wraparound.
use super::*;

struct Family<'a> {
    id: &'a str,
    n: usize,
    cyclic: bool,
}

impl Family<'_> {
    fn sum(&self, expr: &str) -> Option<String> {
        let expr = optional(expr, &["the "]);
        let last = self.n - 1;
        let (indices, body) = if let Some(body) = expr.strip_prefix("sum_{i<j}") {
            (format!("i in 0..{last},j in 0..{last} where i<j"), body)
        } else {
            let body = expr
                .strip_prefix(&format!("sum over i=0,...,{last} of "))
                .or_else(|| expr.strip_prefix(&format!("sum_{{i=0}}^{{{last}}} ")))?;
            (format!("i in 0..{last}"), body)
        };
        let term = body.replace(" times ", "*");
        let mut rest = term.trim();
        let mut out = String::new();
        let mut depth = 0usize;
        let mut atom = false;
        while !rest.is_empty() {
            if let Some(t) = rest.strip_prefix(self.id).and_then(|x| x.strip_prefix('_')) {
                if atom {
                    return None;
                }
                if let Some(t) = t.strip_prefix("(i+").filter(|_| self.cyclic) {
                    let (k, t) = t.split_once(')')?;
                    let k = k.parse::<u32>().ok()?;
                    out += &format!("{}((i+{k})%{})", self.id, self.n);
                    rest = t;
                } else {
                    let idx = t.chars().next()?;
                    if idx != 'i' && !(idx == 'j' && indices.contains("j in")) {
                        return None;
                    }
                    out += &format!("{}({idx})", self.id);
                    rest = &t[1..];
                }
                atom = true;
            } else {
                let c = rest.chars().next()?;
                match c {
                    '(' if !atom => depth += 1,
                    ')' if atom => depth = depth.checked_sub(1)?,
                    '+' | '-' | '*' | '/' | '^' if atom => atom = false,
                    '0'..='9' if !atom || out.ends_with(|c: char| c.is_ascii_digit()) => {
                        atom = true
                    }
                    _ => return None,
                }
                out.push(c);
                rest = &rest[1..];
            }
            rest = rest.trim_start();
        }
        (depth == 0 && atom).then(|| format!("sum({indices}:{out})"))
    }
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    let (n, s) = optional(s, &["for "]).split_once(' ')?;
    let n = number(n)?;
    if !(2..=128).contains(&n) {
        return None;
    }
    let (s, kind, false) = domain(s)? else {
        return None;
    };
    if !matches!(kind, "real" | "nonnegative" | "positive") {
        return None;
    }
    let (id, rest) = s.split_once("_0,...,")?;
    if names(id)?.len() != 1 || matches!(id, "i" | "j") {
        return None;
    }
    let rest = rest.strip_prefix(&format!("{id}_{}", n - 1))?;
    let (fact, q) = if let Some(q) = rest.strip_prefix(", ") {
        (None, q)
    } else {
        let (fact, q) = rest.strip_prefix(' ')?.split_once(". ")?;
        (Some(fact), q)
    };
    let (q, cyclic) = if let Some(q) = prefix(q, &["with indices modulo "]) {
        let (m, q) = q.split_once(", ")?;
        (q, Some(number(m)?))
    } else if let Some((q, m)) = q.split_once(", with indices modulo ") {
        (q, Some(number(m)?))
    } else {
        (q, None)
    };
    if cyclic.is_some_and(|m| m != n) {
        return None;
    }
    let f = Family {
        id,
        n,
        cyclic: cyclic.is_some(),
    };
    let mut d = scalars(&[], kind, false);
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("0..{}", n - 1)),
            to: Domain::Named(kind.into()),
            sampling: None,
        }),
    );
    if let Some(fact) = fact {
        let (left, right) = if let Some(k) = fact.strip_prefix("sum to ") {
            (format!("sum(i in 0..{}:{id}(i))", n - 1), k)
        } else {
            let (left, k) = fact.strip_prefix("satisfy ")?.split_once('=')?;
            (f.sum(left)?, k)
        };
        let value = right.trim().parse::<crate::Rational>().ok()?;
        d.constraints
            .push(Constraint::Formula(format!("{left}={value}")));
    }
    let (goal, expr) = objective(q)?;
    d.goal = goal(f.sum(expr)?);
    Some(d)
}
