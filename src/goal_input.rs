//! Parse the whole request. An unrecognized qualification is never discarded.
use super::{calculus, finite::Domain, sum::Range, Goal, Problem};
use crate::{polynomial, Rational as Q, Result};
use num_traits::{One, Zero};
use serde_json::{json, Value};

#[path = "goal_factored.rs"]
mod factored;
pub(in crate::goal) use factored::cone;
pub(super) use factored::{read as factored_model, sublevel};
pub use factored::{BoundDirection, BoundStep, Factorization, PartialBound, BOUND_SCHEMA};
#[path = "goal_list.rs"]
mod list;
#[path = "goal_measure.rs"]
mod measure;
#[path = "goal_model.rs"]
mod model;
#[path = "goal_periodic.rs"]
mod periodic;
#[path = "goal_series.rs"]
pub(crate) mod series;
pub(super) use periodic::Periodic;
#[path = "goal_theory.rs"]
mod theory;
pub use measure::{MEASURE_TYPES, MEASURE_UNITS};
pub(super) use model::Guard;
pub use theory::{OBJECT_TYPES, THEORY_TYPES};
#[path = "goal_matrix.rs"]
mod matrix;
pub(super) use matrix::Matrix;
#[path = "goal_scalar.rs"]
mod scalar;
#[path = "goal_space.rs"]
mod space;
pub(super) use list::{Order, SORT};
pub(super) use model::Objective;
pub(super) use scalar::{scalar_value, Check};
pub(crate) use space::parts;
pub(super) use space::Plan as Space;
pub use space::{
    draw_reduction, partition_proof, partition_proof_with_resources, DrawReduction, PartitionProof,
    PartitionScope,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Expr {
    Number(Q),
    Variable(usize),
    Apply(char, Box<Expr>, Box<Expr>),
    Power(Box<Expr>, usize),
    Variance { values: Vec<Expr>, sample: bool },
    // Deferred until the observation has a suitable representation.
    Scalar(String, Vec<Expr>),
}

pub(super) fn binary(op: char, a: Expr, b: Expr) -> Expr {
    Expr::Apply(op, Box::new(a), Box::new(b))
}

pub(super) const LIMIT: &str = "expression limit";
pub(in crate::goal) const EXPR_SIZE: usize = 512;
const EXPANSION_TERMS: usize = 4096;
const SYNTAX: &str = "unsupported expression";

impl Expr {
    // Return f(t) only for a complete sum f(x₁)+...+f(xₙ), with one
    // term per coordinate. Preserve division and every original pole.
    pub(super) fn separable_sum(&self, n: usize) -> Option<Expr> {
        fn split<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
            if let Expr::Apply('+', a, b) = e {
                split(a, out);
                split(b, out)
            } else {
                out.push(e)
            }
        }
        let mut parts = vec![];
        split(self, &mut parts);
        if parts.len() != n {
            return None;
        }
        let mut axes = vec![None; n];
        for e in parts {
            let mask = e.variables();
            if mask.count_ones() != 1 {
                return None;
            }
            let i = mask.trailing_zeros() as usize;
            if i >= n {
                return None;
            }
            if axes[i].is_some() {
                return None;
            }
            let mut vars = (0..n).map(Expr::Variable).collect::<Vec<_>>();
            vars.swap(0, i);
            axes[i] = Some(e.substitute(&vars, &mut 512).ok()?);
        }
        if axes.windows(2).any(|p| p[0] != p[1]) {
            return None;
        }
        axes.into_iter().next()?
    }

    pub(super) fn constant(&self) -> Option<Q> {
        (!self.depends_on_variables())
            .then(|| scalar::closed(self).ok())
            .flatten()
    }

    pub(super) fn abs_pair(&self) -> Option<(&Expr, &Expr)> {
        fn operand(e: &Expr) -> Option<&Expr> {
            match e {
                Expr::Scalar(name, xs) if name == "abs" && xs.len() == 1 => Some(&xs[0]),
                _ => None,
            }
        }
        match self {
            Expr::Apply('-', a, b) => Some((operand(a)?, operand(b)?)),
            _ => None,
        }
    }

    fn depends_on_variables(&self) -> bool {
        match self {
            Self::Number(_) => false,
            Self::Variable(_) => true,
            Self::Power(x, _) => x.depends_on_variables(),
            Self::Apply(_, x, y) => x.depends_on_variables() || y.depends_on_variables(),
            Self::Variance { values, .. } | Self::Scalar(_, values) => {
                values.iter().any(Self::depends_on_variables)
            }
        }
    }

    // Replace variables structurally. A local parameter can never capture
    // an identically spelled variable in the caller's expression.
    pub(super) fn substitute(&self, values: &[Self], left: &mut usize) -> Result<Self> {
        *left = left.checked_sub(1).ok_or(LIMIT)?;
        Ok(match self {
            Self::Number(q) => Self::Number(q.clone()),
            Self::Variable(j) => match values.get(*j) {
                Some(e) => e.substitute(&[], left)?,
                None if values.is_empty() => self.clone(),
                None => return Err(SYNTAX.into()),
            },
            Self::Power(a, k) => Self::Power(Box::new(a.substitute(values, left)?), *k),
            Self::Scalar(..) => return Err(SYNTAX.into()),
            Self::Variance { values: xs, sample } => Self::Variance {
                values: xs
                    .iter()
                    .map(|x| x.substitute(values, left))
                    .collect::<Result<_>>()?,
                sample: *sample,
            },
            Self::Apply(op, a, b) => binary(
                *op,
                a.substitute(values, left)?,
                b.substitute(values, left)?,
            ),
        })
    }

    // Evaluate the observation on the entire affine solution space. No
    // sampling or choice of a particular value for a free parameter.
    pub(super) fn on_space(&self, origin: &[Q], directions: &[Vec<Q>]) -> Result<Option<Q>> {
        let (terms, den) = self.restrict(origin, directions)?;
        Ok(match terms.as_slice() {
            [] => Some(Q::zero()),
            [(m, c)] if m.iter().all(|&e| e == 0) => Some(Q::new(c.clone(), den)),
            _ => None,
        })
    }

    pub(super) fn restrict(
        &self,
        origin: &[Q],
        directions: &[Vec<Q>],
    ) -> Result<(polynomial::Terms, crate::Int)> {
        let variables: Vec<_> = origin
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let mut x = Self::Number(b.clone());
                for (j, d) in directions.iter().enumerate() {
                    if d[i].is_zero() {
                        continue;
                    }
                    let term = binary('*', Self::Number(d[i].clone()), Self::Variable(j));
                    x = if matches!(&x, Self::Number(q) if q.is_zero()) {
                        term
                    } else {
                        binary('+', x, term)
                    };
                }
                x
            })
            .collect();
        self.substitute(&variables, &mut 512)?
            .compile(directions.len())
    }

    // Limit both the materialized tree and the number of uncollected
    // products before asking the shared polynomial compiler to expand.
    pub(super) fn lower(&self) -> Result<(Value, usize, usize)> {
        let join =
            |op: char, (a, na, ta): (Value, usize, usize), (b, nb, tb): (Value, usize, usize)| {
                let mut terms = if op == '*' { ta * tb } else { ta + tb };
                if na + nb > EXPR_SIZE || (op == '*' && terms > EXPANSION_TERMS) {
                    return Err(LIMIT.to_string());
                }
                let expr = json!([op, a, b]);
                if terms > EXPANSION_TERMS {
                    // Both summands are already bounded. Addition can merge
                    // like terms without creating any cross products.
                    let n = (u16::BITS - self.variables().leading_zeros()) as usize;
                    terms = polynomial::exact(n, &expr)?.0.len().max(1);
                    if terms > EXPANSION_TERMS {
                        return Err(LIMIT.to_string());
                    }
                }
                Ok((expr, na + nb, terms))
            };
        match self {
            Self::Number(q) => Ok((json!(q.to_string()), 1, 1)),
            Self::Scalar(..) => Err(SYNTAX.into()),
            Self::Variable(j) => Ok((json!(format!("x{j}")), 1, 1)),
            Self::Variance { values, sample } => {
                // Reuse the same input for the sum and the sum of squares.
                // Centering every element separately would repeat the mean.
                let mut sum = (json!(0), 1, 1);
                let mut squares = (json!(0), 1, 1);
                for x in values {
                    let v = x.lower()?;
                    sum = join('+', sum, v.clone())?;
                    squares = join('+', squares, join('*', v.clone(), v)?)?;
                }
                let n = values.len();
                let divisor = n * (n - usize::from(*sample));
                let numerator = join(
                    '-',
                    join('*', (json!(n), 1, 1), squares)?,
                    join('*', sum.clone(), sum)?,
                )?;
                join('*', numerator, (json!(format!("1/{divisor}")), 1, 1))
            }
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
                let mut base = a.lower()?;
                // Keep larger powers balanced to bound tree depth. Leave
                // the representations of existing small powers unchanged.
                if *n > 32 {
                    let mut e = *n;
                    let mut result = None;
                    while e != 0 {
                        if e & 1 != 0 {
                            result = Some(match result {
                                None => base.clone(),
                                Some(r) => join('*', r, base.clone())?,
                            });
                        }
                        e >>= 1;
                        if e != 0 {
                            base = join('*', base.clone(), base)?;
                        }
                    }
                    return result.ok_or(LIMIT.into());
                }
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
        self.lean_over("K")
    }

    pub(super) fn lean_over(&self, field: &str) -> String {
        match self {
            Self::Number(q) => format!("({q} : {field})"),
            Self::Variable(i) => format!("v{i}"),
            Self::Apply(op, x, y) => {
                format!("({} {op} {})", x.lean_over(field), y.lean_over(field))
            }
            Self::Power(x, n) => format!("({} ^ {n})", x.lean_over(field)),
            Self::Scalar(name, xs) => super::composition::scalar_term(name, xs),
            Self::Variance { values, sample } => list::lean_variance(values, *sample, field),
        }
    }
}

