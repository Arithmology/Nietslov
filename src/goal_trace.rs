//! A trace of a power does not require the matrix entries. For a free 3×3
//! matrix, the first two traces and determinant fix the characteristic
//! polynomial. Its companion matrix realizes the supplied observations.
use super::super::{
    model::{self, Object, Symbols},
    ReadMode,
};
use super::{
    closed, Answer, Expr, Goal, Matrix, Operation, Problem, Reader, Result, Trial, Q, SYNTAX,
};
use crate::goal::projection::HEADER;
use num_traits::{One, Zero};

pub(super) struct Power {
    first: Q,
    second: Q,
    det: Q,
    third: Option<Q>,
    exponent: usize,
    names: Vec<String>,
}

fn observation(s: &str, symbols: &Symbols) -> Result<(bool, usize, Vec<Vec<Expr>>)> {
    let (op, body) = s.trim().split_once('(').ok_or(SYNTAX)?;
    if !matches!(op, "trace" | "det") {
        return Err(SYNTAX.into());
    }
    let mut r = Reader {
        text: body,
        names: &mut vec![],
        definitions: &[],
        symbols: Some(symbols),
        mode: ReadMode::Eager,
        checks: &mut vec![],
        left: 48,
    };
    let entries = r.matrix()?;
    let k = r.exponent()?;
    if !r.eat(')')
        || r.peek().is_some()
        || !r.checks.is_empty()
        || entries.len() != 3
        || entries[0].len() != 3
    {
        return Err(SYNTAX.into());
    }
    Ok((op == "det", k, entries))
}

pub(in crate::goal::input) fn read(body: &str) -> Result<Problem> {
    let (facts, goal) = body.rsplit_once(';').ok_or(SYNTAX)?;
    let mut parts = facts.split(';').map(str::trim);
    let declarations = parts
        .next()
        .and_then(|s| s.strip_prefix("real "))
        .ok_or(SYNTAX)?;
    let mut symbols = Symbols::new();
    let mut variables = vec![];
    for (i, key) in declarations.split(',').enumerate() {
        let name = model::name(key)?;
        if i >= 9
            || matches!(name, "trace" | "det")
            || symbols
                .insert(name.to_owned(), Object::Scalar(Expr::Variable(i)))
                .is_some()
        {
            return Err(SYNTAX.into());
        }
        variables.push(name);
    }
    if variables.len() != 9 {
        return Err(SYNTAX.into());
    }
    let (false, exponent, entries) =
        observation(goal.trim().strip_prefix("find ").ok_or(SYNTAX)?, &symbols)?
    else {
        return Err(SYNTAX.into());
    };
    let mut names = vec![];
    for x in entries.iter().flatten() {
        let Expr::Variable(i) = x else {
            return Err(SYNTAX.into());
        };
        let name = variables[*i].to_owned();
        if names.contains(&name) {
            return Err(SYNTAX.into());
        }
        names.push(name);
    }
    let mut given = [None, None, None, None];
    for part in parts {
        let (lhs, rhs) = part.split_once('=').ok_or(SYNTAX)?;
        let (det, k, matrix) = observation(lhs, &symbols)?;
        if matrix != entries {
            return Err(SYNTAX.into());
        }
        let slot = match (det, k) {
            (false, 1) => 0,
            (false, 2) => 1,
            (true, 1) => 2,
            (false, 3) => 3,
            _ => return Err(SYNTAX.into()),
        };
        let mut checks = vec![];
        let q = closed(&model::expression(rhs, &Symbols::new(), &mut checks)?)?;
        if !checks.is_empty() || given[slot].replace(q).is_some() {
            return Err(SYNTAX.into());
        }
    }
    let [Some(first), Some(second), det, third] = given else {
        return Err(SYNTAX.into());
    };
    let det = match (det, &third) {
        (Some(d), None) => d,
        (None, Some(t)) => {
            let b = (&first * &first - &second) / crate::Int::from(2);
            (t + &first * (b - &second)) / crate::Int::from(3)
        }
        _ => return Err(SYNTAX.into()),
    };
    let power = Power {
        first,
        second,
        det,
        third,
        exponent,
        names,
    };
    let mut p = Problem::observation(Goal::Matrix, vec![]);
    p.matrix = Some(Matrix {
        op: Operation::TracePower(Box::new(power)),
        entries,
    });
    Ok(p)
}

