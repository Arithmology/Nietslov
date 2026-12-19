//! Ask a smaller question only when the requested projection is still open.
//! Keep the original domain. A feature becomes a row only after a proof.
use super::{binary, feasible::charge, Expr, Goal, Int, Problem, Terms, Test, Q};
use crate::goal::{projection, Answer, Projection, Reduction, Trial};
use crate::{goal::projection::UNKNOWN, Result};

type Feature = (Expr, Terms, Int);
type Form = Vec<(Vec<usize>, String)>;

// Quotient by shifts and nonzero rescaling for search only. The certificate
// retains the actual coefficients of the question that was proved.
fn direction(ts: &Terms) -> Vec<(Vec<usize>, Q)> {
    let mut scale = None;
    ts.iter()
        .filter(|(m, _)| m.iter().any(|&d| d != 0))
        .map(|(m, c)| {
            (
                m.clone(),
                Q::new(c.clone(), scale.get_or_insert(c.clone()).clone()),
            )
        })
        .collect()
}

fn form((_, ts, den): &Feature) -> Form {
    ts.iter()
        .map(|(m, c)| (m.clone(), Q::new(c.clone(), den.clone()).to_string()))
        .collect()
}

impl Problem {
    fn questions(&self, left: &mut usize) -> Result<Vec<Feature>> {
        let (target, terms, _) = self.target.as_ref().ok_or(UNKNOWN)?;
        if self.task != Goal::Determine
            || self.quotient.is_some()
            || self.finite.is_some()
            || self.space.is_some()
            || self.guards.is_empty()
            || self.guards.iter().any(|g| matches!(g.test, Test::Integer))
            || self.vars.len() > 8
            || self.original.len() != self.rows.len()
        {
            return Err(UNKNOWN.into());
        }
        let support = target.variables();
        let mut seen = std::collections::BTreeSet::from([direction(terms)]);
        let mut out = vec![];
        let mut offer = |expr: &Expr| -> Result<()> {
            let mask = expr.variables();
            if mask & support == 0 || out.len() >= 16 {
                return Ok(());
            }
            charge(left, 1)?;
            let Ok((ts, d)) = expr.compile(self.vars.len()) else {
                return Ok(());
            };
            charge(left, ts.len())?;
            let key = direction(&ts);
            if !key.is_empty() && seen.insert(key) {
                out.push((expr.clone(), ts, d));
            }
            Ok(())
        };
        // Both orientations of a comparison lead to the same question.
        for g in &self.guards {
            if let Expr::Apply('-', a, b) = &g.expr {
                if a.variables() == 0 || b.variables() == 0 {
                    offer(a)?;
                    offer(b)?;
                    continue;
                }
            }
            offer(&g.expr)?;
        }
        // A shared coordinate need not have been written in the input.
        let axes = (0..self.vars.len())
            .filter(|i| support & (1 << i) != 0)
            .collect::<Vec<_>>();
        for (k, &i) in axes.iter().enumerate() {
            for &j in &axes[k + 1..] {
                for op in ['+', '-', '*'] {
                    offer(&binary(op, Expr::Variable(i), Expr::Variable(j)))?;
                }
            }
        }
        for i in axes {
            offer(&Expr::Variable(i))?;
        }
        Ok(out)
    }
}

const MAX_STEPS: usize = 4;
const INVALID: &str = "invalid reduction chain";

fn supported(proof: &Projection) -> bool {
    proof.quadratic.is_none() && proof.positive_factor.is_empty()
}

impl Problem {
    fn append_fact(&mut self, expr: Expr, value: &str, left: &mut usize) -> Result<()> {
        let residual = binary('-', expr, Expr::Number(projection::number(value)?));
        let row = residual.compile(self.vars.len())?;
        charge(left, row.0.len() + 1)?;
        self.rows.push(row);
        self.original.push(residual);
        Ok(())
    }

    fn prove_question(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
    ) -> Result<(Answer, Option<Projection>)> {
        match projection::discover(self, left) {
            Ok((a, proof)) if supported(&proof) => Ok((a, Some(proof))),
            Err(e) if e == "budget exhausted" => Err(e),
            _ => self
                .bound_equality(left, trace, false)
                .map(|(a, _)| (a, None)),
        }
    }

