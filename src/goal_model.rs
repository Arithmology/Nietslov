//! Declarative observations. Objects and named relations disappear into
//! simultaneous polynomial constraints. Domains restrict witnesses. A direct
//! guard may also exclude a factor of a proved covering polynomial.
use super::{binary, list, scalar, Check, Expr, Goal, Problem, Reader, LIMIT, Q, SYNTAX};
use crate::{goal::Answer, polynomial::Terms, Int, Result};
use num_traits::{Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;

#[path = "goal_bounds.rs"]
pub(super) mod bounds;
#[path = "goal_critical.rs"]
mod critical;
#[path = "goal_feasible.rs"]
mod feasible;
#[path = "goal_integers.rs"]
mod integers;
#[path = "goal_observables.rs"]
mod observables;
#[path = "goal_parameter.rs"]
mod parameter;
#[path = "goal_real.rs"]
mod real;
#[path = "goal_reductions.rs"]
mod reductions;
#[path = "goal_sparse.rs"]
mod sparse;
pub(in crate::goal) use parameter::Objective;

const INVALID: &str = "invalid model declaration";
const DOMAIN: &str = "model domain violation";
const MAX: usize = 64;

pub(super) enum Object {
    Scalar(Expr),
    Point([Expr; 2]),
    Polynomial(Vec<Expr>),
    Sequence(usize, usize, Vec<Expr>),
}

pub(super) type Symbols = BTreeMap<String, Object>;

pub(super) fn name(s: &str) -> Result<&str> {
    let s = s.trim();
    if s.len() > 24
        || !s.starts_with(|c: char| c.is_ascii_alphabetic())
        || !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        || matches!(
            s,
            "sum"
                | "mean"
                | "total"
                | "avg"
                | "i"
                | "sqrt"
                | "abs"
                | "sumsq"
                | "product"
                | "real"
                | "natural"
                | "integer"
                | "positive"
                | "nonnegative"
                | "find"
                | "rel"
                | "poly"
                | "let"
                | "seq"
                | "point"
        )
    {
        return Err(INVALID.into());
    }
    Ok(s)
}

fn number(n: usize) -> Expr {
    Expr::Number(Q::from_integer(n.into()))
}

impl Reader<'_> {
    fn identifier(&mut self) -> &str {
        let s = self.text.trim_start();
        let n = s
            .bytes()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
            .count();
        self.text = &s[n..];
        &s[..n]
    }

    pub(super) fn symbol(&mut self, symbols: &Symbols) -> Result<Expr> {
        let id = self.identifier().to_owned();
        // A declared object (including a polynomial or sequence) owns its
        // name. All other calls use the same expression reader as Evaluate.
        if self.peek() == Some('(') && !symbols.contains_key(&id) {
            return self.reduction(&id);
        }
        let index = |arg: Expr| -> Result<usize> {
            let q = scalar::closed(&arg)?;
            if !q.is_integer() {
                return Err(INVALID.into());
            }
            q.to_integer().to_usize().ok_or_else(|| INVALID.into())
        };
        match symbols.get(&id).ok_or("undeclared object")? {
            Object::Scalar(x) => Ok(x.clone()),
            Object::Point(xs) if self.eat('.') => match self.identifier() {
                "x" => Ok(xs[0].clone()),
                "y" => Ok(xs[1].clone()),
                _ => Err(INVALID.into()),
            },
            Object::Polynomial(cs) if self.eat('(') => {
                let x = self.group(')')?;
                x.lower()?;
                let mut it = cs.iter().rev();
                let mut p = it.next().ok_or(INVALID)?.clone();
                for c in it {
                    p = binary('+', binary('*', p, x.clone()), c.clone());
                    p.lower()?;
                }
                Ok(p)
            }
            Object::Polynomial(cs) if self.eat('[') => {
                let arg = self.group(']')?;
                let j = index(arg.clone())?;
                self.checks
                    .push(Check::evaluation(arg, Q::from_integer(j.into())));
                cs.get(j).cloned().ok_or_else(|| INVALID.into())
            }
            Object::Sequence(series, _, xs) if self.eat('(') => {
                let arg = self.group(')')?;
                let j = index(arg.clone())?;
                let Some(entry) = j.checked_sub(1).and_then(|k| xs.get(k)) else {
                    return Err("sequence index out of bounds".into());
                };
                self.checks.push(match entry {
                    Expr::Number(q) => Check::entry(*series, j, arg, q.clone(), false),
                    _ => Check::evaluation(arg, Q::from_integer(j.into())),
                });
                Ok(entry.clone())
            }
            _ => Err("invalid object use".into()),
        }
    }
}

pub(super) fn expression(text: &str, symbols: &Symbols, checks: &mut Vec<Check>) -> Result<Expr> {
    let e = read_expr(text, symbols, checks, super::ReadMode::Eager)?;
    e.lower()?;
    Ok(e)
}