impl Power {
    fn second_elementary(&self) -> Q {
        (&self.first * &self.first - &self.second) / crate::Int::from(2)
    }

    fn traces(&self) -> Vec<Q> {
        let mut a = vec![
            Q::from_integer(3.into()),
            self.first.clone(),
            self.second.clone(),
        ];
        let b = self.second_elementary();
        for j in 3..=self.exponent {
            a.push(&self.first * &a[j - 1] - &b * &a[j - 2] + &self.det * &a[j - 3]);
        }
        a
    }

    fn companion(&self) -> [Q; 9] {
        [
            Q::zero(),
            Q::zero(),
            self.det.clone(),
            Q::one(),
            Q::zero(),
            -self.second_elementary(),
            Q::zero(),
            Q::one(),
            self.first.clone(),
        ]
    }

    pub(super) fn answer(&self, left: &mut usize, trials: &mut Vec<Trial>) -> Result<Answer> {
        *left = left
            .checked_sub(9 + 3 * self.exponent)
            .ok_or("budget exhausted")?;
        trials.push(Trial {
            depth: 0,
            equations: 3,
            coordinates: 3,
            index: None,
            parameters: None,
        });
        let value = self.traces()[self.exponent].to_string();
        let example = self
            .names
            .iter()
            .cloned()
            .zip(self.companion().iter().map(ToString::to_string))
            .collect();
        Ok(Answer::Determined { value, example })
    }

    pub(super) fn proof(&self, p: &Problem, answer: &Answer) -> Result<String> {
        let Answer::Determined { value, .. } = answer else {
            return Err(SYNTAX.into());
        };
        let xs = self
            .companion()
            .iter()
            .map(|q| format!("({q}:K)"))
            .collect::<Vec<_>>()
            .join(", ");
        let last = if let Some(t) = &self.third {
            format!("tr (mm m (mm m m))=({t}:K)")
        } else {
            format!("det m=({}:K)", self.det)
        };
        let facts = format!(
            "tr m=({}:K) ∧ tr (mm m m)=({}:K) ∧ {last}",
            self.first, self.second
        );
        let claim = format!(
            "(∃ m : Mat3 K, {facts}) ∧ (∀ m : Mat3 K, ({facts}) → tr (mp m {})=({value}:K))",
            self.exponent
        );
        let expand = if self.third.is_some() { "" } else { ", det" };
        let mut proof = format!(
            "by
  constructor
  · refine ⟨⟨{xs}⟩, ?_⟩
    simp only [tr, mm{expand}]
    grind
  rintro m ⟨a,b,h⟩
  have p0 : tr (mp m 0) = (3:K) := by simp only [mp, tr]; grind
  have p1 : tr (mp m 1) = ({}:K) := by simp only [mp, mm, tr] at a ⊢; grind
  have p2 : tr (mp m 2) = ({}:K) := by simp only [mp, mm, tr] at b ⊢; grind\n",
            self.first, self.second
        );
        if self.third.is_some() {
            proof+=&format!("  have c : det m=({}:K) := by\n    have eq := step m (⟨1,0,0,0,1,0,0,0,1⟩ : Mat3 K)\n    have unit : mm m ⟨1,0,0,0,1,0,0,0,1⟩ = m := by cases m; simp [mm]; grind\n    rw [unit, h, a, b] at eq\n    simp only [tr] at eq\n    grind\n",self.det);
        } else {
            proof += "  have c := h\n";
        }
        for (i, t) in self.traces().iter().enumerate().skip(3) {
            proof+=&format!("  have p{i} : tr (mp m {i})=({t}:K) := by\n    rw [recurrence m {}, a, b, c, p{}, p{}, p{}]\n    grind\n",i-3,i-1,i-2,i-3);
        }
        proof += &format!("  exact p{}", self.exponent);
        let theorem = p.theorem(
            " {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]",
            &claim,
            &proof,
        );
        Ok(format!(
            "{HEADER}{}{theorem}\n#print axioms certified\n",
            include_str!("../lean/Trace.lean")
        ))
    }
}