    pub(in crate::goal) fn reduce_target(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
    ) -> Result<(Answer, Projection, Vec<Reduction>)> {
        let mut questions = self.questions(left)?;
        let mut chain = vec![];
        // Newly proved rows can settle a question that was previously open.
        // Consume each successful direction once, always retrying the goal first.
        while chain.len() < MAX_STEPS {
            let mut next = None;
            for (i, q) in questions.iter().enumerate() {
                let target = self.target.replace(q.clone());
                let result = self.prove_question(left, trace);
                self.target = target;
                match result {
                    Ok((Answer::Determined { value, .. }, proof)) => {
                        next = Some((i, value, proof));
                        break;
                    }
                    Err(e) if e == "budget exhausted" => return Err(e),
                    _ => (),
                }
            }
            let (i, value, proof) = next.ok_or(UNKNOWN)?;
            let q = questions.remove(i);
            let terms = form(&q);
            self.append_fact(q.0, &value, left)?;
            chain.push(Reduction {
                terms,
                value,
                projection: proof,
            });
            match projection::discover(self, left) {
                Ok((a, proof)) if supported(&proof) => return Ok((a, proof, chain)),
                Err(e) if e == "budget exhausted" => return Err(e),
                _ => (),
            }
        }
        Err(UNKNOWN.into())
    }

    fn local_identity(&self, proof: &Projection, value: &str) -> Result<String> {
        let expr = self.target.as_ref().ok_or(INVALID)?.0.lean();
        let mut eq = self.original.iter().map(Expr::lean).collect::<Vec<_>>();
        eq.push(format!("(t - {expr})"));
        let ident = proof.identity(&eq, self.vars.len(), &[value.to_owned()], "")?;
        let mut cases = String::new();
        if !proof.excluded.is_empty() {
            let alternatives = std::iter::once(value).chain(proof.excluded.iter().map(|(r,_)|r.as_str()))
                .map(|r|format!("t = ({r} : K)")).collect::<Vec<_>>().join(" ∨ ");
            cases=format!("  have choices : {alternatives} := by grind\n");
        }
        Ok(format!("  let t : K := {expr}\n  have ht : t - {expr} = 0 := by grind\n  {ident}\n  simp only [*] at ident\n{cases}  grind (ringSteps := 500000)"))
    }

    pub(in crate::goal) fn check_reductions(
        &mut self,
        chain: &[Reduction],
        answer: &Answer,
        final_proof: &Projection,
        mut left: usize,
        emit: bool,
    ) -> Result<String> {
        let Answer::Determined { value, example } = answer else {
            return Err(INVALID.into());
        };
        if chain.is_empty() || chain.len() > MAX_STEPS || !supported(final_proof) {
            return Err(INVALID.into());
        }
        let mut questions = self.questions(&mut left)?;
        let base = self.rows.len();
        let mut steps = String::new();
        for r in chain {
            let i = questions
                .iter()
                .position(|q| form(q) == r.terms)
                .ok_or(INVALID)?;
            let q = questions.remove(i);
            let expr = q.0.clone();
            let target = self.target.replace(q);
            // The final point must witness every preceding equality too.
            let local = if let Some(proof) = &r.projection {
                if !supported(proof) {
                    return Err(INVALID.into());
                }
                let a = Answer::Determined {
                    value: r.value.clone(),
                    example: example.clone(),
                };
                proof.check(self, &a, &mut left)?;
                if emit {
                    self.local_identity(proof, &r.value)?
                } else {
                    String::new()
                }
            } else {
                let (a, local) = self.bound_equality(&mut left, &mut vec![], emit)?;
                if !matches!(a,Answer::Determined{value,..} if value == r.value) {
                    return Err(INVALID.into());
                }
                local
            };
            self.target = target;
            let index = self.rows.len();
            self.append_fact(expr, &r.value, &mut left)?;
            if emit {
                steps += &format!("  have h{index} : {} = 0 := by\n    apply Lean.Grind.AddCommGroup.sub_eq_zero_iff.mpr\n  {}\n",self.original[index].lean(),local.replace('\n',"\n  "));
            }
        }
        final_proof.check(self, answer, &mut left)?;
        if !emit {
            return Ok(String::new());
        }
        steps += &self.local_identity(final_proof, value)?;
        self.rows.truncate(base);
        self.original.truncate(base);
        let (params, claim, intro) = self.bound_context();
        let target = self.target.as_ref().ok_or(INVALID)?.0.lean();
        let claim = format!("{claim} → {target} = ({value} : K)");
        let proof = format!("by\n  intro guard{intro}\n{steps}");
        let theorem = self.guarded_theorem(answer, &params, &claim, &proof)?;
        Ok(format!(
            "{}{theorem}\n#print axioms certified\n",
            projection::HEADER
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::input::parse;
    #[test]
    fn smaller_questions_follow_the_requested_coordinates() {
        let p = parse("Model real r,s,t; t>=1; 0<=2*r; r<=7; r*s=4; find r^3+s^3").unwrap();
        let qs = p.questions(&mut 1000).unwrap();
        assert_eq!(qs.len(), 5);
        assert!(qs.iter().all(|(q, _, _)| q.variables() & 4 == 0));
        assert!(qs
            .iter()
            .any(|q| form(q) == vec![(vec![0, 1, 0], "1".into()), (vec![1, 0, 0], "1".into())]));
        assert!(p.questions(&mut 0).is_err());
    }
}