pub(super) fn read_expr(
    text: &str,
    symbols: &Symbols,
    checks: &mut Vec<Check>,
    mode: super::ReadMode,
) -> Result<Expr> {
    let mut r = Reader {
        text,
        names: &mut vec![],
        definitions: &[],
        symbols: Some(symbols),
        checks,
        left: if matches!(mode, super::ReadMode::Shared | super::ReadMode::Terms) {
            256
        } else {
            48
        },
        mode,
    };
    let e = r.sum()?;
    if r.checks.len() > 256 {
        return Err(LIMIT.into());
    }
    if r.peek().is_some() {
        return Err(SYNTAX.into());
    }
    Ok(e)
}

#[derive(Clone, Copy)]
enum Test {
    Positive,
    Nonnegative,
    Nonzero,
    Integer,
}

pub(in crate::goal) struct Guard {
    expr: Expr,
    test: Test,
    terms: Terms,
    den: Int,
}

impl Guard {
    pub(super) fn comparison(a: Expr, op: &str, b: Expr) -> Self {
        let expr = if op.starts_with('<') {
            binary('-', b, a)
        } else {
            binary('-', a, b)
        };
        let test = match op {
            "!=" | "≠" => Test::Nonzero,
            "<" | ">" => Test::Positive,
            _ => Test::Nonnegative,
        };
        Self {
            expr,
            test,
            terms: vec![],
            den: 1.into(),
        }
    }

    pub(super) fn compile(&mut self, n: usize) -> Result<()> {
        (self.terms, self.den) = self.expr.compile(n)?;
        Ok(())
    }

    pub(in crate::goal) fn cancellable(&self) -> Option<&Terms> {
        matches!(self.test, Test::Nonzero | Test::Positive).then_some(&self.terms)
    }

    pub(in crate::goal) fn fixed_guard(&self, origin: &[Q], direction: &[Q]) -> bool {
        !matches!(self.test, Test::Integer)
            && self
                .terms
                .iter()
                .all(|(m, _)| m.iter().zip(direction).all(|(&k, b)| k == 0 || b.is_zero()))
            && self.holds(&(Problem::evaluate_terms(&self.terms, origin) / &self.den))
    }

    // A coordinate sign restriction, including forms such as d - 0 ≥ 0.
    pub(in crate::goal) fn nonnegative_axis(&self) -> Option<usize> {
        let [(powers, c)] = self.terms.as_slice() else {
            return None;
        };
        if !matches!(self.test, Test::Nonnegative)
            || c <= &Int::zero()
            || self.den <= Int::zero()
            || powers.iter().sum::<usize>() != 1
        {
            return None;
        }
        powers.iter().position(|k| *k == 1)
    }
    pub(in crate::goal) fn finite(&self) -> (&Terms, &Int) {
        (&self.terms, &self.den)
    }
    pub(super) fn holds(&self, q: &Q) -> bool {
        match self.test {
            Test::Positive => q > &Q::zero(),
            Test::Nonnegative => q >= &Q::zero(),
            Test::Nonzero => !q.is_zero(),
            Test::Integer => q.is_integer(),
        }
    }
    pub(in crate::goal) fn claim(&self) -> String {
        let e = self.expr.lean_over("Rat");
        match self.test {
            Test::Positive => format!("0 < {e}"),
            Test::Nonnegative => format!("0 ≤ {e}"),
            Test::Nonzero => format!("{e} ≠ 0"),
            Test::Integer => format!("({e}).den = 1"),
        }
    }
}

// Identify the one coordinate in a normalized affine polynomial.
fn axis(terms: &Terms) -> Option<(usize, &Int, Option<&Int>)> {
    let mut axis = None;
    let mut offset = None;
    for (m, c) in terms {
        match m.iter().sum::<usize>() {
            0 => offset = Some(c),
            1 if axis.is_none() && !c.is_zero() => {
                axis = Some((m.iter().position(|&d| d == 1)?, c))
            }
            _ => return None,
        }
    }
    let (j, scale) = axis?;
    Some((j, scale, offset))
}

// In a*x + b = c*y^2 with positive a,c and both coordinates
// integral, x >= L implies y^2 >= ceil((a*L+b)/c). The next square
// gives another valid lower bound for x. Ignore all other monomials.
fn square_lower_bound(row: &Terms, j: usize, axes: &[(bool, bool)], limit: &Int) -> Option<Int> {
    let (mut scale, mut constant, mut square) = (None, Int::zero(), None);
    for (m, c) in row {
        match m.iter().sum::<usize>() {
            0 => constant = c.clone(),
            1 if m[j] == 1 => scale = Some(c),
            2 if square.is_none() && m[j] == 0 && axes[m.iter().position(|&e| e == 2)?].0 => {
                square = Some(c)
            }
            _ => return None,
        }
    }
    let (a, c) = (scale?, square?);
    if a.is_zero() || c.is_zero() || a.signum() == c.signum() {
        return None;
    }
    let b = constant * a.signum();
    let (a, c) = (a.abs(), c.abs());
    let bound = Q::new(&a * limit + &b, c.clone()).ceil().to_integer();
    if !bound.is_positive() {
        return None;
    }
    let root = (&bound - Int::from(1)).sqrt() + Int::from(1);
    Some(Q::new(c * root.pow(2) - b, a).ceil().to_integer())
}

