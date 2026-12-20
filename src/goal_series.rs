//! Compile formal identities into a finite prefix of exact sequence
//! obligations. Only prior coefficients may occur in a step. Keep terms
//! symbolic so closed arithmetic and replay stay with the model engine.
use super::{model, Expr, ReadMode, Result, Q};
use num_traits::{One, Zero};
use std::rc::Rc;

const INVALID: &str = "expected a causal rational power series";
const LIMIT: &str = "coefficient expansion limit";

pub(crate) struct Rule {
    pub name: String,
    pub order: usize,
    pub initial: Vec<Q>,
    pub rhs: String,
}

#[derive(Clone)]
enum Term {
    Known(Q),
    Step(usize),
    Binary(Rc<(Self, char, Self)>, usize),
    Later,
}
impl Term {
    fn zero() -> Self {
        Self::Known(Q::zero())
    }
    fn integer(n: usize) -> Self {
        Self::Known(Q::from_integer(n.into()))
    }
    fn size(&self) -> usize {
        match self {
            Self::Binary(_, n) => *n,
            _ => 1,
        }
    }
    fn show(&self, rows: &mut Vec<String>) -> Result<String> {
        Ok(self.render(rows, 0)?.0)
    }
    // Preserve grouping and count each scalar-reader atom, including the
    // index of each reference. Share a step before reaching its limit.
    fn render(&self, rows: &mut Vec<String>, parent: usize) -> Result<(String, usize)> {
        match self {
            Self::Known(q) if q.is_integer() && q >= &Q::zero() => Ok((q.to_string(), 1)),
            Self::Known(q) => Ok((format!("({q})"), 3)),
            Self::Step(j) => Ok((format!("c({j})"), 2)),
            Self::Binary(e, _) => {
                let (a, op, b) = e.as_ref();
                let priority = if matches!(op, '+' | '-') { 1 } else { 2 };
                let mut x = a.render(rows, priority)?;
                let mut y = b.render(rows, priority + 1)?;
                while x.1 + y.1 > 46 {
                    let part = if x.1 >= y.1 { &mut x } else { &mut y };
                    *part = record(rows, std::mem::take(&mut part.0))?.render(rows, 0)?;
                }
                let s = format!("{}{op}{}", x.0, y.0);
                if priority < parent {
                    Ok((format!("({s})"), x.1 + y.1 + 1))
                } else {
                    Ok((s, x.1 + y.1))
                }
            }
            Self::Later => Err(INVALID.into()),
        }
    }

    fn apply(&self, op: char, b: &Self) -> Result<Self> {
        use Term::*;
        match (self, op, b) {
            (_, '/', Known(q)) if q.is_zero() => Err(INVALID.into()),
            (_, '/', Step(_) | Binary(..) | Later) => Err(INVALID.into()),
            (Known(q), '*', _) | (_, '*', Known(q)) if q.is_zero() => Ok(Self::zero()),
            (Later, _, _) | (_, _, Later) => Ok(Later),
            (Known(q), '+', _) if q.is_zero() => Ok(b.clone()),
            (_, '+' | '-', Known(q)) if q.is_zero() => Ok(self.clone()),
            (Known(q), '*', _) if q.is_one() => Ok(b.clone()),
            (_, '*' | '/', Known(q)) if q.is_one() => Ok(self.clone()),
            (Known(x), op, Known(y)) => {
                let v = match op {
                    '+' => x + y,
                    '-' => x - y,
                    '*' => x * y,
                    '/' => x / y,
                    _ => return Err(INVALID.into()),
                };
                if v.numer().bits() + v.denom().bits() > 1024 {
                    return Err(LIMIT.into());
                }
                Ok(Known(v))
            }
            _ => {
                let size = 1 + self.size() + b.size();
                if size > 4096 {
                    return Err(LIMIT.into());
                }
                Ok(Binary(Rc::new((self.clone(), op, b.clone())), size))
            }
        }
    }
}

fn record(rows: &mut Vec<String>, s: String) -> Result<Term> {
    if let Some(i) = rows.iter().position(|v| v == &s) {
        return Ok(Term::Step(i + 1));
    }
    if rows.len() >= 64 {
        return Err(LIMIT.into());
    }
    rows.push(s);
    Ok(Term::Step(rows.len()))
}

fn product(a: &[Term], b: &[Term], k: usize) -> Result<Term> {
    (0..=k).try_fold(Term::zero(), |sum, j| {
        sum.apply('+', &a[j].apply('*', &b[k - j])?)
    })
}

