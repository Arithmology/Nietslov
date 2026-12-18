//! Differentiate and invert the same linear map on polynomial coordinates.
use super::{input::Definition, Answer, Goal, Problem, Trial};
use crate::{polynomial, Int, Rational as Q, Result};
use num_traits::Zero;
use serde_json::json;

const SYNTAX: &str = "expected a univariate polynomial and exact bounds";

pub(super) enum Operation {
    Derivative(Option<Q>),
    Integral(Option<(Q, Q)>),
}

pub(super) struct Request {
    pub op: Operation,
    pub variable: Option<char>,
    pub expression: String,
    pub grouped: bool,
}

fn letter(s: &str) -> Result<char> {
    if s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic() {
        Ok(char::from(s.as_bytes()[0]))
    } else {
        Err(SYNTAX.into())
    }
}

fn number(s: &str) -> Result<Q> {
    let s = s.trim();
    if s.len() > 48
        || !s
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'-' | b'.' | b'/'))
    {
        return Err(SYNTAX.into());
    }
    polynomial::rational(&json!(s))
}

// A bare TeX exponent binds to one digit only.
fn bound(s: &str) -> Result<(Q, &str)> {
    if let Some(s) = s.strip_prefix('{') {
        let (n, tail) = s.split_once('}').ok_or(SYNTAX)?;
        return Ok((number(n)?, tail));
    }
    let (n, tail) = s.split_at_checked(1).ok_or(SYNTAX)?;
    if tail.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return Err(SYNTAX.into());
    }
    Ok((number(n)?, tail))
}

fn math(s: &str) -> &str {
    let s = s.trim();
    for (open, close) in [("$", "$"), (r"\(", r"\)"), (r"\[", r"\]")] {
        if let Some(t) = s.strip_prefix(open).and_then(|v| v.strip_suffix(close)) {
            if !t.contains(close) {
                return t.trim();
            }
        }
    }
    s
}

pub(super) fn read(task: Goal, body: &str, defs: &[Definition]) -> Result<Option<Request>> {
    if !matches!(task, Goal::Value | Goal::Derivative | Goal::Integral) {
        return Ok(None);
    }
    let bare = math(body);
    let mut grouped = false;
    let mut variable = None;
    let mut s = bare;
    let mut goal = task;
    if task == Goal::Value {
        if let Some(e) = s.strip_prefix("the derivative of ") {
            goal = Goal::Derivative;
            s = e;
        } else if let Some(e) = s
            .strip_prefix("an antiderivative of ")
            .or_else(|| s.strip_prefix("the integral of "))
        {
            goal = Goal::Integral;
            s = e;
        } else if let Some(e) = s.strip_prefix(r"\frac{d}{d") {
            let (x, expr) = e.split_once('}').ok_or(SYNTAX)?;
            variable = Some(letter(x)?);
            grouped = true;
            goal = Goal::Derivative;
            s = expr;
        } else if s.starts_with(r"\int") {
            goal = Goal::Integral;
        } else if let Some((name, arg)) = s.split_once("'(") {
            let f = letter(name)?;
            let def = defs
                .iter()
                .find(|d| d.name == f)
                .ok_or("undefined function")?;
            let arg = arg.strip_suffix(')').ok_or(SYNTAX)?.trim();
            let (var, point) = if let Ok(x) = letter(arg) {
                (x, None)
            } else {
                (def.arg, Some(number(arg)?))
            };
            return Ok(Some(Request {
                op: Operation::Derivative(point),
                variable: Some(var),
                expression: format!("{f}({var})"),
                grouped: false,
            }));
        } else {
            return Ok(None);
        }
    }
    s = math(s);
    let mut bind = |x: char| -> Result<()> {
        if variable.replace(x).is_some_and(|y| y != x) {
            return Err("conflicting variables".into());
        }
        Ok(())
    };
    let mut point = None;
    let mut interval = None;
    if goal == Goal::Derivative {
        if let Some((expr, at)) = s.rsplit_once(" at ") {
            let (x, n) = at.split_once('=').ok_or(SYNTAX)?;
            bind(letter(x.trim())?)?;
            point = Some(number(n)?);
            s = expr;
        }
        if let Some((lhs, rhs)) = s.split_once('=') {
            let [f, b'(', x, b')'] = *lhs.trim().as_bytes() else {
                return Err(SYNTAX.into());
            };
            if !f.is_ascii_alphabetic()
                || !x.is_ascii_alphabetic()
                || f == x
                || defs.iter().any(|d| d.name == char::from(f))
            {
                return Err(SYNTAX.into());
            }
            bind(char::from(x))?;
            s = rhs.trim();
        }
    } else {
        let tex = s.starts_with(r"\int");
        if let Some(rest) = s.strip_prefix(r"\int") {
            s = rest.trim_start();
            if let Some(rest) = s.strip_prefix('_') {
                let (a, t) = bound(rest)?;
                let (b, t) = bound(t.strip_prefix('^').ok_or(SYNTAX)?)?;
                interval = Some((a, b));
                s = t;
            }
        } else if let Some((expr, range)) = s.rsplit_once(" from ") {
            let (a, b) = range.split_once(" to ").ok_or(SYNTAX)?;
            interval = Some((number(a)?, number(b)?));
            s = expr;
        }
        if tex
            || s.rsplit_once(' ')
                .is_some_and(|(_, d)| d.len() == 2 && d.starts_with('d'))
        {
            let (expr, x) = s.rsplit_once('d').ok_or(SYNTAX)?;
            bind(letter(x)?)?;
            let expr = expr.trim_end();
            s = expr.strip_suffix(r"\,").unwrap_or(expr);
        }
    }
    if let Some((expr, x)) = s.rsplit_once(" with respect to ") {
        bind(letter(x)?)?;
        s = expr;
    }
    let op = if goal == Goal::Derivative {
        Operation::Derivative(point)
    } else {
        Operation::Integral(interval)
    };
    Ok(Some(Request {
        op,
        variable,
        expression: math(s).to_owned(),
        grouped,
    }))
}