impl Problem {
    // Collect the two independent facts about each coordinate. Extrema need
    // integrality alone. A finite index also needs nonnegativity.
    fn axes(&self, implied: bool) -> (Vec<(bool, bool)>, bool) {
        let mut axes = vec![(false, false); self.vars.len()];
        let mut extra = false;
        for g in &self.guards {
            match (&g.expr, g.test) {
                (Expr::Variable(j), Test::Integer) => axes[*j].0 = true,
                (_, Test::Nonnegative | Test::Positive) => {
                    // For an integer x, an increasing affine guard implies x >= 0
                    // exactly when it excludes -1. Keep stronger guards as filters.
                    if let Some((j, a, b)) = axis(&g.terms).filter(|(_, a, _)| a.is_positive()) {
                        let strict = matches!(g.test, Test::Positive);
                        let explicit = !strict && b.is_none();
                        axes[j].1 |=
                            explicit || implied && b.is_none_or(|b| b < a || strict && b == a);
                        extra |= !explicit;
                    } else {
                        extra = true;
                    }
                }
                _ => extra = true,
            }
        }
        (axes, extra)
    }

    fn natural_axes(&self, implied: bool) -> (bool, bool) {
        let (axes, extra) = self.axes(implied);
        (axes.into_iter().all(|(i, n)| i && n), extra)
    }

    pub(in crate::goal) fn filtered_domain(&self) -> bool {
        self.task == Goal::Determine
            && !self.guards.is_empty()
            && self.natural_axes(true) == (true, true)
    }

    pub(in crate::goal) fn use_filtered_index(&mut self) -> bool {
        if self.finite.is_none()
            && self.filtered_domain()
            && super::Domain::Inferred.bounds(self).is_ok()
        {
            self.finite = Some(super::Domain::Inferred);
            return true;
        }
        false
    }

    pub(in crate::goal) fn natural_domain(&self) -> bool {
        !self.guards.is_empty()
            && self.task == Goal::Determine
            && self.natural_axes(false) == (true, false)
    }

    // For an integer coordinate, a*x+b > 0 is equivalent to a*x+b >= 1
    // after clearing denominators. Round the endpoint toward the feasible set.
    fn tighten_integer_bounds(&mut self) -> Result<()> {
        let (axes, _) = self.axes(false);
        for g in &mut self.guards {
            let Some((j, a, b)) = axis(&g.terms) else {
                continue;
            };
            if !axes[j].0 || !matches!(g.test, Test::Positive | Test::Nonnegative) {
                continue;
            }
            let strict = matches!(g.test, Test::Positive);
            let endpoint = Q::new(
                Int::from(strict) - b.cloned().unwrap_or_default(),
                a.clone(),
            );
            let mut rounded = if a.is_positive() {
                endpoint.ceil()
            } else {
                endpoint.floor()
            };
            if a.is_positive() && self.task == Goal::Minimum && (strict || !rounded.is_zero()) {
                let lo = rounded.to_integer();
                if let Some(tighter) = self
                    .rows
                    .iter()
                    .filter_map(|(row, _)| square_lower_bound(row, j, &axes, &lo))
                    .max()
                {
                    rounded = rounded.max(Q::from_integer(tighter));
                }
            }
            if !strict && endpoint == rounded {
                continue;
            }
            let x = Expr::Variable(j);
            g.expr = if a.is_positive() {
                binary('-', x, Expr::Number(rounded))
            } else {
                binary('-', Expr::Number(rounded), x)
            };
            g.test = Test::Nonnegative;
            (g.terms, g.den) = g.expr.compile(self.vars.len())?;
        }
        Ok(())
    }

    // Read t = (a*x + b)/den from the normalized polynomial. Only an
    // invertible observation of one axis can transfer its guards to t.
    fn target_axis(&self) -> Option<(usize, &Int, Option<&Int>, &Int)> {
        let (_, terms, den) = self.target.as_ref()?;
        let (j, scale, offset) = axis(terms)?;
        Some((j, scale, offset, den))
    }

    fn target_tests(&self, j: usize) -> impl Iterator<Item = &Guard> {
        self.guards.iter().filter(move |g| {
            !matches!(g.test, Test::Integer)
                && g.terms.iter().all(|(m, _)| {
                    m.iter()
                        .enumerate()
                        .all(|(i, &d)| d == 0 || (i == j && d == 1))
                })
        })
    }

