//! Exact arithmetic for the bounded polynomial decision graph.
use crate::{Int, Nat, Rational as Q, Result};
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub type Terms = Vec<(Vec<usize>, Int)>;
type Polynomial = BTreeMap<Vec<usize>, Q>;
pub type Interval = (Q, Q);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Binary {
    Add,
    Sub,
    Mul,
}
#[derive(Clone, Debug)]
enum Op {
    Variable(usize),
    Constant(Q),
    Apply(Binary, usize, usize),
}

pub struct PolynomialTest {
    pub(crate) expression: Value,
    code: Vec<Op>,
    pub(crate) terms: Terms,
}
pub fn rational(v: &Value) -> Result<Q> {
    let s = match v {
        Value::String(s) => s.as_str(),
        Value::Number(n) => n.as_str(),
        _ => return Err("expected a rational number".into()),
    };
    if let Ok(q) = s.parse::<Q>() {
        return Ok(q);
    }
    let (base, e) = match s.split_once(['e', 'E']) {
        Some((base, e)) => (base, e.parse::<i32>().map_err(|_| "invalid exponent")?),
        None => (s, 0),
    };
    let (a, b) = base.split_once('.').unwrap_or((base, ""));
    let digits = format!("{a}{b}")
        .parse::<Int>()
        .map_err(|_| "invalid rational number")?;
    let scale = i32::try_from(b.len())
        .ok()
        .and_then(|n| n.checked_sub(e))
        .ok_or("exponent out of range")?;
    let power = Int::from(10).pow(scale.unsigned_abs());
    Ok(if scale < 0 {
        Q::from_integer(digits * power)
    } else {
        Q::new(digits, power)
    })
}

// Postorder instructions keep interval evaluation separate from expression parsing.
fn compile(v: &Value, n: usize, code: &mut Vec<Op>) -> Result<usize> {
    let op = if let Some(row) = v.as_array() {
        let [op, x, y] = row.as_slice() else {
            return Err("expected a binary expression".into());
        };
        let binary = match op.as_str() {
            Some("+") => Binary::Add,
            Some("-") => Binary::Sub,
            Some("*") => Binary::Mul,
            _ => return Err("expected +, - or *".into()),
        };
        Op::Apply(binary, compile(x, n, code)?, compile(y, n, code)?)
    } else if let Some(name) = v.as_str().and_then(|s| s.strip_prefix('x')) {
        let j = name.parse::<usize>().map_err(|_| "invalid variable")?;
        if j >= n || name != j.to_string() {
            return Err("unknown variable".into());
        }
        Op::Variable(j)
    } else {
        Op::Constant(rational(v)?)
    };
    code.push(op);
    Ok(code.len() - 1)
}

fn enclose(code: &[Op], bounds: &[Interval]) -> Interval {
    let mut values = Vec::<Interval>::with_capacity(code.len());
    for op in code {
        let r = match op {
            Op::Constant(c) => (c.clone(), c.clone()),
            Op::Variable(j) => bounds[*j].clone(),
            Op::Apply(op, a, b) => {
                let (x, y) = &values[*a];
                let (u, v) = &values[*b];
                match op {
                    Binary::Add => (x + u, y + v),
                    Binary::Sub => (x - v, y - u),
                    Binary::Mul => {
                        let p = [x * u, x * v, y * u, y * v];
                        (
                            p.iter().min().unwrap().clone(),
                            p.into_iter().max().unwrap(),
                        )
                    }
                }
            }
        };
        values.push(r);
    }
    values.pop().unwrap()
}

fn guard(v: &Value, bounds: &[Nat]) -> Result<Interval> {
    if let Some(row) = v.as_array() {
        let [op, a, b] = row.as_slice() else {
            return Err("expected a binary expression".into());
        };
        let (x, y) = guard(a, bounds)?;
        let (u, z) = guard(b, bounds)?;
        match op.as_str() {
            Some("+") => Ok((x + u, y + z)),
            Some("-") => Ok((x - z, y - u)),
            Some("*") => {
                let p = [&x * &u, &x * &z, &y * &u, &y * &z];
                let lo = if a == b && !x.is_positive() && !y.is_negative() {
                    Q::zero()
                } else {
                    p.iter().min().unwrap().clone()
                };
                Ok((lo, p.into_iter().max().unwrap()))
            }
            _ => Err("invalid radicand".into()),
        }
    } else if let Some(name) = v.as_str().and_then(|s| s.strip_prefix('x')) {
        let j = name.parse::<usize>().map_err(|_| "invalid variable")?;
        Ok((
            Q::zero(),
            Q::from_integer(bounds.get(j).ok_or("unknown variable")?.clone().into()),
        ))
    } else {
        let c = rational(v)?;
        Ok((c.clone(), c))
    }
}