fn eval(cs: &[Q], x: &Q) -> Q {
    cs.iter().rev().fold(Q::zero(), |v, c| v * x + c)
}

impl Operation {
    pub fn goal(&self) -> Goal {
        match self {
            Self::Derivative(_) => Goal::Derivative,
            Self::Integral(_) => Goal::Integral,
        }
    }

    fn answer(&self, p: &Problem, model: &[Q]) -> Answer {
        let variable = p.vars[0].clone();
        let coefficients = model.iter().map(ToString::to_string).collect();
        match self {
            Self::Derivative(point) => Answer::Derivative {
                variable,
                coefficients,
                at: point.as_ref().map(ToString::to_string),
                value: point.as_ref().map(|x| eval(model, x).to_string()),
            },
            Self::Integral(None) => Answer::Antiderivative {
                variable,
                coefficients,
                arbitrary_constant: true,
            },
            Self::Integral(Some((a, b))) => Answer::Integral {
                variable,
                from: a.to_string(),
                to: b.to_string(),
                primitive: coefficients,
                value: (eval(model, b) - eval(model, a)).to_string(),
            },
        }
    }

    pub fn discover(
        &self,
        p: &Problem,
        left: &mut usize,
        trials: &mut Vec<Trial>,
    ) -> Result<Answer> {
        let input = p.coefficients()?;
        // The map from nonconstant coordinates to their slopes is diagonal.
        // Leave the constant free on inversion. Endpoints cancel it.
        let n = input.len();
        *left = left.checked_sub(n).ok_or("budget exhausted")?;
        let mut model = vec![];
        match self {
            Self::Derivative(_) => {
                model.extend(
                    input
                        .iter()
                        .enumerate()
                        .skip(1)
                        .map(|(i, c)| c * Int::from(i)),
                );
                if model.is_empty() {
                    model.push(Q::zero());
                }
            }
            Self::Integral(_) => {
                model.push(Q::zero());
                model.extend(input.iter().enumerate().map(|(i, c)| c / Int::from(i + 1)));
            }
        }
        trials.push(Trial {
            depth: 0,
            equations: n,
            coordinates: model.len(),
            parameters: None,
            index: None,
        });
        Ok(self.answer(p, &model))
    }