    pub(in crate::goal) fn nonnegative_target(&self) -> bool {
        let Some((j, scale, offset, den)) = self.target_axis() else {
            return false;
        };
        self.task == Goal::Determine
            && scale > &Int::zero()
            && den > &Int::zero()
            && offset.is_none_or(|b| b >= &Int::zero())
            && self.target_tests(j).any(|g| {
                matches!(g.test, Test::Positive | Test::Nonnegative)
                    && matches!(g.terms.as_slice(),[(m,c)] if m[j]==1 && *c>Int::zero())
                    && g.den > Int::zero()
            })
    }

    pub(in crate::goal) fn excluded(&self, t: &Q) -> bool {
        let Some((j, scale, offset, den)) = self.target_axis() else {
            return false;
        };
        let x = (t * den - offset.cloned().unwrap_or_default()) / scale;
        self.target_tests(j).any(|g| {
            let v = g
                .terms
                .iter()
                .map(|(m, c)| {
                    if m[j] == 1 {
                        &x * c
                    } else {
                        Q::from_integer(c.clone())
                    }
                })
                .sum::<Q>();
            !g.holds(&v)
        })
    }
    pub(in crate::goal) fn restrictions(&self) -> String {
        let Some((j, ..)) = self.target_axis() else {
            return String::new();
        };
        self.target_tests(j)
            .map(|g| g.claim().replace("Rat", "K"))
            .collect::<Vec<_>>()
            .join(" ∧ ")
    }

    pub(in crate::goal) fn admissible(&self, point: &[Q], left: &mut usize) -> Result<bool> {
        for g in &self.guards {
            *left = left
                .checked_sub(g.terms.len() + 1)
                .ok_or("budget exhausted")?;
        }
        Ok(self
            .guards
            .iter()
            .all(|g| g.holds(&(Self::evaluate_terms(&g.terms, point) / &g.den))))
    }

    pub(in crate::goal) fn admits_optional(
        &self,
        point: &[Option<Q>],
        left: &mut usize,
    ) -> Result<bool> {
        if self.guards.is_empty() {
            return Ok(true);
        }
        let values = point
            .iter()
            .take(self.vars.len())
            .cloned()
            .collect::<Option<Vec<_>>>()
            .ok_or(INVALID)?;
        self.admissible(&values, left)
    }

    // Prove the unrestricted implication as usual. Also check one closed
    // instance of the *whole* restricted problem, including the answer.
    pub(in crate::goal) fn guarded_theorem(
        &self,
        answer: &Answer,
        params: &str,
        claim: &str,
        proof: &str,
    ) -> Result<String> {
        // Some coordinates occur only in a guard or in the observation.
        // Their unrestricted existence binders can be intentionally unused.
        let render = |claim: &str, proof: &str| {
            let mut s = self.theorem(params, claim, proof);
            for i in 0..self.vars.len() {
                if self
                    .rows
                    .iter()
                    .all(|(ts, _)| ts.iter().all(|(m, _)| m[i] == 0))
                {
                    for prefix in ["v", "w"] {
                        let name = format!("{prefix}{i}");
                        s = s.replace(&name, &format!("_{name}"));
                    }
                }
            }
            s
        };
        if self.guards.is_empty() && !matches!(answer, Answer::Extremum { .. }) {
            return Ok(render(claim, proof));
        }
        let mut bind = String::new();
        let mut facts = self.guards.iter().map(Guard::claim).collect::<Vec<_>>();
        let (expr, value) = match answer {
            Answer::Determined { value, example } | Answer::Extremum { value, example, .. } => {
                for (i, key) in self.vars.iter().enumerate() {
                    bind += &format!("let v{i} : Rat := {}; ", example[key]);
                }
                facts.extend(
                    self.original
                        .iter()
                        .map(|e| format!("{} = 0", e.lean_over("Rat"))),
                );
                (&self.target.as_ref().ok_or(INVALID)?.0, value)
            }
            Answer::Value { value } => (&self.original[0], value),
            _ => return Err(INVALID.into()),
        };
        facts.push(format!("{} = ({value} : Rat)", expr.lean_over("Rat")));
        let (facts, exact) = scalar::conjunction(&facts);
        let instance = format!("({bind}{facts})");
        Ok(render(
            &format!("{instance} ∧ ({claim})"),
            &format!("And.intro {exact} ({proof})"),
        ))
    }
}

