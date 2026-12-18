//! Parse the whole request. An unrecognized qualification is never discarded.
use super::{finite::Domain, Goal, Problem};
use crate::{polynomial, Rational as Q, Result};
use num_traits::{One, Zero};
use serde_json::{json, Value};

#[derive(Debug)]
pub(super) enum Expr {
    Number(Q),
    Variable(usize),
    Apply(char, Box<Expr>, Box<Expr>),
    Power(Box<Expr>, usize),
}

fn binary(op: char, a: Expr, b: Expr) -> Expr {
    Expr::Apply(op, Box::new(a), Box::new(b))
}

const LIMIT: &str = "expression limit";
const SYNTAX: &str = "unsupported expression";

impl Expr {
    // Limit both the materialized tree and the number of uncollected
    // products before asking the shared polynomial compiler to expand.
    pub(super) fn lower(&self) -> Result<(Value, usize, usize)> {
        let join =
            |op: char, (a, na, ta): (Value, usize, usize), (b, nb, tb): (Value, usize, usize)| {
                let terms = if op == '*' { ta * tb } else { ta + tb };
                if na + nb > 512 || terms > 4096 {
                    return Err(LIMIT.to_string());
                }
                Ok((json!([op, a, b]), na + nb, terms))
            };
        match self {
            Self::Number(q) => Ok((json!(q.to_string()), 1, 1)),
            Self::Variable(j) => Ok((json!(format!("x{j}")), 1, 1)),
            Self::Apply('/', a, b) => {
                let (v, size, _) = b.lower()?;
                let (terms, den) = polynomial::exact(0, &v).map_err(|_| "nonconstant divisor")?;
                let (_, num) = terms.first().ok_or("zero divisor")?;
                join(
                    '*',
                    a.lower()?,
                    (json!(Q::new(den, num.clone()).to_string()), size, 1),
                )
            }
            Self::Apply(op, a, b) => join(*op, a.lower()?, b.lower()?),
            Self::Power(a, n) => {
                let base = a.lower()?;
                let mut p = (json!(1), 1, 1);
                for _ in 0..*n {
                    p = join('*', p, base.clone())?;
                }
                Ok(p)
            }
        }
    }

    pub(super) fn compile(&self, n: usize) -> Result<(polynomial::Terms, crate::Int)> {
        polynomial::exact(n, &self.lower()?.0)
    }