    pub fn verify(&self, p: &Problem, a: &Answer) -> bool {
        let Ok(input) = p.coefficients() else {
            return false;
        };
        let model = match a {
            Answer::Derivative { coefficients, .. }
            | Answer::Antiderivative { coefficients, .. } => coefficients,
            Answer::Integral { primitive, .. } => primitive,
            _ => return false,
        };
        let n = input.len();
        let differentiate = matches!(self, Self::Derivative(_));
        if model.len()
            != if differentiate {
                n.saturating_sub(1).max(1)
            } else {
                n + 1
            }
        {
            return false;
        }
        let Some(model) = model
            .iter()
            .map(|s| {
                if s.len() <= 4096 {
                    s.parse::<Q>().ok()
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        if (!differentiate && !model[0].is_zero()) || self.answer(p, &model) != *a {
            return false;
        }
        // Horner evaluation with a first-order increment, independent of
        // coefficient scaling. The difference has degree strictly below n.
        let (f, d) = if differentiate {
            (&input, &model)
        } else {
            (&model, &input)
        };
        (0..n).all(|i| {
            let x = Q::from_integer(i.into());
            let (_, slope) = f.iter().rev().fold((Q::zero(), Q::zero()), |(v, t), c| {
                (&v * &x + c, t * &x + v)
            });
            slope == eval(d, &x)
        })
    }
}

// Prove the slope and the primitive from the parsed input rather than
// trusting normalization. The Lean library proves the two analytic limits.
pub(super) fn proof(p: &Problem, a: &Answer) -> Result<String> {
    let original = p.original[0].lean();
    let binder = if original.contains("v0") { "v0" } else { "_" };
    let expr = format!("(fun {binder} : K => {original})");
    let field = " {K : Type} [Field K] [IsCharP K 0] [LE K] [LT K] [LawfulOrderLT K] [IsLinearOrder K] [OrderedRing K]";
    let list = |cs: &[String]| format!("[{}]", cs.join(", "));
    let (params, claim, cs, body) = match a {
        Answer::Derivative {
            coefficients,
            at,
            value,
            ..
        } => {
            let model = format!("poly {}", list(coefficients));
            let mut claim = format!("Derivative {expr} ({model})");
            let mut body = format!(
                "have h : poly cs = {expr} := by funext v0; simp only [poly,cs] <;> grind
  have g : slope cs = {model} := by funext v0; simp only [slope,poly,cs] <;> grind
  have d := derivative (horner cs).2.2
  rw [h,g] at d"
            );
            if let (Some(x), Some(v)) = (at, value) {
                claim += &format!(" ∧ {model} ({x} : K) = ({v} : K)");
                body += "\n  exact ⟨d, by simp only [poly] <;> grind⟩";
            } else {
                body += "\n  exact d";
            }
            let cs = p
                .coefficients()?
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>();
            (field.into(), claim, list(&cs), body)
        }
        Answer::Antiderivative { coefficients, .. } => {
            let mut coeff = coefficients.clone();
            coeff[0] = "c".into();
            let cs = list(&coeff);
            let claim = format!("Derivative (poly {cs}) {expr}");
            let body = format!(
                "have g : slope cs = {expr} := by funext v0; simp only [slope,poly,cs] <;> grind
  have d := derivative (horner cs).2.2
  rw [g] at d
  exact d"
            );
            (format!("{field} (c : K)"), claim, cs, body)
        }
        Answer::Integral {
            from,
            to,
            primitive,
            value,
            ..
        } => {
            let Some(Operation::Integral(Some((a, b)))) = &p.calculus else {
                return Err(SYNTAX.into());
            };
            let (lo, hi, total, side) = if a <= b {
                (from, to, value.clone(), "inl")
            } else {
                (to, from, format!("-({value} : K)"), "inr")
            };
            let claim = format!("Oriented {expr} ({from} : K) ({to} : K) ({value} : K)");
            let body = format!("have g : slope cs = {expr} := by funext v0; simp only [slope,poly,cs] <;> grind
  have v : poly cs ({hi} : K) - poly cs ({lo} : K) = ({total} : K) := by simp only [poly,cs] <;> grind
  have d := integral (horner cs).2.2 (show ({lo} : K) ≤ ({hi} : K) by grind)
  rw [g,v] at d
  exact Or.{side} ⟨by grind,d⟩");
            (field.into(), claim, list(primitive), body)
        }
        _ => return Err(SYNTAX.into()),
    };
    let proof = format!("by\n  let cs : List K := {cs}\n  {body}");
    let theorem = p.theorem(&params, &claim, &proof);
    Ok(format!(
        "{}\n{theorem}\n#print axioms certified\n",
        include_str!("../lean/Calculus.lean")
    ))
}
