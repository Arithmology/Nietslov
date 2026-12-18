//! Observe a natural polynomial in a finite quotient. Shifting the input
//! by a common multiple preserves every test, including under disjunction.
use super::{model, space::Predicate, Expr, Goal, Problem, ReadMode, Reader, LIMIT, SYNTAX};
use crate::{
    goal::{Answer, IndexTrial, Trial},
    Result,
};
use num_integer::Integer;
use num_traits::ToPrimitive;

#[path = "goal_periodic_lean.rs"]
mod lean;

const BAD: &str = "invalid periodic observation";

// Operands are reduced before multiplication. A positive u32 modulus
// leaves enough room for every product, even at the largest residue.
enum Op {
    Constant(u64),
    Input,
    Add(Box<Self>, Box<Self>),
    Mul(Box<Self>, Box<Self>),
    Power(Box<Self>, usize),
}

impl Op {
    fn compile(e: &Expr, d: u64) -> Result<(Self, usize)> {
        // Bound the bits in the *unreduced* terms checked independently in Lean.
        let (op, bits) = match e {
            Expr::Number(q) if q.is_integer() => {
                let x = q.to_integer().to_u64().ok_or(BAD)?;
                (Self::Constant(x % d), (64 - x.leading_zeros()) as usize)
            }
            Expr::Variable(0) => (Self::Input, 64),
            Expr::Apply(sign @ ('+' | '*'), x, y) => {
                let (a, m) = Self::compile(x, d)?;
                let (b, n) = Self::compile(y, d)?;
                if *sign == '+' {
                    (Self::Add(Box::new(a), Box::new(b)), m.max(n) + 1)
                } else {
                    (Self::Mul(Box::new(a), Box::new(b)), m + n)
                }
            }
            Expr::Power(x, k) => {
                let (a, m) = Self::compile(x, d)?;
                (Self::Power(Box::new(a), *k), m.saturating_mul(*k))
            }
            _ => return Err(BAD.into()),
        };
        if bits > 65536 {
            return Err(LIMIT.into());
        }
        Ok((op, bits))
    }

    fn eval(&self, x: u64, d: u64) -> u64 {
        match self {
            Self::Constant(c) => *c,
            Self::Input => x % d,
            Self::Add(a, b) => (a.eval(x, d) + b.eval(x, d)) % d,
            Self::Mul(a, b) => (a.eval(x, d) * b.eval(x, d)) % d,
            Self::Power(a, k) => {
                let mut n = *k;
                let mut y = a.eval(x, d);
                let mut acc = 1;
                while n > 0 {
                    if n & 1 == 1 {
                        acc = acc * y % d;
                    }
                    n >>= 1;
                    if n > 0 {
                        y = y * y % d;
                    }
                }
                acc
            }
        }
    }
}