pub(super) struct Definition {
    pub name: char,
    pub arg: char,
    body: Expr,
}

#[derive(Default, PartialEq)]
struct Coefficients<'a> {
    groups: std::collections::BTreeMap<&'a str, Q>,
    saved: usize,
}

#[derive(PartialEq)]
enum ReadMode<'a> {
    Coefficients(Coefficients<'a>),
    Eager,
    RealEquation,
    Deferred,
    Modular,
    Terms,
    Shared,
}

struct Reader<'a> {
    text: &'a str,
    names: &'a mut Vec<String>,
    definitions: &'a [Definition],
    checks: &'a mut Vec<Check>,
    symbols: Option<&'a model::Symbols>,
    mode: ReadMode<'a>,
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

    fn parentheses(&mut self) -> Result<Expr> {
        let ReadMode::Coefficients(cache) = &mut self.mode else {
            return self.group(')');
        };
        // Keys include the matching ')'. No key can prefix another, so
        // only the immediate predecessor can be a prefix of this suffix.
        let start = self.text;
        if let Some((&key, q)) = cache.groups.range(..=start).next_back() {
            if let Some(rest) = start.strip_prefix(key) {
                self.text = rest;
                cache.saved += key.len();
                return Ok(Expr::Number(q.clone()));
            }
        }

        // Keep the opening atom charged during recursion. Only a defined,
        // variable-free group can reclaim its interior. Count nested bytes once.
        let saved = cache.saved;
        let left = self.left;
        let e = self.group(')')?;
        if e.depends_on_variables() {
            return Ok(e);
        }
        let q = scalar::closed(&e)?;
        if !matches!(e, Expr::Number(_)) {
            self.checks.push(Check::evaluation(e, q.clone()));
        }
        if let ReadMode::Coefficients(cache) = &mut self.mode {
            if cache.groups.len() >= 256 || self.checks.len() > 256 {
                return Err(LIMIT.into());
            }
            let key = &start[..start.len() - self.text.len()];
            cache.groups.insert(key, q.clone());
            cache.saved = saved + key.len();
        }
        self.left = left;
        Ok(Expr::Number(q))
    }

    fn atom(&mut self) -> Result<Expr> {
        self.left = self.left.checked_sub(1).ok_or(LIMIT)?;
        self.text = self.text.trim_start();
        let c = self.peek().ok_or(SYNTAX)?;
        if self.eat('(') {
            return self.parentheses();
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
            if let Some(symbols) = self.symbols {
                return self.symbol(symbols);
            }
            let len = self
                .text
                .bytes()
                .take_while(u8::is_ascii_alphabetic)
                .count();
            if len > 2 {
                let (name, rest) = self.text.split_at(len);
                self.text = rest;
                return self.reduction(name);
            }
            self.text = &self.text[1..];
            if let Some(def) = self.definitions.iter().find(|d| d.name == c) {
                if !self.eat('(') {
                    return Err("function argument required".into());
                }
                let argument = self.group(')')?;
                // A constant function may not hide an undefined argument.
                argument.lower()?;
                return def.body.substitute(&[argument], &mut 512);
            }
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
        if self.eat('!') {
            v = self.scalar("factorial", vec![v])?;
        }
        if self.eat('^') {
            let braces = self.eat('{');
            let inverse = self.eat('-');
            self.text = self.text.trim_start();
            let len = self.text.bytes().take_while(u8::is_ascii_digit).count();
            let n = self.text[..len].parse::<usize>().map_err(|_| SYNTAX)?;
            self.text = &self.text[len..];
            let max = match self.mode {
                ReadMode::Modular => 65536,
                // Explicit polynomial extraction bounds expansion in
                // Expr::lower before any coefficient arithmetic.
                ReadMode::Terms => EXPR_SIZE,
                _ => 32,
            };
            if n == 0 || n > max || (braces && !self.eat('}')) {
                return Err(SYNTAX.into());
            }
            v = Expr::Power(Box::new(v), n);
            if inverse {
                v = binary('/', Expr::Number(Q::one()), v);
            }
        }
        if let Some(tail) = self.text.strip_prefix('%') {
            // A postfix scale has no right operand. Refuse ambiguous
            // remainders and require explicit multiplication after it.
            if tail.trim_start().starts_with(|c: char| {
                c.is_ascii_alphanumeric() || matches!(c, '(' | '.' | '{' | '@')
            }) {
                return Err(SYNTAX.into());
            }
            self.text = tail;
            v = binary('/', v, Expr::Number(Q::from_integer(100.into())));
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
                Some('(' | 'a'..='z' | 'A'..='Z') if !separated && self.symbols.is_none() => '*',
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

fn formula(fragment: &str) -> Result<&str> {
    let f = fragment.trim();
    let f = if let Some(t) = f.strip_prefix('$') {
        t.strip_suffix('$').ok_or(SYNTAX)?
    } else {
        f
    };
    Ok(f)
}

fn notation(s: &str) -> Result<String> {
    if s.contains('@') || s.contains("!=") {
        return Err(SYNTAX.into());
    }
    let matrix;
    let s = if s.contains("\\begin{") {
        matrix = matrix::notation(s)?;
        matrix.as_str()
    } else {
        s
    };
    Ok(s.replace("\\times", "*")
        .replace("\\%", "%")
        .replace("\\cdot", "*")
        .replace("\\div", "/")
        .replace("\\frac", "@")
        .replace("\\sqrt", "sqrt")
        .replace("\\binom", "binom")
        .replace("\\left(", "(")
        .replace("\\right)", ")")
        .replace('−', "-")
        .replace('×', "*")
        .replace('÷', "/"))
}

pub(crate) fn polynomial_terms(
    s: &str,
    names: &[String],
) -> Result<(polynomial::Terms, crate::Int)> {
    if names.len() > u16::BITS as usize {
        return Err(LIMIT.into());
    }
    let symbols = names
        .iter()
        .enumerate()
        .map(|(i, x)| (x.clone(), model::Object::Scalar(Expr::Variable(i))))
        .collect();
    let mut checks = vec![];
    let expr = model::read_expr(s, &symbols, &mut checks, ReadMode::Terms)?;
    if !checks.is_empty() {
        return Err(SYNTAX.into());
    }
    expr.compile(names.len())
}

fn definitions(header: &str, checks: &mut Vec<Check>) -> Result<Vec<Definition>> {
    let mut defs: Vec<Definition> = Vec::new();
    let header = notation(header)?
        .replace(", and ", ";")
        .replace(" and ", ";");
    for part in list::fragments(&header) {
        let (lhs, rhs) = formula(part)?.split_once('=').ok_or(SYNTAX)?;
        let [name, b'(', arg, b')'] = *lhs.trim().as_bytes() else {
            return Err(SYNTAX.into());
        };
        let name = char::from(name);
        let arg = char::from(arg);
        if !name.is_ascii_alphabetic()
            || !arg.is_ascii_alphabetic()
            || name == arg
            || defs.len() >= 8
            || defs.iter().any(|d| d.name == name || d.name == arg)
        {
            return Err("invalid function declaration".into());
        }
        let mut names = vec![arg.to_string()];
        let mut parser = Reader {
            text: rhs,
            names: &mut names,
            definitions: &defs,
            checks,
            mode: ReadMode::Eager,
            symbols: None,
            left: 48,
        };
        let expr = parser.sum()?;
        if parser.peek().is_some() || names.len() != 1 {
            return Err("expected a unary polynomial".into());
        }
        expr.lower()?;
        defs.push(Definition {
            name,
            arg,
            body: expr,
        });
    }
    Ok(defs)
}

fn clause(s: &str) -> Result<(&str, &str)> {
    let (given, requested) = s
        .rsplit_once(". ")
        .or_else(|| {
            s.match_indices(", ").find_map(|(i, _)| {
                let rest = &s[i + 2..];
                let (head, _) = rest.split_once(char::is_whitespace)?;
                matches!(
                    head.to_ascii_lowercase().as_str(),
                    "then"
                        | "find"
                        | "calculate"
                        | "evaluate"
                        | "compute"
                        | "image"
                        | "determine"
                        | "expand"
                        | "simplify"
                        | "solve"
                        | "count"
                        | "factor"
                        | "sum"
                        | "if"
                        | "given"
                )
                .then_some((&s[..i], rest))
            })
        })
        .ok_or("expected a separate request")?;
    Ok((given, requested.strip_prefix("then ").unwrap_or(requested)))
}

pub(super) fn parse(text: &str) -> Result<Problem> {
    prepare(text, &mut Deferred::default())
}

// An unspaced comma between digits can belong to a number.
// In an explicit list or function call the grammar already decides.
fn check_commas(text: &str) -> Result<()> {
    let mut depth = 0usize;
    for (i, c) in text.bytes().enumerate() {
        match c {
            b'[' | b'(' | b'{' => depth += 1,
            b']' | b')' | b'}' => depth = depth.saturating_sub(1),
            b',' if depth == 0 && ambiguous_comma(text.as_bytes(), i) => {
                return Err(
                    "ambiguous number, use a decimal point, ungrouped digits or an explicit list"
                        .into(),
                );
            }
            _ => {}
        }
    }
    Ok(())
}

fn ambiguous_comma(bytes: &[u8], i: usize) -> bool {
    i > 0 && bytes[i - 1].is_ascii_digit() && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
}

#[derive(Default)]
pub(super) struct Deferred {
    pub text: Option<String>,
    pub clauses: Vec<super::Clause>,
}

pub(super) fn prepare(text: &str, deferred: &mut Deferred) -> Result<Problem> {
    // Whitespace around a finite request must not choose its evaluator.
    let text = if text.len() <= 2_097_152 && text.trim_start().starts_with("Space ") {
        text.trim()
    } else {
        text
    };
    let result = ordinary(text, deferred);
    // Shared finite expressions (for example max) can be outside the
    // ordinary grammar even when the entire request is short.
    if result
        .as_ref()
        .is_err_and(|e| e == LIMIT || (e == SYNTAX && text.trim().starts_with("Space ")))
    {
        if text.len() <= 16384 {
            if let Some(body) = text.trim().strip_prefix("Model ") {
                if let Ok(p) = model::quadratic(body) {
                    return Ok(p);
                }
            }
        }
        if let Ok(p) = factored::read(text.trim()) {
            return Ok(p);
        }
        if super::image_input(text) {
            check_commas(text)?;
            return direct(text, true);
        }
    }
    result
}

fn ordinary(text: &str, deferred: &mut Deferred) -> Result<Problem> {
    if text.len() > 1024 {
        if text.len() <= 2_097_152 {
            if let Some(body) = text.trim().strip_prefix("Space ") {
                if text.len() > 16384 {
                    return space::large_count(body).map_err(|_| LIMIT.into());
                }
                return space::extended(body).map_err(|_| LIMIT.into());
            }
        }
        return Err(LIMIT.into());
    }
    let ordinary = standard(text, deferred);
    if ordinary.is_err() && text.contains("mod") {
        if let Ok(p) = periodic::read(text.trim()) {
            return Ok(p);
        }
    }
    ordinary
}

fn standard(text: &str, deferred: &mut Deferred) -> Result<Problem> {
    if let Some(body) = text.trim().strip_prefix("Measure ") {
        return measure::read(text, body);
    }
    if let Some(body) = text.trim().strip_prefix("Model ") {
        return model::declared(body).or_else(|err| {
            // Preserve the established quotient path for unguarded models.
            if err == "nonconstant divisor" {
                let guarded = || body.contains("!=").then(|| rational_model(body))?;
                model::quotient(body).or_else(guarded).ok_or(err)
            } else if body.contains("trace(") {
                matrix::trace_model(body).map_err(|_| err)
            } else {
                Err(err)
            }
        });
    }
    if let Some(body) = text.trim().strip_prefix("Space ") {
        if body.rsplit_once(';').is_some_and(|(_, query)| {
            matches!(
                query.split_whitespace().next(),
                Some("minimizer" | "maximizer")
            )
        }) {
            return factored::read(text.trim());
        }
        return space::read(body).or_else(|e| space::extended(body).map_err(|_| e));
    }
    if let Some(body) = text.trim().strip_prefix("Theory ") {
        return theory::read(body, &mut deferred.text);
    }
    check_commas(text)?;
    direct(text, false)
}

// A real model with variable denominators can use the existing quotient
// proof. Reassert each explicit nonzero guard as a defined self-quotient.
// Never turn a sign, integer or other domain restriction into an equality.
fn rational_model(body: &str) -> Option<Problem> {
    let (facts, goal) = body.rsplit_once(';')?;
    let target = goal.trim().strip_prefix("find ")?;
    let mut names = vec![];
    let mut rows = vec![];
    for s in facts.split(';').map(str::trim) {
        if let Some(vars) = s.strip_prefix("real ") {
            for id in vars.split(',').map(str::trim) {
                if id.len() != 1 || model::name(id).is_err() || names.contains(&id) {
                    return None;
                }
                names.push(id);
            }
        } else if let Some((x, n)) = s.split_once("!=") {
            let x = x.trim();
            if !names.contains(&x) || n.trim() != "0" {
                return None;
            }
            rows.push(format!("{x}/{x}=1"));
        } else if s.contains('=') && !s.contains(['<', '>', '!']) {
            rows.push(s.to_string())
        } else {
            return None;
        }
    }
    let text = format!(
        "Determine {target} given {} over the reals",
        rows.join("; ")
    );
    let mut p = direct(&text, false).ok()?;
    if p.task != Goal::Determine
        || !p.real_coordinates
        || p.vars.len() != names.len()
        || p.vars.iter().any(|id| !names.contains(&id.as_str()))
    {
        return None;
    }
    p.interpretation = Some(text);
    Some(p)
}

fn direct(text: &str, fold: bool) -> Result<Problem> {
    let s = text.trim();
    let mut s = s.strip_suffix(['.', '?']).unwrap_or(s);
    let mut defs = Vec::new();
    let mut checks = Vec::new();
    if let Some((head, rest)) = s.split_once(char::is_whitespace) {
        if head.eq_ignore_ascii_case("let") || head.eq_ignore_ascii_case("define") {
            let (decl, request) = clause(rest)?;
            defs = definitions(decl, &mut checks)?;
            s = request;
        }
    }
    let mut premises = None;
    if let Some((head, rest)) = s.split_once(char::is_whitespace) {
        if head.eq_ignore_ascii_case("if") || head.eq_ignore_ascii_case("given") {
            let (given, request) = clause(rest)?;
            premises = Some(given);
            s = request;
        }
    }
    let (verb, mut body) = s
        .split_once(char::is_whitespace)
        .ok_or("unsupported request")?;
    let mut task = match verb.to_ascii_lowercase().as_str() {
        "evaluate" | "compute" | "calculate" | "find" => Goal::Value,
        "image" => Goal::Image,
        "expand" | "simplify" => Goal::Polynomial,
        "solve" => Goal::Solutions,
        "determine" => Goal::Determine,
        "count" => Goal::Count,
        "factor" => Goal::Factor,
        "sum" => Goal::Sum,
        "differentiate" => Goal::Derivative,
        "integrate" => Goal::Integral,
        _ => return Err("unsupported request".into()),
    };
    let calculation = calculus::read(task, body, &defs)?;
    if let Some(spec) = &calculation {
        body = &spec.expression;
        task = spec.op.goal();
    }
    let combined;
    if matches!(task, Goal::Value | Goal::Determine | Goal::Image) {
        for sep in [" given ", " when ", " if ", " where ", " at "] {
            if let Some((query, givens)) = body.split_once(sep) {
                if premises.is_some() {
                    return Err("multiple sets of premises".into());
                }
                premises = Some(givens);
                body = query.trim_end_matches(',');
                break;
            }
        }
        if let Some(given) = premises {
            if task != Goal::Image {
                task = Goal::Determine;
            }
            combined = format!("{body} given {given}");
            body = &combined;
        }
    } else if premises.is_some() {
        return Err("unexpected premises".into());
    }
    if body.matches(" over ").count() > 1 {
        return Err("multiple domains".into());
    }
    let integer_roots = task == Goal::Solutions && body.ends_with(" over the integers");
    let integer_factors = task == Goal::Factor && body.ends_with(" over the integers");
    let real_coordinates = task == Goal::Determine && body.ends_with(" over the reals");
    let real_equation = task == Goal::Solutions && body.ends_with(" over the reals");
    let solve_for = (task == Goal::Solutions && !defs.is_empty())
        .then(|| body.rsplit_once(" for "))
        .flatten();
    let body = solve_for.map_or(body, |(equation, _)| equation);
    let body = match task {
        Goal::Determine => body.strip_suffix(" over the reals").unwrap_or(body),
        Goal::Factor => body.strip_suffix(" over the integers").unwrap_or(body),
        Goal::Solutions => body
            .strip_suffix(" over the reals")
            .or_else(|| body.strip_suffix(" over the complex numbers"))
            .or_else(|| {
                body.strip_suffix(" over the integers")
                    .filter(|_| integer_roots)
            })
            .unwrap_or(body),
        _ => body,
    };
    let positive = body
        .strip_suffix(" over positive integers")
        .filter(|_| task == Goal::Count);
    let (body, finite) = if matches!(task, Goal::Solutions | Goal::Determine | Goal::Count) {
        if let Some(s) = positive {
            (s, Some(Domain::Inferred))
        } else if let Some(s) = body.strip_suffix(" over nonnegative integers") {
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
    // Disambiguate disequality from the postfix factorial before reading a sum.
    let normalized = if task == Goal::Image && body.contains("!=") {
        notation(&body.replace("!=", "≠"))?
    } else {
        notation(body)?
    };
    if task == Goal::Value {
        if let Some(matrix) = matrix::read(&normalized, &defs, &mut checks)? {
            return matrix.problem(checks);
        }
    }
    let (sum, normalized, grouped) = Range::parse(&mut task, &normalized)?;
    let mut vars = vec![];
    if let Some(name) = calculation.as_ref().and_then(|c| c.variable) {
        if defs.iter().any(|d| d.name == name) {
            return Err("conflicting names".into());
        }
        vars.push(name.to_string());
    }
    let grouped = grouped || calculation.as_ref().is_some_and(|c| c.grouped);
    if let Some(range) = &sum {
        if defs
            .iter()
            .any(|d| d.name == range.index || range.upper == d.name.to_string())
        {
            return Err("conflicting names".into());
        }
        vars.push(range.index.to_string());
    }
    let mut original = vec![];
    let (target, conditions) = if matches!(task, Goal::Determine | Goal::Image) {
        let (expr, conditions) = normalized
            .split_once(" given ")
            .ok_or("expected conditions")?;
        (Some(expr), conditions)
    } else {
        (None, normalized)
    };
    let conditions = conditions.replace(", and ", ";").replace(" and ", ";");
    let mut saved = 0;
    let mut query = None;
    let mut guards = vec![];
    for (is_target, fragment) in target
        .into_iter()
        .map(|t| (true, t))
        .chain(list::fragments(&conditions).map(|s| (false, s)))
    {
        if original.len() + guards.len() >= 8 {
            return Err(LIMIT.into());
        }
        let mut p = Reader {
            text: formula(fragment)?,
            names: &mut vars,
            definitions: &defs,
            checks: &mut checks,
            mode: if fold {
                ReadMode::Coefficients(Default::default())
            } else if real_equation {
                ReadMode::RealEquation
            } else {
                ReadMode::Eager
            },
            symbols: None,
            left: 48,
        };
        let a = if grouped { p.product()? } else { p.sum()? };
        if is_target {
            query = Some(a);
        } else if matches!(
            task,
            Goal::Solutions | Goal::Determine | Goal::Count | Goal::Image
        ) {
            if p.eat('=') {
                original.push(binary('-', a, p.sum()?));
            } else if task == Goal::Image {
                let (op, rest) = ["<=", ">=", "≠", "<", ">"]
                    .into_iter()
                    .find_map(|op| p.text.trim_start().strip_prefix(op).map(|rest| (op, rest)))
                    .ok_or("expected an image equation or comparison")?;
                p.text = rest;
                guards.push(Guard::comparison(a, op, p.sum()?));
            } else {
                return Err("expected equality".into());
            }
        } else {
            original.push(a);
        }
        if p.peek().is_some() {
            return Err(SYNTAX.into());
        }
        if let ReadMode::Coefficients(cache) = p.mode {
            saved += cache.saved;
        }
    }
    if fold && (text.len() > 1024 + saved || checks.len() > 256) {
        return Err(LIMIT.into());
    }
    if matches!(
        task,
        Goal::Polynomial | Goal::Value | Goal::Factor | Goal::Sum
    ) && original.len() != 1
    {
        return Err(SYNTAX.into());
    }
    if let Some((_, name)) = solve_for {
        if vars.len() != 1 || vars[0] != name || name.len() != 1 {
            return Err("expected the declared solve variable".into());
        }
    }
    if calculation.is_some() && (vars.len() != 1 || original.len() != 1) {
        return Err("expected one polynomial in the indicated variable".into());
    }
    if task == Goal::Sum && vars.len() != 1 {
        return Err("unbound summand variable".into());
    }
    if task == Goal::Value && !vars.is_empty() {
        return Err("value needs a closed expression".into());
    }
    let quotient = if real_coordinates && original.iter().chain(&query).any(Expr::variable_division)
    {
        let source = std::mem::take(&mut original);
        let mut guards = vec![];
        for e in &source {
            original.push(e.fraction(&mut guards)?.0);
        }
        let raw = query.take().ok_or(SYNTAX)?;
        let (num, den) = raw.fraction(&mut guards)?;
        let guard = guards
            .iter()
            .cloned()
            .reduce(|a, b| binary('*', a, b))
            .ok_or(SYNTAX)?;
        let scale = binary('*', guard.clone(), den);
        let coefficients = scale.compile(vars.len())?;
        query = Some(binary('*', guard, num));
        Some(Box::new(Quotient {
            scale,
            coefficients,
            source,
            query: raw,
            guards,
        }))
    } else {
        None
    };
    let positive_rows = positive
        .map(|_| {
            original
                .iter()
                .map(super::finite::positive_row)
                .collect::<Result<Box<[_]>>>()
        })
        .transpose()?;
    let pair = original.first().and_then(Expr::abs_pair);
    let rows: Vec<_> = if let Some((a, b)) = pair {
        if !real_equation || vars.len() != 1 || original.len() != 1 {
            return Err(SYNTAX.into());
        }
        ['-', '+']
            .into_iter()
            .map(|op| binary(op, a.clone(), b.clone()).compile(1))
            .collect::<Result<_>>()?
    } else {
        positive_rows
            .as_deref()
            .unwrap_or(&original)
            .iter()
            .map(|e| e.compile(vars.len()))
            .collect::<Result<_>>()?
    };
    if integer_roots {
        if vars.len() != 1 || original.len() != 1 || finite.is_some() {
            return Err("expected one univariate equation over the integers".into());
        }
        super::finite::integer_expr(&original[0])?;
        task = Goal::IntegerSolutions;
    }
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
    if !guards.is_empty() && (vars.len() != 1 || original.is_empty()) {
        return Err("guarded image requires one coordinate and an equation".into());
    }
    for g in &mut guards {
        g.compile(vars.len())?;
    }
    Ok(Problem {
        guards,
        interpretation: None,
        clauses: vec![],
        unit: None,
        space: None,
        real_coordinates,
        rational: false,
        periodic: None,
        checks,
        task,
        sum,
        matrix: None,
        calculus: calculation.map(|c| c.op),
        finite,
        positive_rows,
        quotient,
        target,
        objective: None,
        vars,
        original,
        rows,
    })
}

// Reuse the ordinary grammar for the givens and postpone only the target's
// scalar operations and polynomial expansion. Never drop a domain qualifier.
pub(super) fn observation(text: &str) -> Result<(Problem, Goal, Expr)> {
    if text.len() > 1024 {
        return Err(LIMIT.into());
    }
    if let Some(body) = text.trim().strip_prefix("Model ") {
        return model::observation(body);
    }
    check_commas(text)?;
    let text = text.trim();
    let (verb, body) = text.split_once(char::is_whitespace).ok_or(SYNTAX)?;
    let task = match verb.to_ascii_lowercase().as_str() {
        "determine" => Goal::Determine,
        "image" => Goal::Image,
        _ => return Err(SYNTAX.into()),
    };
    let (expr, givens) = body.split_once(" given ").ok_or(SYNTAX)?;
    let mut p = direct(&format!("Solve {givens}"), false)?;
    if p.task != Goal::Solutions
        || p.vars.is_empty()
        || givens.contains(" over ") && p.finite.is_none()
    {
        return Err(SYNTAX.into());
    }
    let n = p.vars.len();
    let expr = notation(formula(expr)?)?;
    let mut r = Reader {
        text: &expr,
        names: &mut p.vars,
        definitions: &[],
        checks: &mut p.checks,
        symbols: None,
        mode: ReadMode::Deferred,
        left: 48,
    };
    let e = r.sum()?;
    if r.peek().is_some() || p.vars.len() != n {
        return Err(SYNTAX.into());
    }
    Ok((p, task, e))
}

// Guarded graph of a rational function. Keep all divisors, even ones
// that disappear when fractions are collected. A pole makes every t
// satisfy this graph, so no finite covering identity can certify it.
pub(super) struct Quotient {
    pub(super) scale: Expr,
    pub(super) coefficients: (polynomial::Terms, crate::Int),
    pub(super) source: Vec<Expr>,
    pub(super) query: Expr,
    pub(super) guards: Vec<Expr>,
}
impl Expr {
    fn variable_division(&self) -> bool {
        match self {
            Self::Apply(op, a, b) => {
                (*op == '/' && b.depends_on_variables())
                    || a.variable_division()
                    || b.variable_division()
            }
            Self::Power(x, _) => x.variable_division(),
            _ => false,
        }
    }

    fn fraction(&self, guards: &mut Vec<Expr>) -> Result<(Expr, Expr)> {
        let one = || Self::Number(Q::one());
        let mul = |a, b| {
            if a == one() {
                b
            } else if b == one() {
                a
            } else {
                binary('*', a, b)
            }
        };
        if !self.variable_division() {
            return Ok((self.clone(), one()));
        }
        let pair = match self {
            Self::Apply(op, a, b) => {
                let (x, s) = a.fraction(guards)?;
                let (y, t) = b.fraction(guards)?;
                match op {
                    '/' => {
                        y.nonzero_factors(guards);
                        (mul(x, t), mul(s, y))
                    }
                    '*' => (mul(x, y), mul(s, t)),
                    _ => (binary(*op, mul(x, t.clone()), mul(y, s.clone())), mul(s, t)),
                }
            }
            Self::Power(x, k) => {
                let (n, d) = x.fraction(guards)?;
                (Self::Power(Box::new(n), *k), Self::Power(Box::new(d), *k))
            }
            _ => return Err(SYNTAX.into()),
        };
        pair.0.lower()?;
        pair.1.lower()?;
        Ok(pair)
    }

    fn nonzero_factors(&self, guards: &mut Vec<Expr>) {
        match self {
            Self::Apply('*', a, b) => {
                a.nonzero_factors(guards);
                b.nonzero_factors(guards)
            }
            Self::Power(x, k) if *k > 0 => x.nonzero_factors(guards),
            _ if !guards.contains(self) => guards.push(self.clone()),
            _ => {}
        }
    }
}