// One definition per relation, regardless of which inputs are observed.
// Capitals are points. Bodies are conjunctions in the same scalar language
// as user definitions. No lookup is keyed by a question or answer.
const LIBRARY:&[&str]=&[
    "rate(a,t,r)=t>0&a=t*r",
    "ratio(a,b,c,d)=b!=0&d!=0&a*d=b*c",
    "midpoint(A,B,M)=2*M.x=A.x+B.x&2*M.y=A.y+B.y",
    "distance(A,B,d)=d>=0&d^2=(A.x-B.x)^2+(A.y-B.y)^2",
    "collinear(A,B,C)=(B.x-A.x)*(C.y-A.y)=(B.y-A.y)*(C.x-A.x)",
    "translate(A,u,v,B)=B.x=A.x+u&B.y=A.y+v",
    "turn(A,C,B)=B.x-C.x=C.y-A.y&B.y-C.y=A.x-C.x",
    "reflectX(A,k,B)=A.x+B.x=2*k&B.y=A.y",
    "reflectY(A,k,B)=A.y+B.y=2*k&B.x=A.x",
    "parallel(A,B,C,D)=(B.x-A.x)*(D.y-C.y)=(B.y-A.y)*(D.x-C.x)&(A.x-B.x)^2+(A.y-B.y)^2>0&(C.x-D.x)^2+(C.y-D.y)^2>0",
    "perpendicular(A,B,C,D)=(B.x-A.x)*(D.x-C.x)+(B.y-A.y)*(D.y-C.y)=0&(A.x-B.x)^2+(A.y-B.y)^2>0&(C.x-D.x)^2+(C.y-D.y)^2>0",
];

fn call(s: &str) -> Result<(&str, &str)> {
    let (f, tail) = s.trim().split_once('(').ok_or(INVALID)?;
    Ok((name(f)?, tail.strip_suffix(')').ok_or(INVALID)?))
}

#[derive(Default)]
struct Model<'a> {
    wide_projection: bool,
    reals: usize,
    rational: u64,
    names: Vec<String>,
    symbols: Symbols,
    definitions: BTreeMap<&'a str, (&'a str, &'a str, bool)>,
    constraints: Vec<Expr>,
    guards: Vec<Guard>,
    checks: Vec<Check>,
}

impl<'a> Model<'a> {
    fn variable(&mut self, key: String) -> Result<Expr> {
        if self.names.len()
            >= if self.wide_projection {
                u16::BITS as usize
            } else {
                8
            }
        {
            return Err(LIMIT.into());
        }
        let x = Expr::Variable(self.names.len());
        self.names.push(key);
        Ok(x)
    }

    fn register(&mut self, key: &str, obj: Object) -> Result<()> {
        if self.definitions.contains_key(key.trim())
            || self.symbols.insert(name(key)?.to_string(), obj).is_some()
        {
            return Err(INVALID.into());
        }
        Ok(())
    }

    fn guard(&mut self, expr: Expr, test: Test) {
        self.guards.push(Guard {
            expr,
            test,
            terms: vec![],
            den: 1.into(),
        });
    }

    fn domain(&mut self, kind: &str, x: &Expr) -> Result<()> {
        match kind {
            "real" => {}
            "positive" => self.guard(x.clone(), Test::Positive),
            "natural" | "integer" | "nonnegative" => {
                if kind != "integer" {
                    self.guard(x.clone(), Test::Nonnegative)
                }
                if kind != "nonnegative" {
                    self.guard(x.clone(), Test::Integer)
                }
            }
            _ => return Err(INVALID.into()),
        }
        Ok(())
    }

    fn expr(&mut self, s: &str) -> Result<Expr> {
        expression(s, &self.symbols, &mut self.checks)
    }

    fn condition(&mut self, s: &str, local: Option<&Symbols>) -> Result<()> {
        if self.constraints.len() >= 8 && s.contains('=') && !s.contains(['!', '<', '>'])
            || self.guards.len() >= 256
        {
            return Err(LIMIT.into());
        }
        let symbols = local.unwrap_or(&self.symbols);
        for op in ["<=", ">=", "!=", "=", "<", ">"] {
            if let Some((a, b)) = s.split_once(op) {
                let a = expression(a, symbols, &mut self.checks)?;
                let b = expression(b, symbols, &mut self.checks)?;
                if op == "=" {
                    self.constraints.push(binary('-', a, b));
                } else {
                    self.guards.push(Guard::comparison(a, op, b));
                }
                return Ok(());
            }
        }
        Err("expected model comparison".into())
    }

    fn define(&mut self, s: &'a str, required: bool) -> Result<()> {
        let (head, body) = s.split_once('=').ok_or(INVALID)?;
        let (id, params) = call(head)?;
        if self.symbols.contains_key(id)
            || self
                .definitions
                .insert(id, (params, body, required))
                .is_some()
        {
            return Err(INVALID.into());
        }
        Ok(())
    }