fn expand(e: &Expr, variables: &[Vec<Term>], n: usize) -> Result<Vec<Term>> {
    let constant = |q: Q| {
        let mut v = vec![Term::zero(); n + 1];
        v[0] = Term::Known(q);
        v
    };
    match e {
        Expr::Number(q) => Ok(constant(q.clone())),
        Expr::Variable(j) => Ok(variables[*j].clone()),
        Expr::Apply(op, a, b) => {
            let (a, b) = (expand(a, variables, n)?, expand(b, variables, n)?);
            let mut out = Vec::new();
            for k in 0..=n {
                let c = match op {
                    '+' | '-' => a[k].apply(*op, &b[k])?,
                    '*' => product(&a, &b, k)?,
                    '/' => {
                        // Compare coefficients of denominator times quotient.
                        let mut v = a[k].clone();
                        if k > 0 {
                            v = v.apply('-', &product(&b[1..], &out, k - 1)?)?
                        }
                        v.apply('/', &b[0])?
                    }
                    _ => return Err(INVALID.into()),
                };
                out.push(c)
            }
            Ok(out)
        }
        Expr::Power(a, k) if *k <= 8 => {
            let a = expand(a, variables, n)?;
            let mut v = a.clone();
            for power in 2..=*k {
                v = (0..=n)
                    .map(|j| {
                        if power != 2 {
                            return product(&a, &v, j);
                        }
                        // Pair the off-diagonal terms of the same product.
                        (0..=j / 2).try_fold(Term::zero(), |sum, i| {
                            let t = a[i].apply('*', &a[j - i])?;
                            sum.apply(
                                '+',
                                &if i * 2 == j {
                                    t
                                } else {
                                    Term::integer(2).apply('*', &t)?
                                },
                            )
                        })
                    })
                    .collect::<Result<_>>()?
            }
            Ok(v)
        }
        _ => Err(INVALID.into()),
    }
}

fn factor(n: usize, k: usize) -> Term {
    Term::integer((1..=k).map(|j| n + j).product())
}

pub(crate) fn compile(z: &str, rules: &[Rule], expression: &str, n: usize) -> Result<String> {
    // A derivative of order k in the observation reads k extra terms.
    let extra = expression
        .split(|c| c != '\'')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let last = n.checked_add(extra).ok_or(LIMIT)?;
    if last > 12 || rules.is_empty() || rules.len() > 4 {
        return Err(LIMIT.into());
    }
    let mut symbols = model::Symbols::new();
    let mut axes = Vec::new();
    symbols.insert(z.into(), model::Object::Scalar(Expr::Variable(0)));
    for (i, r) in rules.iter().enumerate() {
        if r.order > 4 || r.initial.len() != r.order.max(1) {
            return Err(INVALID.into());
        }
        for k in 0..r.order.max(1) {
            axes.push((i, k));
            let name = format!("{}{}", r.name, "_".repeat(k));
            symbols.insert(name, model::Object::Scalar(Expr::Variable(axes.len())));
        }
    }
    let parse = |s: &str| {
        if s.len() > 1024
            || !s
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || " +-*^/()'".contains(c))
        {
            return Err(INVALID.to_string());
        }
        let mut checks = vec![];
        let e = model::read_expr(
            &s.replace('\'', "_"),
            &symbols,
            &mut checks,
            ReadMode::Eager,
        )?;
        if !checks.is_empty() {
            return Err(INVALID.to_string());
        }
        Ok(e)
    };
    let rhs = rules
        .iter()
        .map(|r| parse(&r.rhs))
        .collect::<Result<Vec<_>>>()?;
    let target = parse(expression)?;
    let mut known = vec![vec![Term::Later; last + 5]; rules.len()];
    for (i, r) in rules.iter().enumerate() {
        for j in 0..r.order {
            known[i][j] = Term::Known(r.initial[j].clone()).apply('/', &factor(0, j))?;
        }
    }
    let variables_at = |known: &[Vec<Term>], degree: usize| -> Result<Vec<Vec<Term>>> {
        let mut variable = vec![Term::zero(); degree + 1];
        if degree > 0 {
            variable[1] = Term::integer(1)
        }
        let mut vars = vec![variable];
        for &(i, k) in &axes {
            vars.push(
                (0..=degree)
                    .map(|j| factor(j, k).apply('*', &known[i][j + k]))
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        Ok(vars)
    };
    let mut rows = Vec::new();
    for degree in 0..=last {
        let vars = variables_at(&known, degree)?;
        for (i, r) in rules.iter().enumerate() {
            let j = degree + r.order;
            if j > last && degree > 0 {
                continue;
            }
            let term =
                expand(&rhs[i], &vars, degree)?[degree].apply('/', &factor(degree, r.order))?;
            // Check regularity at zero even if no new term is needed.
            if j > last {
                term.show(&mut rows)?;
                continue;
            }
            if j == 0 {
                if !matches!(&term,Term::Known(q) if q==&r.initial[0]) {
                    return Err(INVALID.into());
                }
                known[i][j] = term;
            } else {
                let s = term.show(&mut rows)?;
                known[i][j] = record(&mut rows, s)?;
            }
        }
    }
    let variables = variables_at(&known, n)?;
    let answer = expand(&target, &variables, n)?[n].show(&mut rows)?;
    if rows.is_empty() {
        return Ok(format!("Evaluate {answer}"));
    }
    Ok(format!(
        "Model seq real c {}={}; find {answer}",
        rows.len(),
        rows.join(",")
    ))
}