    pub(super) fn lean(&self) -> String {
        match self {
            Self::Number(q) => format!("({q} : K)"),
            Self::Variable(i) => format!("v{i}"),
            Self::Apply(op, x, y) => format!("({} {op} {})", x.lean(), y.lean()),
            Self::Power(x, n) => format!("({} ^ {n})", x.lean()),
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    names: &'a mut Vec<String>,
    left: u32,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<char> {
        self.text.trim_start().chars().next()
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() != Some(c) {
            return false;
        }
        self.text = &self.text.trim_start()[c.len_utf8()..];
        true
    }
    fn group(&mut self, close: char) -> Result<Expr> {
        let v = self.sum()?;
        if !self.eat(close) {
            return Err(SYNTAX.into());
        }
        Ok(v)
    }
    fn atom(&mut self) -> Result<Expr> {
        self.left = self.left.checked_sub(1).ok_or(LIMIT)?;
        self.text = self.text.trim_start();
        let c = self.peek().ok_or(SYNTAX)?;
        if self.eat('(') {
            return self.group(')');
        }
        if self.eat('{') {
            return self.group('}');
        }
        if self.eat('@') {
            if !self.eat('{') {
                return Err(SYNTAX.into());
            }
            let a = self.group('}')?;
            if !self.eat('{') {
                return Err(SYNTAX.into());
            }
            return Ok(binary('/', a, self.group('}')?));
        }
        if c.is_ascii_alphabetic() {
            self.text = &self.text[1..];
            let name = c.to_string();
            let index = if let Some(j) = self.names.iter().position(|v| v == &name) {
                j
            } else {
                if self.names.len() >= 8 {
                    return Err(LIMIT.into());
                }
                self.names.push(name);
                self.names.len() - 1
            };
            return Ok(Expr::Variable(index));
        }
        let len = self
            .text
            .bytes()
            .take_while(|d| d.is_ascii_digit() || *d == b'.')
            .count();
        if len == 0 || len > 48 {
            return Err(SYNTAX.into());
        }
        let (s, tail) = self.text.split_at(len);
        self.text = tail;
        Ok(Expr::Number(polynomial::rational(&json!(s))?))
    }
    fn signed(&mut self) -> Result<Expr> {
        let negative = self.eat('-');
        let mut v = self.atom()?;
        if self.eat('^') {
            let braces = self.eat('{');
            let inverse = self.eat('-');
            self.text = self.text.trim_start();
            let len = self.text.bytes().take_while(u8::is_ascii_digit).count();
            let n = self.text[..len].parse::<usize>().map_err(|_| SYNTAX)?;
            self.text = &self.text[len..];
            if n == 0 || n > 32 || (braces && !self.eat('}')) {
                return Err(SYNTAX.into());
            }
            v = Expr::Power(Box::new(v), n);
            if inverse {
                v = binary('/', Expr::Number(Q::one()), v);
            }
        }
        Ok(if negative {
            binary('-', Expr::Number(Q::zero()), v)
        } else {
            v
        })
    }
    fn product(&mut self) -> Result<Expr> {
        let mut v = self.signed()?;
        loop {
            let separated = self.text.starts_with(char::is_whitespace);
            let op = match self.peek() {
                Some(c @ ('*' | '/')) => {
                    self.eat(c);
                    c
                }
                Some('(') if matches!(v, Expr::Variable(_)) => return Err(SYNTAX.into()),
                Some('(' | 'a'..='z' | 'A'..='Z') if !separated => '*',
                _ => break,
            };
            v = binary(op, v, self.signed()?);
        }
        Ok(v)
    }
    fn sum(&mut self) -> Result<Expr> {
        let mut v = self.product()?;
        while let Some(c @ ('+' | '-')) = self.peek() {
            self.eat(c);
            v = binary(c, v, self.product()?);
        }
        Ok(v)
    }
}

pub(super) fn parse(text: &str) -> Result<Problem> {
    if text.len() > 1024 {
        return Err(LIMIT.into());
    }
    let s = text.trim();
    let s = s.strip_suffix('.').unwrap_or(s);
    let (verb, body) = s
        .split_once(char::is_whitespace)
        .ok_or("unsupported request")?;
    let task = match verb.to_ascii_lowercase().as_str() {
        "evaluate" | "compute" | "calculate" | "find" => Goal::Value,
        "expand" | "simplify" => Goal::Polynomial,
        "solve" => Goal::Solutions,
        "determine" => Goal::Determine,
        "count" => Goal::Count,
        "factor" => Goal::Factor,
        _ => return Err("unsupported request".into()),
    };
    if body.matches(" over ").count() > 1 {
        return Err("multiple domains".into());
    }
    let integer_factors = task == Goal::Factor && body.ends_with(" over the integers");
    let body = match task {
        Goal::Factor => body.strip_suffix(" over the integers").unwrap_or(body),
        Goal::Solutions => body
            .strip_suffix(" over the reals")
            .or_else(|| body.strip_suffix(" over the complex numbers"))
            .unwrap_or(body),
        _ => body,
    };
    let (body, finite) = if matches!(task, Goal::Solutions | Goal::Determine | Goal::Count) {
        if let Some(s) = body.strip_suffix(" over nonnegative integers") {
            (s, Some(Domain::Inferred))
        } else if let Some((s, upper)) = body.rsplit_once(" over 0..") {
            (
                s,
                Some(Domain::Box(
                    upper.parse::<u32>().map_err(|_| "invalid bound")?,
                )),
            )
        } else {
            (body, None)
        }
    } else {
        (body, None)
    };
    if task == Goal::Count && finite.is_none() {
        return Err("integer domain required".into());
    }
    if body.contains('@') {
        return Err(SYNTAX.into());
    }
    let normalized = body
        .replace("\\times", "*")
        .replace("\\cdot", "*")
        .replace("\\div", "/")
        .replace("\\frac", "@")
        .replace("\\left(", "(")
        .replace("\\right)", ")")
        .replace('−', "-")
        .replace('×', "*")
        .replace('÷', "/");
    let mut vars = vec![];
    let mut original = vec![];
    let (target, conditions) = if task == Goal::Determine {
        let (expr, conditions) = normalized
            .split_once(" given ")
            .ok_or("expected conditions")?;
        (Some(expr), conditions)
    } else {
        (None, normalized.as_str())
    };
    let conditions = conditions.replace(", and ", ";").replace(" and ", ";");
    let mut query = None;
    for (is_target, fragment) in target
        .into_iter()
        .map(|t| (true, t))
        .chain(conditions.split([';', ',']).map(|s| (false, s)))
    {
        if original.len() >= 8 {
            return Err(LIMIT.into());
        }
        let f = fragment.trim();
        let f = if let Some(t) = f.strip_prefix('$') {
            t.strip_suffix('$').ok_or(SYNTAX)?
        } else {
            f
        };
        // Restrict bare words to variable products. Prose and functions
        // cannot be read as a trailing multiplication.
        if f.split(|c: char| !c.is_ascii_alphabetic())
            .any(|w| w.len() > 2)
        {
            return Err(SYNTAX.into());
        }
        let mut p = Reader {
            text: f,
            names: &mut vars,
            left: 48,
        };
        let a = p.sum()?;
        let expr = if !is_target && matches!(task, Goal::Solutions | Goal::Determine | Goal::Count)
        {
            if !p.eat('=') {
                return Err("expected equality".into());
            }
            binary('-', a, p.sum()?)
        } else {
            a
        };
        if p.peek().is_some() {
            return Err(SYNTAX.into());
        }
        if is_target {
            query = Some(expr)
        } else {
            original.push(expr);
        }
    }
    if matches!(task, Goal::Polynomial | Goal::Value | Goal::Factor) && original.len() != 1 {
        return Err(SYNTAX.into());
    }
    if task == Goal::Value && !vars.is_empty() {
        return Err("value needs a closed expression".into());
    }
    let rows: Vec<_> = original
        .iter()
        .map(|e| e.compile(vars.len()))
        .collect::<Result<_>>()?;
    if integer_factors && rows[0].0.iter().any(|(_, c)| !(c % &rows[0].1).is_zero()) {
        return Err("integer coefficients required".into());
    }
    let target = if let Some(expr) = query {
        if vars.is_empty() {
            return Err("expected at least one variable".into());
        }
        let (terms, den) = expr.compile(vars.len())?;
        Some((expr, terms, den))
    } else {
        None
    };
    Ok(Problem {
        task,
        finite,
        target,
        vars,
        original,
        rows,
    })
}