    fn apply(&mut self, s: &str) -> Result<()> {
        let (f, actual) = call(s)?;
        let entry = self.definitions.get_mut(f).ok_or("undefined relation")?;
        entry.2 = false;
        let (params, body, _) = *entry;
        let mut args = list::fragments(actual);
        let mut local = Symbols::new();
        for p in params.split(',') {
            let k = name(p)?;
            let v = args.next().ok_or(INVALID)?.trim();
            let obj = if k.as_bytes()[0].is_ascii_uppercase() {
                let Some(Object::Point(x)) = self.symbols.get(v) else {
                    return Err("expected point".into());
                };
                Object::Point(x.clone())
            } else {
                Object::Scalar(self.expr(v)?)
            };
            if local.insert(k.to_owned(), obj).is_some() {
                return Err(INVALID.into());
            }
        }
        if args.next().is_some() {
            return Err(INVALID.into());
        }
        for fact in body.split('&') {
            self.condition(fact, Some(&local))?;
        }
        Ok(())
    }

    fn polynomial(&mut self, s: &str) -> Result<()> {
        let (f, bound) = s.split_once(' ').ok_or(INVALID)?;
        let bound = bound.trim();
        let k = bound
            .strip_prefix("<=")
            .unwrap_or(bound)
            .parse::<usize>()
            .map_err(|_| INVALID)?;
        if k > 7 {
            return Err(LIMIT.into());
        }
        let mut coeff = vec![];
        for j in 0..=k {
            coeff.push(self.variable(format!("{f}[{j}]"))?)
        }
        if !bound.starts_with("<=") {
            self.guard(coeff[k].clone(), Test::Nonzero)
        }
        self.register(f, Object::Polynomial(coeff))
    }

    // Only earlier terms are in scope. Each closed evaluation is factored
    // out once and retained as a separate exact obligation in the theorem.
    fn sequence(&mut self, s: &str) -> Result<()> {
        let (decl, rule) = s.split_once('=').ok_or(INVALID)?;
        let words = decl.split_whitespace().collect::<Vec<_>>();
        let [kind, key, n] = words.as_slice() else {
            return Err(INVALID.into());
        };
        let n = n.parse::<usize>().map_err(|_| INVALID)?;
        if !(1..=MAX).contains(&n) {
            return Err(LIMIT.into());
        }
        let (seeds, step) = rule
            .split_once('|')
            .map_or((rule, None), |(a, b)| (a, Some(b)));
        let init = list::fragments(seeds).collect::<Vec<_>>();
        if init.is_empty() || init.len() > n || (init.len() == n) != step.is_none() {
            return Err(INVALID.into());
        }
        let series = self.symbols.len();
        self.register(key, Object::Sequence(series, n, vec![]))?;
        for j in 1..=n {
            self.symbols.insert("i".into(), Object::Scalar(number(j)));
            let rhs = self.expr(init.get(j - 1).copied().or(step).ok_or(INVALID)?)?;
            // Keep a symbolic entry as a bounded polynomial expression.
            // Closed entries retain the independent step checks in Lean.
            let x = if rhs.depends_on_variables() {
                rhs
            } else {
                let value = scalar::closed(&rhs)?;
                self.checks
                    .push(Check::entry(series, j, rhs, value.clone(), true));
                Expr::Number(value)
            };
            self.domain(kind, &x)?;
            let Some(Object::Sequence(_, _, xs)) = self.symbols.get_mut(*key) else {
                return Err(INVALID.into());
            };
            xs.push(x);
        }
        self.symbols.remove("i");
        Ok(())
    }

    fn statement(&mut self, s: &'a str) -> Result<()> {
        let rational = s
            .strip_prefix("rational ")
            .or_else(|| s.strip_prefix("inferred real "));
        let (head, rest) = match rational {
            Some(names) => ("real", names),
            None => s.split_once(' ').unwrap_or((s, "")),
        };
        match head {
            "rel" => self.define(rest, true),
            "poly" => self.polynomial(rest),
            "seq" => self.sequence(rest),
            "let" => {
                let (key, body) = rest.split_once('=').ok_or(INVALID)?;
                let expr = self.expr(body)?;
                self.register(key, Object::Scalar(expr))
            }
            "point" => {
                let (key, xy) = if let Some((key, value)) = rest.split_once('=') {
                    let mut parts = list::fragments(value);
                    let x = self.expr(parts.next().ok_or(INVALID)?)?;
                    let y = self.expr(parts.next().ok_or(INVALID)?)?;
                    if parts.next().is_some() {
                        return Err(INVALID.into());
                    }
                    (key, [x, y])
                } else {
                    self.reals += 2;
                    (
                        rest,
                        [
                            self.variable(format!("{}.x", rest.trim()))?,
                            self.variable(format!("{}.y", rest.trim()))?,
                        ],
                    )
                };
                self.register(key, Object::Point(xy))
            }
            "real" | "integer" | "positive" | "nonnegative" | "natural" => {
                for key in rest.split(',') {
                    let k = name(key)?;
                    if rational.is_some() {
                        self.rational |= 1 << self.names.len();
                    }
                    let x = self.variable(k.to_owned())?;
                    // Rational slots require a rational witness.
                    self.domain(head, &x)?;
                    self.reals +=
                        usize::from(matches!(head, "real" | "nonnegative") && rational.is_none());
                    self.register(k, Object::Scalar(x))?;
                }
                Ok(())
            }
            _ if s.contains(['=', '<', '>']) => self.condition(s, None),
            _ => self.apply(s),
        }
    }

