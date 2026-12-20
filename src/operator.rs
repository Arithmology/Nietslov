//! Infer a finite representation of an unknown polynomial from a linear
//! combination of shifts and derivatives. No degree or ansatz is supplied.
use crate::{linear, Int, Rational as Q, Result};
use num_traits::{One, Zero};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "nietslov/polynomial-operator/v1";
const WIDTH: usize = 12;
const LIMIT: usize = 8;

fn zero() -> String {
    "0".into()
}

/// weight * f^(derivative)(x+shift). In a point observation x is zero.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub weight: String,
    #[serde(default = "zero")]
    pub shift: String,
    #[serde(default)]
    pub derivative: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub terms: Vec<Term>,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Problem {
    pub operator: Vec<Term>,
    /// Ordinary coefficients, constant first.
    pub rhs: Vec<String>,
    #[serde(default)]
    pub given: Vec<Condition>,
    pub find: Vec<Term>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub value: String,
    /// One witness, in ascending degree. Only the observation must be unique.
    pub coefficients: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub schema: String,
    pub problem: Problem,
    pub answer: Answer,
    pub order: usize,
    /// Express the observation in terms of the identity rows then the givens.
    pub weights: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Discovery {
    pub certificate: Option<Certificate>,
    pub work: usize,
    pub reason: Option<&'static str>,
}

fn number(s: &str, limit: usize) -> Result<Q> {
    if s.len() > limit {
        return Err("rational size limit".into());
    }
    s.parse().map_err(|_| "expected integer or fraction".into())
}

fn input(s: &str) -> Result<Q> {
    number(s, 48)
}
fn evidence(s: &str) -> Result<Q> {
    number(s, 4096)
}

// In coordinates u_i = f^(i)(0), a term has weights a*h^(i-r)/(i-r)!
// for i >= r. Generate each successive weight with one recurrence.
fn moments(terms: &[Term], width: usize) -> Result<Vec<Q>> {
    if !(1..=LIMIT).contains(&terms.len()) {
        return Err("expected 1 to 8 operator terms".into());
    }
    let mut row = vec![Q::zero(); width];
    for t in terms {
        if t.derivative > WIDTH {
            return Err("derivative order limit".into());
        }
        let mut a = input(&t.weight)?;
        let h = input(&t.shift)?;
        for (i, c) in row.iter_mut().skip(t.derivative).enumerate() {
            if a.is_zero() {
                break;
            }
            *c += &a;
            a *= &h;
            a /= Int::from(i + 1);
        }
    }
    Ok(row)
}

fn factorials() -> impl Iterator<Item = Int> {
    (1usize..).scan(Int::one(), |f, i| {
        let prev = f.clone();
        *f *= i;
        Some(prev)
    })
}

struct System {
    order: usize,
    rows: Vec<Vec<Q>>,
    values: Vec<Q>,
    query: Vec<Q>,
}

impl System {
    fn work(&self, n: usize) -> usize {
        (n * (self.rows.len() + n + 1)).max(1)
    }

    fn live(&self) -> Vec<usize> {
        (0..self.query.len())
            .filter(|&j| !self.query[j].is_zero() || self.rows.iter().any(|r| !r[j].is_zero()))
            .collect()
    }
}

impl Problem {
    fn compile(&self) -> Result<Option<System>> {
        if self.given.len() > LIMIT || !(1..=WIDTH).contains(&self.rhs.len()) {
            return Err("expected 1 to 12 coefficients and at most 8 conditions".into());
        }
        let mut m = moments(&self.operator, WIDTH + 1)?;
        let mut values = self
            .rhs
            .iter()
            .zip(factorials())
            .map(|(q, f)| Ok(input(q)? * f))
            .collect::<Result<Vec<_>>>()?;
        while values.last().is_some_and(Zero::is_zero) {
            values.pop();
        }
        // If m_k is the first nonzero weight and u_d the last nonzero
        // coordinate with d >= k, then (Lf)^(d-k)(0) = m_k u_d != 0.
        let Some(order) = m.iter().position(|v| !v.is_zero()) else {
            return Ok(None);
        };
        if order == 0 && values.is_empty() {
            values.push(Q::zero());
        }
        let width = order + values.len();
        // The order and right side bound the full support independently.
        // Only coordinates seen by a row or the observation need a pivot.
        if width > m.len() {
            m = moments(&self.operator, width)?;
        }
        let mut rows = Vec::new();
        for j in 0..values.len() {
            let mut row = vec![Q::zero(); j];
            row.extend_from_slice(&m[..width - j]);
            rows.push(row);
        }
        for g in &self.given {
            rows.push(moments(&g.terms, width)?);
            values.push(input(&g.value)?);
        }
        let query = moments(&self.find, width)?;
        let system = System {
            order,
            rows,
            values,
            query,
        };
        if width > WIDTH && system.live().len() > WIDTH {
            return Ok(None);
        }
        Ok(Some(system))
    }
}

/// Budget counts entries in the augmented factorization, including the query.
pub fn discover(problem: &Problem, budget: usize) -> Result<Discovery> {
    let unknown = |work, reason| {
        Ok(Discovery {
            certificate: None,
            work,
            reason: Some(reason),
        })
    };
    let Some(mut s) = problem.compile()? else {
        return unknown(0, "no degree bound within the coordinate limit");
    };
    let width = s.query.len();
    let live = s.live();
    let n = live.len();
    if n < width {
        for row in s.rows.iter_mut().chain([&mut s.query]) {
            for (i, &j) in live.iter().enumerate() {
                row[i] = std::mem::take(&mut row[j]);
            }
            row.truncate(n);
        }
    }
    let m = s.rows.len();
    // Even the empty factorization has to establish a zero observation.
    let work = s.work(n);
    if work > budget {
        return unknown(0, "budget exhausted");
    }
    // Complete the constraint rows to a basis with coordinate observations.
    // The added pivots are free. Setting them to zero gives one candidate.
    // This single factorization also tells us if the target depends on them.
    for i in 0..n {
        let mut row = vec![Q::zero(); n];
        row[i] = Q::one();
        s.rows.push(row);
    }
    let factor = linear::factor(&s.rows, std::slice::from_ref(&s.query))?;
    let ports: Vec<_> = factor
        .ports
        .iter()
        .map(|&j| s.values.get(j).cloned().unwrap_or_default())
        .collect();
    if factor.weights[..m]
        .iter()
        .zip(&s.values)
        .any(|(r, b)| linear::project(r, &ports) != *b)
    {
        return unknown(work, "inconsistent conditions");
    }
    let mut weights = vec![Q::zero(); m];
    let span = factor.queries[0]
        .as_ref()
        .ok_or("incomplete coordinate basis")?;
    for (&i, a) in factor.ports.iter().zip(span) {
        if i < m {
            weights[i] = a.clone();
        } else if !a.is_zero() {
            return unknown(work, "observation varies across solutions");
        }
    }
    let mut coefficients = vec!["0".to_string(); width];
    let factorials: Vec<_> = factorials().take(width).collect();
    for (&j, row) in live.iter().zip(&factor.weights[m..]) {
        coefficients[j] = (linear::project(row, &ports) / &factorials[j]).to_string();
    }
    let value = linear::project(&weights, &s.values).to_string();
    let weights = weights.iter().map(ToString::to_string).collect::<Vec<_>>();
    if coefficients
        .iter()
        .chain(&weights)
        .chain([&value])
        .any(|v| v.len() > 4096)
    {
        return unknown(work, "certificate size limit");
    }
    Ok(Discovery {
        work,
        reason: None,
        certificate: Some(Certificate {
            schema: SCHEMA.into(),
            problem: problem.clone(),
            order: s.order,
            weights,
            answer: Answer {
                coefficients,
                value,
            },
        }),
    })
}

impl Certificate {
    /// Check a witness and a spanning identity without factoring or searching.
    pub fn verify(&self) -> bool {
        self.check(usize::MAX).is_ok()
    }

    pub(crate) fn check_budget(&self, budget: usize) -> Result<()> {
        self.check(budget).map(drop)
    }

    fn check(&self, budget: usize) -> Result<System> {
        let s = self.problem.compile()?.ok_or("missing degree bound")?;
        if budget != usize::MAX && s.work(s.live().len()) > budget {
            return Err("budget exhausted".into());
        }
        if self.schema != SCHEMA
            || self.order != s.order
            || self.weights.len() != s.rows.len()
            || self.answer.coefficients.len() != s.query.len()
        {
            return Err("invalid operator certificate shape".into());
        }
        let u = self
            .answer
            .coefficients
            .iter()
            .zip(factorials())
            .map(|(c, f)| Ok(evidence(c)? * f))
            .collect::<Result<Vec<_>>>()?;
        let mut span = vec![Q::zero(); s.query.len()];
        for ((row, rhs), w) in s.rows.iter().zip(&s.values).zip(&self.weights) {
            if linear::project(row, &u) != *rhs {
                return Err("invalid polynomial witness".into());
            }
            let a = evidence(w)?;
            for (v, c) in span.iter_mut().zip(row) {
                *v += &a * c;
            }
        }
        if span != s.query || linear::project(&s.query, &u) != evidence(&self.answer.value)? {
            return Err("unproved observation".into());
        }
        Ok(s)
    }
}

fn lean_row(terms: &[Term]) -> Result<String> {
    let mut row = "fun _ => 0".to_owned();
    for t in terms.iter().rev() {
        let a = input(&t.weight)?;
        let h = input(&t.shift)?;
        let r = t.derivative;
        row = format!("combine ({a}) (term 1 ({h}) {r}) ({row})");
    }
    Ok(row)
}

fn list(xs: &[String]) -> Result<String> {
    Ok(xs
        .iter()
        .map(|x| evidence(x).map(|a| a.to_string()))
        .collect::<Result<Vec<_>>>()?
        .join(", "))
}

impl Certificate {
    /// Prove existence and a common observation over all finitely supported
    /// Taylor sequences. The proof recomputes each row from the original terms.
    pub fn lean_source(&self) -> Result<String> {
        self.lean_with_budget(usize::MAX)
    }

    pub(crate) fn lean_with_budget(&self, budget: usize) -> Result<String> {
        let s = self.check(budget)?;
        let n = s.query.len();
        let k = self.order;
        let b = n - k;
        let m = lean_row(&self.problem.operator)?;
        let target = lean_row(&self.problem.find)?;
        let rhs = list(&self.problem.rhs)?;
        let len = self.problem.rhs.len();
        let witness = list(&self.answer.coefficients)?;
        let value = evidence(&self.answer.value)?;
        let mut src = include_str!("../lean/Operator.lean").to_owned();
        src += &format!("\ndef opRow : Row := {m}\ndef target : Row := {target}\ndef rhs := coeff [{rhs}]\ndef witness := coeff [{witness}]\n");
        let mut givens = String::new();
        let mut intro = String::new();
        let mut rules = vec!["Operator.empty".to_owned()];
        for (i, g) in self.problem.given.iter().enumerate() {
            src += &format!("def obs{i} : Row := {}\n", lean_row(&g.terms)?);
            givens += &format!("pair obs{i} p B = ({}) ∧ ", input(&g.value)?);
            intro += &format!("g{i}, ");
        }
        let mut dual = "fun _ => 0".to_owned();
        for (i, w) in self.weights.iter().enumerate().rev() {
            let a = evidence(w)?;
            if a.is_zero() {
                continue;
            }
            let row = if i < b {
                if !rules.iter().any(|r| r == "law") {
                    rules.push("law".into());
                }
                format!("shift opRow {i}")
            } else {
                rules.push(format!("g{}", i - b));
                format!("obs{}", i - b)
            };
            dual = format!("combine ({a}) ({row}) ({dual})");
        }
        if rules.len() > 1 {
            rules.push("Operator.linear".into());
        }
        let rules = rules.join(", ");
        let proof = "refine ⟨by decide +kernel, ?_⟩\n      ".repeat(self.problem.given.len());
        src += &format!(
            r#"
def valid (B : Nat) (p : Row) : Prop :=
  (∀ i ≥ B, p i = 0) ∧ {givens}(∀ j, pair (shift opRow j) p B = rhs j)

theorem certified : (valid {n} witness ∧ pair target witness {n} = ({value})) ∧
    ∀ B p, valid B p → pair target p B = ({value}) := by
  have tailRhs : ∀ i ≥ {b}, rhs i = 0 := by
    intro i hi
    by_cases h : i < {len}
    · have hzero : ∀ j : Fin {len}, {b} ≤ j.val → rhs j = 0 := by decide +kernel
      exact hzero ⟨i,h⟩ hi
    · exact beyond _ _ (show {len} ≤ i by omega)
  constructor
  · constructor
    · refine ⟨?_, ?_⟩
      · intro i hi
        exact beyond _ _ hi
      {proof}exact allRows opRow witness rhs {n} (fun i hi => tailRhs i (by omega)) (by decide +kernel)
    · decide +kernel
  · rintro B p ⟨hp, {intro}law⟩
    have supp := bound opRow p B {k} {b} hp (by decide +kernel) (by decide +kernel)
      (fun j hj => (law j).trans (tailRhs j hj))
    rw [agrees target ({dual}) p B {n} supp (by decide +kernel)]
    simp only [{rules}] <;> decide +kernel

#print axioms certified
"#
        );
        Ok(src)
    }
}
