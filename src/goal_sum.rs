//! Find an exact antidifference by factoring the differences of monomials.
//! A certificate contains no evaluations from the search.
use super::{Answer, Goal, Problem, Trial};
use crate::{linear, Int, Rational as Q, Result};
use num_traits::{One, Zero};

const SYNTAX: &str = "expected a polynomial sum with natural endpoints";
const LIMIT: usize = 12;
pub(super) struct Range {
    pub index: char,
    start: Int,
    pub upper: String,
}

fn number(s: &str) -> Option<Int> {
    (s.len() <= 48 && s.bytes().all(|c| c.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

fn letter(s: &str) -> Option<char> {
    if s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic() {
        s.chars().next()
    } else {
        None
    }
}

fn evaluate(coeff: &[Q], x: &Int) -> Q {
    coeff.iter().rev().fold(Q::zero(), |y, c| y * x + c)
}

fn polynomial(p: &Problem) -> Result<Vec<Q>> {
    let (terms, den) = &p.rows[0];
    let degree = terms.last().map_or(0, |(m, _)| m[0]);
    if degree > LIMIT || den.bits() > 1024 || terms.iter().any(|(_, c)| c.bits() > 1024) {
        return Err("sum degree or coefficient limit".into());
    }
    let mut a = vec![Q::zero(); degree + 1];
    for (m, c) in terms {
        a[m[0]] = Q::new(c.clone(), den.clone());
    }
    Ok(a)
}

impl Range {
    // In typeset notation only a single product follows the operator.
    // An ungrouped trailing addition may lie outside its scope.
    pub fn parse<'a>(task: &mut Goal, input: &'a str) -> Result<(Option<Self>, &'a str, bool)> {
        if !matches!(task, Goal::Value | Goal::Sum) {
            return Ok((None, input, false));
        }
        let text = input.trim();
        let bare = text
            .strip_prefix('$')
            .and_then(|s| s.strip_suffix('$'))
            .unwrap_or(text)
            .trim();
        let (binding, upper, expr, one_product) = if *task == Goal::Sum {
            let (expr, interval) = text.rsplit_once(" for ").ok_or(SYNTAX)?;
            let (binding, upper) = interval.split_once("..").ok_or(SYNTAX)?;
            (binding, upper, expr, false)
        } else if *task == Goal::Value && bare.starts_with("\\sum_") {
            let (binding, rest) = bare
                .strip_prefix("\\sum_{")
                .ok_or(SYNTAX)?
                .split_once("}^")
                .ok_or(SYNTAX)?;
            let (upper, expr) = if let Some(s) = rest.strip_prefix('{') {
                s.split_once('}').ok_or(SYNTAX)?
            } else {
                let end = rest.get(..1).ok_or(SYNTAX)?;
                if rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
                    return Err(SYNTAX.into());
                }
                (end, &rest[1..])
            };
            *task = Goal::Sum;
            (binding, upper, expr, true)
        } else {
            return Ok((None, input, false));
        };
        let (name, start) = binding.split_once('=').ok_or(SYNTAX)?;
        let index = letter(name.trim()).ok_or(SYNTAX)?;
        let start = number(start.trim()).ok_or(SYNTAX)?;
        let upper = upper.trim();
        let upper = if let Some(end) = number(upper) {
            end.to_string()
        } else {
            letter(upper)
                .filter(|&x| x != index)
                .ok_or(SYNTAX)?
                .to_string()
        };
        Ok((
            Some(Self {
                index,
                start,
                upper,
            }),
            expr,
            one_product,
        ))
    }

    fn answer(&self, coeff: &[Q]) -> Answer {
        let value = number(&self.upper).map(|end| {
            if end < self.start {
                Q::zero()
            } else {
                evaluate(coeff, &end)
            }
            .to_string()
        });
        Answer::Sum {
            start: self.start.to_string(),
            upper: self.upper.clone(),
            coefficients: coeff.iter().map(ToString::to_string).collect(),
            below_start: "0".into(),
            value,
        }
    }

    pub fn discover(
        &self,
        p: &Problem,
        left: &mut usize,
        trials: &mut Vec<Trial>,
    ) -> Result<Answer> {
        let target = polynomial(p)?;
        let n = target.len();
        *left = left.checked_sub(n * (n + 1)).ok_or("budget exhausted")?;
        trials.push(Trial {
            depth: 0,
            equations: n,
            coordinates: n + 1,
            parameters: None,
            index: None,
        });
        // Row k encodes x^k - (x-1)^k. Its highest term is k*x^(k-1).
        // The resulting basis works for every polynomial through degree n-1.
        let rows: Vec<_> = (1..=n)
            .map(|k| {
                (0..n)
                    .map(|j| {
                        if j >= k {
                            return Q::zero();
                        }
                        let c = Int::from(num_integer::binomial(k, j));
                        Q::from_integer(if (k - j) % 2 == 0 { -c } else { c })
                    })
                    .collect()
            })
            .collect();
        let mut model = linear::factor(&rows, &[target])?;
        let mut coeff = vec![Q::zero()];
        coeff.extend(
            model
                .queries
                .pop()
                .flatten()
                .ok_or("no difference representation")?,
        );
        // The free constant is fixed by the empty prefix, even at start 0.
        coeff[0] = -evaluate(&coeff, &(&self.start - 1));
        Ok(self.answer(&coeff))
    }

    // Independent identity check. The difference has degree at most d,
    // so equality at d+1 distinct arguments proves polynomial equality.
    pub fn verify(&self, p: &Problem, answer: &Answer) -> bool {
        let Answer::Sum { coefficients, .. } = answer else {
            return false;
        };
        let Ok(target) = polynomial(p) else {
            return false;
        };
        if coefficients.len() != target.len() + 1 {
            return false;
        }
        let Some(coeff) = coefficients
            .iter()
            .map(|c| {
                if c.len() > 4096 {
                    None
                } else {
                    c.parse::<Q>().ok()
                }
            })
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        if !evaluate(&coeff, &(&self.start - 1)).is_zero() || self.answer(&coeff) != *answer {
            return false;
        }
        (0..target.len()).all(|i| {
            let x = Int::from(i);
            evaluate(&coeff, &x) - evaluate(&coeff, &(&x - Int::one())) == evaluate(&target, &x)
        })
    }
}

pub(super) fn proof(p: &Problem, coefficients: &[String], value: Option<&str>) -> Result<String> {
    let range = p.sum.as_ref().ok_or(SYNTAX)?;
    let start = &range.start;
    let end = &range.upper;
    let term = p.original[0].lean_over("Rat");
    let binder = if term.contains("v0") { "v0" } else { "_" };
    let model = coefficients
        .iter()
        .enumerate()
        .map(|(i, c)| format!("({c} : Rat) * x^{i}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let claim = if let Some(v) = value {
        p.theorem(
            "",
            &format!("total ({end} + 1 - start) = ({v} : Rat)"),
            "by\n  rw [uniform]\n  decide +kernel",
        )
    } else {
        p.theorem(
            " (n : Nat)",
            "total (n + 1 - start) = if n < start then 0 else model (n:Rat)",
            "uniform n",
        )
    };
    Ok(format!(
        "import Std
set_option maxHeartbeats 4000000
def term ({binder} : Rat) := {term}
def start : Nat := {start}
def total : Nat → Rat
| 0 => 0
| t+1 => total t + term ((start:Rat) + (t : Rat))
def model (x : Rat) := {model}
theorem identity (t : Nat) : total t = model ((start : Rat) + (t:Rat) - 1) := by
    induction t with
    | zero => decide +kernel
    | succ t ih =>
      rw [total, ih]
      unfold model term start
      grind
theorem uniform (n : Nat) : total (n + 1 - start) = if n < start then 0 else model (n:Rat) := by
  split
  · rw [show n+1-start = 0 by omega, total]
  · rw [identity]
    have h : start + (n+1-start) = n+1 := by omega
    have := congrArg (fun (t : Nat) => (t : Rat)) h
    congr 1
    grind
{claim}
#print axioms certified\n"
    ))
}