    fn finish(mut self, request: Option<&str>) -> Result<Problem> {
        if self.definitions.values().any(|entry| entry.2) {
            return Err("unused relation".into());
        }
        let expr = request.map(|s| self.expr(s)).transpose()?;
        self.finish_expr(expr)
    }

    fn finish_expr(mut self, expr: Option<Expr>) -> Result<Problem> {
        let n = self.names.len();
        if self.guards.len() > 256
            || self.constraints.len() > 8
            || self.checks.len() + self.constraints.len() > 256
        {
            return Err(LIMIT.into());
        }
        let (task, target) = if n == 0 {
            // A closed assumption must hold. It cannot certify a vacuous
            // implication, even if the answer is itself a constant.
            for c in self.constraints.drain(..) {
                let q = scalar::closed(&c)?;
                if !q.is_zero() {
                    return Err(DOMAIN.into());
                }
                self.checks.push(Check::evaluation(c, q));
            }
            self.constraints.push(expr.ok_or(INVALID)?);
            (Goal::Value, None)
        } else {
            if self.constraints.is_empty() {
                self.constraints.push(number(0))
            }
            let target = expr
                .map(|e| e.compile(n).map(|(terms, den)| (e, terms, den)))
                .transpose()?;
            (Goal::Determine, target)
        };
        let rows = self
            .constraints
            .iter()
            .map(|e| e.compile(n))
            .collect::<Result<_>>()?;
        for g in &mut self.guards {
            g.compile(n)?;
            if n == 0 && !g.holds(&scalar::closed(&g.expr)?) {
                return Err(DOMAIN.into());
            }
        }
        Ok(Problem {
            task,
            real_coordinates: n != 0 && self.reals == n,
            rational: self.rational,
            vars: self.names,
            original: self.constraints,
            rows,
            target,
            objective: None,
            checks: self.checks,
            guards: self.guards,
            interpretation: None,
            clauses: vec![],
            unit: None,
            space: None,
            periodic: None,
            finite: None,
            positive_rows: None,
            quotient: None,
            sum: None,
            matrix: None,
            calculus: None,
        })
    }
}

// Dense forms may exceed the atom limit of one recursive read. Balance
// top-level sums, retaining the usual depth, expansion and lowered size checks.
pub(super) fn quadratic(body: &str) -> Result<Problem> {
    fn sum(parts: &[&str], m: &mut Model<'_>) -> Result<Expr> {
        if let [s] = parts {
            return read_expr(s, &m.symbols, &mut m.checks, super::ReadMode::Eager);
        }
        let (a, b) = parts.split_at(parts.len() / 2);
        Ok(binary('+', sum(a, m)?, sum(b, m)?))
    }
    let read = |s: &str, m: &mut Model<'_>| {
        let terms = super::space::parts(s, '+')?;
        if terms.len() > super::EXPR_SIZE {
            return Err(LIMIT.into());
        }
        sum(&terms, m)
    };
    if !body.starts_with("real ") || body.contains(['@', '{', '}', '!', '<', '>', '|']) {
        return Err(INVALID.into());
    }
    let (facts, request) = body.rsplit_once(';').ok_or(INVALID)?;
    let (task, expr) = match request.trim().split_once(' ') {
        Some(("minimum", x)) => (Goal::Minimum, x),
        Some(("maximum", x)) => (Goal::Maximum, x),
        _ => return Err(INVALID.into()),
    };
    let mut m = Model {
        wide_projection: true,
        ..Default::default()
    };
    for s in facts.split(';').map(str::trim) {
        if s.starts_with("real ") {
            m.statement(s)?;
        } else {
            if m.constraints.len() >= 8 {
                return Err(LIMIT.into());
            }
            let (a, b) = s.split_once('=').ok_or(INVALID)?;
            let row = binary('-', read(a, &mut m)?, read(b, &mut m)?);
            m.constraints.push(row);
        }
    }
    let target = read(expr, &mut m)?;
    let mut p = m.finish_expr(Some(target))?;
    let (_, terms, _) = p.target.as_ref().ok_or(INVALID)?;
    if !p.real_coordinates
        || !p.checks.is_empty()
        || !terms.iter().any(|(m, _)| m.iter().sum::<usize>() == 2)
        || terms
            .iter()
            .chain(p.rows.iter().flat_map(|(r, _)| r))
            .any(|(m, _)| m.iter().sum::<usize>() > 2)
    {
        return Err(INVALID.into());
    }
    p.task = task;
    Ok(p)
}

// A synthesized model may use real variables as placeholders. Only an
// explicit declaration by the caller licenses a real extension.
pub(super) fn read(body: &str) -> Result<Problem> {
    let mut p = declared(body)?;
    p.real_coordinates = false;
    p.rational = !0;
    Ok(p)
}

