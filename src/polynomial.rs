//! Exact arithmetic for the bounded polynomial decision graph.
use crate::{Int, Nat, Rational as Q, Result};
use indexmap::IndexSet;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub type Terms = Vec<(Vec<usize>, Int)>;
type Polynomial = BTreeMap<Vec<usize>, Int>;
pub type Interval = (Q, Q);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Binary {
    Add,
    Sub,
    Mul,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Op {
    Variable(usize),
    Constant(Q),
    Apply(Binary, usize, usize),
}

pub struct PolynomialTest {
    pub(crate) expression: Value,
    code: Vec<Step>,
    denominator: Int,
    values: Vec<(Int, Int)>,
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
fn compile(v: &Value, n: usize, code: &mut IndexSet<Op>) -> Result<usize> {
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
    Ok(code.insert_full(op).0)
}

// All values in a register have the same positive denominator on every
// box. Factor those denominators out once, keeping the search integral.
enum Step {
    Variable(usize),
    Constant(Int),
    Product(usize, usize),
    Sum {
        a: usize,
        b: usize,
        left: Int,
        right: Int,
    },
}
fn scale(code: IndexSet<Op>) -> (Vec<Step>, Int) {
    let mut denominators = Vec::<Int>::with_capacity(code.len());
    let mut program = Vec::with_capacity(code.len());
    for op in code {
        let (step, d) = match op {
            Op::Variable(j) => (Step::Variable(j), Int::one()),
            Op::Constant(c) => {
                let (n, d) = c.into_raw();
                (Step::Constant(n), d)
            }
            Op::Apply(Binary::Mul, a, b) => {
                (Step::Product(a, b), &denominators[a] * &denominators[b])
            }
            Op::Apply(kind, a, b) => {
                let d = denominators[a].lcm(&denominators[b]);
                let left = &d / &denominators[a];
                let right = &d / &denominators[b];
                (
                    Step::Sum {
                        a,
                        b,
                        left,
                        right: if kind == Binary::Sub { -right } else { right },
                    },
                    d,
                )
            }
        };
        program.push(step);
        denominators.push(d);
    }
    (program, denominators.pop().unwrap())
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

fn expand(n: usize, code: &[Step]) -> Polynomial {
    let mut terms = Vec::<Polynomial>::with_capacity(code.len());
    for step in code {
        let mut p = Polynomial::new();
        match step {
            Step::Constant(c) => {
                p.insert(vec![0; n], c.clone());
            }
            Step::Variable(j) => {
                let mut m = vec![0; n];
                m[*j] = 1;
                p.insert(m, Int::one());
            }
            Step::Product(a, b) => {
                for (u, i) in &terms[*a] {
                    for (v, j) in &terms[*b] {
                        let powers = u.iter().zip(v).map(|(x, y)| x + y).collect();
                        *p.entry(powers).or_default() += i * j;
                    }
                }
            }
            Step::Sum { a, b, left, right } => {
                for (index, factor) in [(*a, left), (*b, right)] {
                    for (m, c) in &terms[index] {
                        *p.entry(m.clone()).or_default() += c * factor;
                    }
                }
            }
        }
        p.retain(|_, c| !c.is_zero());
        terms.push(p);
    }
    terms.pop().unwrap()
}

// A value or identity needs its scale, unlike a sign test. The caller
// has already bounded expansion and lowered powers and scalar division.
pub(crate) fn exact(n: usize, expr: &Value) -> Result<(Terms, Int)> {
    let mut ops = IndexSet::new();
    compile(expr, n, &mut ops)?;
    let (code, denominator) = scale(ops);
    Ok((expand(n, &code).into_iter().collect(), denominator))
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
        let mut ops = IndexSet::new();
        compile(&expression, bounds.len(), &mut ops)?;
        let (code, denominator) = scale(ops);
        let terms = primitive(expand(bounds.len(), &code).into_iter().collect());
        let values = Vec::with_capacity(code.len());
        Ok(Self {
            expression,
            code,
            denominator,
            terms,
            values,
        })
    }
    pub fn expression(&self) -> &Value {
        &self.expression
    }
    pub fn terms(&self) -> &Terms {
        &self.terms
    }
    pub(crate) fn interval(&mut self, lo: &[Nat], cap: &[Nat]) -> &(Int, Int) {
        let values = &mut self.values;
        values.clear();
        for step in &self.code {
            let range = match step {
                Step::Constant(c) => (c.clone(), c.clone()),
                Step::Variable(j) => (Int::from(lo[*j].clone()), Int::from(&lo[*j] + &cap[*j])),
                Step::Product(a, b) => {
                    let (x, y) = &values[*a];
                    let (u, v) = &values[*b];
                    let products = [x * u, x * v, y * u, y * v];
                    (
                        products.iter().min().unwrap().clone(),
                        products.into_iter().max().unwrap(),
                    )
                }
                Step::Sum { a, b, left, right } => {
                    let (x, y) = &values[*a];
                    let (u, v) = &values[*b];
                    let (u, v) = if right.is_negative() { (v, u) } else { (u, v) };
                    (x * left + u * right, y * left + v * right)
                }
            };
            values.push(range);
        }
        values.last().unwrap()
    }
    // Only a requested trace needs rational endpoints.
    pub(crate) fn endpoints(&self) -> Interval {
        let (x, y) = self.values.last().unwrap();
        let q = |z: &Int| Q::new(z.clone(), self.denominator.clone());
        (q(x), q(y))
    }
}

/// Substitute x_j = h + u_j. When fixed, the remaining u_j is zero.
pub(crate) fn translate(poly: &Terms, j: usize, h: &Nat, fixed: bool) -> Terms {
    if h.is_zero() {
        if !fixed {
            return poly.clone();
        }
        return primitive(poly.iter().filter(|(m, _)| m[j] == 0).cloned().collect());
    }
    let h = Int::from(h.clone());
    let mut out = Polynomial::new();
    for (m, c) in poly {
        let degree = m[j];
        if degree == 0 {
            *out.entry(m.clone()).or_default() += c;
            continue;
        }
        if fixed {
            let mut k = m.clone();
            k[j] = 0;
            *out.entry(k).or_default() += c * h.pow(degree as u32);
            continue;
        }
        // Consecutive binomial coefficients share all previous powers.
        let mut weight = c.clone();
        for i in (0..=degree).rev() {
            let mut k = m.clone();
            k[j] = i;
            *out.entry(k).or_default() += &weight;
            if i > 0 {
                weight = weight * &h * i / (degree - i + 1);
            }
        }
    }
    primitive(out.into_iter().collect())
}