fn lower(v: &Value, bounds: &[Nat]) -> Result<Value> {
    if v[0] != "-" || v[1][0] != "/" {
        return Ok(v.clone());
    }
    let f = &v[1][1];
    let rad = &v[1][2];
    let t = &v[2];
    if v.as_array().map(Vec::len) != Some(3)
        || v[1].as_array().map(Vec::len) != Some(3)
        || rad[0] != "sqrt"
        || rad.as_array().map(Vec::len) != Some(2)
        || !rational(f)?.is_positive()
        || !rational(t)?.is_positive()
    {
        return Err("expected a positive numerator and threshold".into());
    }
    if !guard(&rad[1], bounds)?.0.is_positive() {
        return Err("could not establish a positive radicand".into());
    }
    Ok(json!(["-", ["*", f, f], ["*", ["*", t, t], rad[1]]]))
}

fn expand(n: usize, code: &[Op]) -> Polynomial {
    let mut stack: Vec<Polynomial> = vec![];
    for op in code {
        let p = match op {
            Op::Constant(c) => BTreeMap::from([(vec![0; n], c.clone())]),
            Op::Variable(j) => {
                let mut e = vec![0; n];
                e[*j] = 1;
                BTreeMap::from([(e, Q::one())])
            }
            Op::Apply(op, _, _) => {
                let b = stack.pop().unwrap();
                let mut a = stack.pop().unwrap();
                if *op == Binary::Mul {
                    let mut out = Polynomial::new();
                    for (u, i) in &a {
                        for (v, j) in &b {
                            let powers = u.iter().zip(v).map(|(x, y)| x + y).collect();
                            *out.entry(powers).or_default() += i * j;
                        }
                    }
                    out
                } else {
                    for (v, j) in b {
                        *a.entry(v).or_default() += if *op == Binary::Add { j } else { -j };
                    }
                    a
                }
            }
        };
        stack.push(p);
    }
    stack.pop().unwrap()
}

fn primitive(mut p: Terms) -> Terms {
    p.retain(|(_, c)| !c.is_zero());
    let mut divisor = Int::zero();
    for (_, c) in &p {
        divisor = divisor.gcd(c);
        if divisor.is_one() {
            return p;
        }
    }
    for (_, c) in &mut p {
        *c /= &divisor;
    }
    p
}

impl PolynomialTest {
    pub fn new(bounds: &[Nat], expr: &Value) -> Result<Self> {
        let expression = lower(expr, bounds)?;
        let mut code = Vec::new();
        compile(&expression, bounds.len(), &mut code)?;
        let poly = expand(bounds.len(), &code);
        let d = poly.values().fold(Int::one(), |acc, q| acc.lcm(q.denom()));
        let terms = primitive(
            poly.into_iter()
                .map(|(m, c)| (m, c.numer() * (&d / c.denom())))
                .collect(),
        );
        Ok(Self {
            expression,
            code,
            terms,
        })
    }
    pub fn expression(&self) -> &Value {
        &self.expression
    }
    pub fn terms(&self) -> &Terms {
        &self.terms
    }
    pub(crate) fn interval(&self, lo: &[Nat], cap: &[Nat]) -> Interval {
        let bounds: Vec<_> = lo
            .iter()
            .zip(cap)
            .map(|(x, c)| {
                (
                    Q::from_integer(x.clone().into()),
                    Q::from_integer((x + c).into()),
                )
            })
            .collect();
        enclose(&self.code, &bounds)
    }
}

/// Substitute x_j = h + u_j. When fixed, the remaining u_j is zero.
pub(crate) fn translate(poly: &Terms, j: usize, h: &Nat, fixed: bool) -> Terms {
    if h.is_zero() && !fixed {
        return poly.clone();
    }
    let mut out = BTreeMap::<Vec<usize>, Int>::new();
    for (m, c) in poly {
        let degree = m[j];
        let mut choose = Int::one();
        for i in 0..=if fixed { 0 } else { degree } {
            let mut k = m.clone();
            k[j] = i;
            let power = Int::from(h.pow((degree - i) as u32));
            *out.entry(k).or_default() += c * &choose * power;
            choose = choose * (degree - i) / (i + 1);
        }
    }
    primitive(out.into_iter().collect())
}