fn statements(body: &str) -> Result<(Model<'_>, &str)> {
    if body.contains('@') {
        return Err(SYNTAX.into());
    }
    let mut m = Model::default();
    for def in LIBRARY {
        m.define(def, false)?;
    }
    let (facts, goal) = body.rsplit_once(';').ok_or(INVALID)?;
    m.wide_projection = goal.trim().starts_with("find ");
    for s in facts.split(';') {
        m.statement(s.trim())?;
    }
    Ok((m, goal.trim()))
}

// Postpone only the target. Use the integer index when the equations
// bound every natural coordinate. Otherwise project the equations.
pub(super) fn observation(body: &str) -> Result<(Problem, Goal, Expr)> {
    let (mut m, goal) = statements(body)?;
    let target = read_expr(
        goal.strip_prefix("find ").ok_or(INVALID)?,
        &m.symbols,
        &mut m.checks,
        super::ReadMode::Deferred,
    )?;
    let mut p = m.finish(None)?;
    // Keep projection first for integer models previously solved without
    // enumerating a box. A stronger lower bound enables a later fallback.
    if p.natural_axes(false).0 && super::Domain::Inferred.bounds(&p).is_ok() {
        p.finite = Some(super::Domain::Inferred);
    } else if !target.symbolic() && !p.use_filtered_index() {
        return Err(INVALID.into());
    }
    Ok((p, Goal::Determine, target))
}

fn extremum(goal: &str) -> Option<(Goal, &str)> {
    let minimum = goal.strip_prefix("minimum ").map(|s| (Goal::Minimum, s));
    minimum.or_else(|| Some((Goal::Maximum, goal.strip_prefix("maximum ")?)))
}

// The extremum of a quotient such as x + 1/x. Keep each divisor, because
// none may vanish on the domain even if it cancels.
pub(super) fn quotient(body: &str) -> Option<Problem> {
    let (mut m, goal) = statements(body).ok()?;
    let (task, request) = extremum(goal)?;
    let objective = read_expr(request, &m.symbols, &mut m.checks, super::ReadMode::Eager).ok()?;
    let mut p = m.finish(None).ok()?;
    p.objective = Some(Box::new(Objective::new(&objective, p.vars.len()).ok()?));
    p.task = task;
    p.tighten_integer_bounds().ok()?;
    Some(p)
}

pub(super) fn declared(body: &str) -> Result<Problem> {
    let (m, goal) = statements(body)?;
    let whole = match goal {
        "count" => Some(Goal::Count),
        "impossible" => Some(Goal::Impossible),
        "observables" => Some(Goal::Observables),
        _ => None,
    };
    if let Some(task) = whole {
        let mut p = m.finish(None)?;
        p.task = task;
        return Ok(p);
    }
    if let Some(request) = goal.strip_prefix("find ") {
        return m.finish(Some(request));
    }
    let (task, request) = extremum(goal).ok_or("expected find")?;
    let mut p = m.finish(Some(request))?;
    if p.target.is_none() {
        return Err(INVALID.into());
    }
    p.task = task;
    p.tighten_integer_bounds()?;
    Ok(p)
}

// Preserve a recovered target for conditional projection if direct lowering fails.
pub(super) fn interpreted(body: String, deferred: &mut Option<String>) -> Result<Problem> {
    let model = declared(&body);
    let text = format!("Model {body}");
    match model {
        Ok(mut p) => {
            p.interpretation = Some(text);
            Ok(p)
        }
        Err(e) => {
            *deferred = Some(text);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer_square_bounds_retain_every_signed_solution() {
        let axes = [(true, false), (true, false)];
        for a in [-3, -1, 1, 2] {
            for c in [1, 2, 4] {
                for b in -3..=4 {
                    let scale = if a < 0 { -c } else { c };
                    let row = vec![
                        (vec![1, 0], Int::from(a)),
                        (vec![0, 0], Int::from(b)),
                        (vec![0, 2], Int::from(-scale)),
                    ];
                    for first in -4..=8 {
                        let lower = square_lower_bound(&row, 0, &axes, &first.into());
                        for y in -12..=12 {
                            let numerator = scale * y * y - b;
                            if numerator % a == 0 && numerator / a >= first {
                                assert!(lower
                                    .as_ref()
                                    .is_none_or(|v| *v <= Int::from(numerator / a)));
                            }
                        }
                    }
                    assert!(square_lower_bound(
                        &row,
                        0,
                        &[(true, false), (false, false)],
                        &2.into()
                    )
                    .is_none());
                }
            }
        }
        let mixed = vec![(vec![1, 0, 0], 1.into()), (vec![0, 1, 1], (-1).into())];
        assert!(square_lower_bound(&mixed, 0, &[(true, false); 3], &2.into()).is_none());
    }
}