struct Term {
    expression: Expr,
    op: Op,
    modulus: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Fold {
    Count,
    Min,
    Max,
}

struct Window {
    lo: u64,
    hi: Option<u64>,
    fold: Fold,
    tests: Vec<(usize, u64)>,
    predicate: Predicate,
    period: u64,
}

pub(in crate::goal) struct Periodic {
    terms: Vec<Term>,
    window: Option<Window>,
}

fn natural(s: &str) -> Result<u64> {
    s.trim()
        .parse::<u64>()
        .ok()
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or(BAD.into())
}

fn term(text: &str, symbols: &model::Symbols, terms: &mut Vec<Term>) -> Result<usize> {
    let mut r = Reader {
        text,
        symbols: Some(symbols),
        names: &mut vec![],
        definitions: &[],
        checks: &mut vec![],
        mode: ReadMode::Modular,
        left: 48,
    };
    let Expr::Scalar(name, mut args) = r.sum()? else {
        return Err(SYNTAX.into());
    };
    if r.peek().is_some() || !r.checks.is_empty() || name != "mod" || args.len() != 2 {
        return Err(BAD.into());
    }
    let Some(Expr::Number(q)) = args.pop() else {
        return Err(BAD.into());
    };
    let modulus = q.to_u32().filter(|n| q.is_integer() && *n > 0).ok_or(BAD)? as u64;
    let expression = args.pop().ok_or(BAD)?;
    if let Some(i) = terms
        .iter()
        .position(|t| t.modulus == modulus && t.expression == expression)
    {
        return Ok(i);
    }
    let (op, _) = Op::compile(&expression, modulus)?;
    terms.push(Term {
        expression,
        op,
        modulus,
    });
    Ok(terms.len() - 1)
}

pub(super) fn read(s: &str) -> Result<Problem> {
    let mut symbols = model::Symbols::new();
    let mut terms = vec![];
    let window = if let Some(closed) = s.strip_prefix("Evaluate ") {
        term(closed, &symbols, &mut terms)?;
        None
    } else {
        let (facts, goal) = s.rsplit_once(';').ok_or(BAD)?;
        let mut clauses = facts.split(';').map(str::trim);
        let head = clauses.next().ok_or(BAD)?;
        let (id, mut lo, mut hi) = if let Some(id) = head.strip_prefix("Model natural ") {
            (model::name(id)?, 0, None)
        } else {
            let (id, range) = head
                .strip_prefix("Space ")
                .and_then(|s| s.split_once(" in "))
                .ok_or(BAD)?;
            let (a, b) = range.split_once("..").ok_or(BAD)?;
            (model::name(id)?, natural(a)?, Some(natural(b)?))
        };
        symbols.insert(id.into(), model::Object::Scalar(Expr::Variable(0)));
        let fold = match goal.trim() {
            "count" => Fold::Count,
            s if s.strip_prefix("minimum ").map(str::trim) == Some(id) => Fold::Min,
            s if s.strip_prefix("maximum ").map(str::trim) == Some(id) => Fold::Max,
            _ => return Err(BAD.into()),
        };
        let mut tests = vec![];
        let mut filters = vec![];
        for clause in clauses {
            let c = clause.strip_prefix("where ").unwrap_or(clause);
            // Only a standalone conjunct may narrow the interval.
            if let Some(bound) = c.strip_prefix(id).map(str::trim_start) {
                if let Some(v) = bound.strip_prefix(">=") {
                    lo = lo.max(natural(v)?);
                    continue;
                }
                if let Some(v) = bound.strip_prefix('>') {
                    lo = lo.max(natural(v)? + 1);
                    continue;
                }
                if let Some(v) = bound.strip_prefix("<=") {
                    hi = Some(hi.unwrap_or(u64::MAX).min(natural(v)?));
                    continue;
                }
                if let Some(v) = bound.strip_prefix('<') {
                    hi = Some(
                        hi.unwrap_or(u64::MAX)
                            .min(natural(v)?.checked_sub(1).ok_or(BAD)?),
                    );
                    continue;
                }
            }
            filters.push(Predicate::read(c, 0, &mut |a, b, op| {
                if tests.len() >= 32 {
                    return Err(LIMIT.into());
                }
                tests.push((term(a, &symbols, &mut terms)?, natural(b)?));
                Ok(Predicate::Atom(tests.len() - 1, op))
            })?);
        }
        if terms.is_empty() || hi.is_some_and(|h| h < lo) || (hi.is_none() && fold != Fold::Min) {
            return Err(BAD.into());
        }
        // A period beyond the representable interval cannot reduce a count.
        let period = terms.iter().fold(1_u64, |p, t| {
            (p / p.gcd(&t.modulus)).saturating_mul(t.modulus)
        });
        Some(Window {
            lo,
            hi,
            fold,
            tests,
            predicate: Predicate::All(filters),
            period,
        })
    };
    Ok(Problem {
        task: if window.is_some() {
            Goal::Measure
        } else {
            Goal::Value
        },
        real_coordinates: false,
        periodic: Some(Periodic { terms, window }),
        vars: symbols.into_keys().collect(),
        space: None,
        clauses: vec![],
        unit: None,
        interpretation: None,
        guards: vec![],
        checks: vec![],
        sum: None,
        matrix: None,
        calculus: None,
        finite: None,
        target: None,
        original: vec![],
        rows: vec![],
    })
}

impl Periodic {
    pub(in crate::goal) fn solve(
        &self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
    ) -> Result<Answer> {
        let spend = |left: &mut usize| -> Result<()> {
            *left = left.checked_sub(1).ok_or("budget exhausted")?;
            Ok(())
        };
        let Some(w) = &self.window else {
            spend(left)?;
            let t = &self.terms[0];
            return Ok(Answer::Value {
                value: t.op.eval(0, t.modulus).to_string(),
            });
        };
        let width = w.hi.map_or(u64::MAX, |h| h - w.lo + 1);
        let mut residues = vec![0; self.terms.len()];
        let mut count = 0;
        let mut best = None;
        let mut visited = 0;
        for i in 0..width.min(w.period) {
            spend(left)?;
            visited += 1;
            let x = if w.fold == Fold::Max {
                w.hi.ok_or(BAD)? - i
            } else {
                w.lo + i
            };
            for (r, t) in residues.iter_mut().zip(&self.terms) {
                *r = t.op.eval(x, t.modulus);
            }
            if w.predicate.test(&|j| {
                let (k, rhs) = w.tests[j];
                residues[k].cmp(&rhs)
            }) {
                if w.fold != Fold::Count {
                    best = Some(x);
                    break;
                }
                count += width / w.period + u64::from(i < width % w.period);
            }
        }
        trace.push(Trial {
            depth: 0,
            equations: w.tests.len(),
            coordinates: 1,
            parameters: None,
            index: Some(IndexTrial {
                bounds: vec![visited as u32 - 1],
                states: visited,
                count: (w.fold == Fold::Count).then(|| count.to_string()),
            }),
        });
        if w.fold == Fold::Count {
            Ok(Answer::Count {
                count: count.to_string(),
            })
        } else {
            Ok(Answer::Value {
                value: best.ok_or("empty periodic domain")?.to_string(),
            })
        }
    }
}
