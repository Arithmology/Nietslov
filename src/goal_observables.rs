//! Recover the affine hull of a nonempty real model. Equalities give
//! containment. Independent feasible displacements prove completeness.
use super::{bounds::affine, feasible::charge, scalar, Answer, Goal, Problem, Terms, Test, Q};
use crate::{
    goal::{projection, Trial},
    linear, Result,
};
use num_traits::{One, Signed, Zero};

const MISSING: &str = "no certified affine hull";

fn row(terms: &Terms, n: usize) -> Vec<Q> {
    let mut r = vec![Q::zero(); n + 1];
    for (m, c) in terms {
        r[m.iter().position(|&e| e == 1).unwrap_or(n)] = Q::from_integer(c.clone());
    }
    r
}

struct Hull {
    origin: Vec<Q>,
    axes: linear::Kernel,
    point: Vec<Q>,
    tight: String,
}

impl Problem {
    pub(in crate::goal) fn needs_observables(&self) -> bool {
        self.task == Goal::Determine
            && self.target.as_ref().is_some_and(|(_, ts, _)| !affine(ts))
            && self
                .guards
                .iter()
                .any(|g| matches!(g.test, Test::Nonnegative))
    }

    // A positive maximum disproves tightness. Move halfway to its
    // witness so this guard has slack without losing any earlier slack.
    fn forced_zero(&self, bound: &Answer, point: &mut [Q], left: &mut usize) -> Result<bool> {
        let Answer::Extremum {
            value,
            example,
            identity,
            ..
        } = bound
        else {
            return Err(MISSING.into());
        };
        if value == "0" {
            return Ok(identity.is_none());
        }
        charge(left, point.len())?;
        for (x, key) in point.iter_mut().zip(&self.vars) {
            *x = (&*x + projection::number(example.get(key).ok_or(MISSING)?)?)
                / Q::from_integer(2.into());
        }
        if !self.satisfies(point) || !self.admissible(point, left)? {
            return Err(MISSING.into());
        }
        Ok(false)
    }

    fn hull(&mut self, left: &mut usize, trace: &mut Vec<Trial>, emit: bool) -> Result<Hull> {
        if !self.real_coordinates
            || self.finite.is_some()
            || self.quotient.is_some()
            || !self.affine()
            || self
                .guards
                .iter()
                .any(|g| !affine(&g.terms) || !matches!(g.test, Test::Nonnegative | Test::Positive))
        {
            return Err("expected real affine constraints".into());
        }
        let n = self.vars.len();
        let mut rows = self
            .rows
            .iter()
            .map(|(ts, _)| row(ts, n))
            .collect::<Vec<_>>();
        let solve = |rows: &[Vec<Q>], left: &mut usize| -> Result<_> {
            charge(left, rows.len() * (n + 1))?;
            let mut k = linear::nullspace(rows)?;
            if k.free.pop() != Some(n) {
                return Err(MISSING.into());
            }
            let mut o = k.basis.pop().ok_or(MISSING)?;
            o.pop();
            Ok((o, k))
        };
        let (mut origin, mut axes) = solve(&rows, left)?;
        let mut point = if self.guards.is_empty() {
            origin.clone()
        } else {
            self.feasible_point(&origin, &axes.basis, left)?
                .ok_or(MISSING)?
        };
        let mut tight = String::new();
        // A tight inequality at one point is only a candidate. Require a
        // certified upper bound of zero before adding it as an equality.
        for i in 0..self.guards.len() {
            let g = &self.guards[i];
            if !matches!(g.test, Test::Nonnegative)
                || !Self::evaluate_terms(&g.terms, &point).is_zero()
            {
                continue;
            }
            let r = row(&g.terms, n);
            charge(left, (n + 1) * axes.basis.len())?;
            if axes.basis.iter().all(|d| linear::project(&r, d).is_zero()) {
                continue;
            }
            let original = self
                .target
                .replace((g.expr.clone(), g.terms.clone(), g.den.clone()));
            let task = std::mem::replace(&mut self.task, Goal::Maximum);
            let bound = self.extremum(left, trace).and_then(|a| {
                if !self.forced_zero(&a, &mut point, left)? {
                    return Ok(false);
                }
                if emit {
                    let (diff, steps) = self.bound_steps(&a, *left)?;
                    let steps = steps.replace('\n', "\n  ");
                    let expr = self.guards[i].expr.lean();
                    let mut lo = "guard".to_owned() + &".2".repeat(i);
                    if i + 1 < self.guards.len() {
                        lo += ".1";
                    }
                    tight += &format!("  have hi{i} : 0 ≤ {diff} := by\n  {steps}\n  have tight{i} : {expr} = 0 := Std.le_antisymm (Lean.Grind.OrderedAdd.sub_nonneg_iff.mp hi{i}) {lo}\n");
                }
                Ok(true)
            });
            self.task = task;
            self.target = original;
            if bound? {
                rows.push(r);
                (origin, axes) = solve(&rows, left)?;
            }
        }
        trace.push(Trial {
            depth: 0,
            equations: rows.len(),
            coordinates: n + 1,
            parameters: Some(axes.free.len()),
            index: None,
        });
        Ok(Hull {
            origin,
            axes,
            point,
            tight,
        })
    }

    fn points(&self, h: &Hull, left: &mut usize) -> Result<Vec<Vec<String>>> {
        let mut points = vec![h.point.iter().map(ToString::to_string).collect()];
        let mut steps = vec![Q::one(); h.axes.free.len()];
        for g in &self.guards {
            charge(left, (self.vars.len() + 1) * steps.len())?;
            let r = row(&g.terms, self.vars.len());
            let slack = Self::evaluate_terms(&g.terms, &h.point) / &g.den;
            for (step, d) in steps.iter_mut().zip(&h.axes.basis) {
                let slope = linear::project(&r, d) / &g.den;
                if slope.is_negative() {
                    *step = step.clone().min(&slack / (-&slope - &slope));
                }
            }
        }
        for (d, step) in h.axes.basis.iter().zip(steps) {
            let point = h
                .point
                .iter()
                .zip(d)
                .map(|(x, a)| x + a * &step)
                .collect::<Vec<_>>();
            if !step.is_positive() || !self.satisfies(&point) || !self.admissible(&point, left)? {
                return Err(MISSING.into());
            }
            points.push(point.iter().map(ToString::to_string).collect());
        }
        Ok(points)
    }

    pub(in crate::goal) fn observables(
        &mut self,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        emit: bool,
    ) -> Result<(Answer, String)> {
        if self.task != Goal::Observables && !self.needs_observables() {
            return Err(MISSING.into());
        }
        let h = self.hull(left, trace, emit)?;
        let answer = if let Some((e, ts, _)) = &self.target {
            charge(left, ts.len() + 1)?;
            let value = e.on_space(&h.origin, &h.axes.basis)?.ok_or(MISSING)?;
            Answer::Determined {
                value: value.to_string(),
                example: self
                    .vars
                    .iter()
                    .cloned()
                    .zip(h.point.iter().map(ToString::to_string))
                    .collect(),
            }
        } else {
            let mut basis = vec![];
            for &i in &h.axes.pivots {
                let mut a = vec![String::from("0"); self.vars.len()];
                a[i] = "1".into();
                for (&j, d) in h.axes.free.iter().zip(&h.axes.basis) {
                    a[j] = (-&d[i]).to_string();
                }
                basis.push((a, h.origin[i].to_string()));
            }
            Answer::Observables {
                variables: self.vars.clone(),
                basis,
                free_columns: h.axes.free.clone(),
                points: self.points(&h, left)?,
            }
        };
        let source = if emit {
            self.hull_proof(&h, &answer)?
        } else {
            String::new()
        };
        Ok((answer, source))
    }

    fn hull_proof(&self, h: &Hull, answer: &Answer) -> Result<String> {
        let (params, claim, intro) = self.bound_context();
        let mut facts = vec![];
        let mut proof = format!("by\n  intro guard{intro}\n{}", h.tight);
        let mut names = vec![];
        for &i in &h.axes.pivots {
            let mut fact = format!("v{i} = ({}:K)", h.origin[i]);
            for (&j, d) in h.axes.free.iter().zip(&h.axes.basis) {
                if !d[i].is_zero() {
                    fact += &format!(" + ({}:K)*v{j}", d[i]);
                }
            }
            proof += &format!("  have axis{i} : {fact} := by grind\n");
            facts.push(fact);
            names.push(format!("axis{i}"));
        }
        let theorem = match answer {
            Answer::Determined { value, .. } => {
                let expr = self.target.as_ref().ok_or(MISSING)?.0.lean();
                let claim = format!("{claim} → {expr} = ({value}:K)");
                proof += "  grind (ringSteps := 500000)";
                self.guarded_theorem(answer, &params, &claim, &proof)?
            }
            Answer::Observables {
                points,
                free_columns,
                ..
            } => {
                let mut witnesses = vec![];
                for (i, p) in points.iter().enumerate() {
                    let bind = p
                        .iter()
                        .enumerate()
                        .map(|(j, x)| format!("let v{j} : Rat := {x}; "))
                        .collect::<String>();
                    let mut tests = self.guards.iter().map(|g| g.claim()).collect::<Vec<_>>();
                    tests.extend(
                        self.original
                            .iter()
                            .map(|e| format!("{} = 0", e.lean_over("Rat"))),
                    );
                    for (k, &j) in free_columns.iter().enumerate() {
                        let cmp = if i == k + 1 { ">" } else { "=" };
                        tests.push(format!("v{j} {cmp} ({}:Rat)", points[0][j]));
                    }
                    witnesses.push(format!("({bind}{})", tests.join(" ∧ ")));
                }
                let (witness, exact) = scalar::conjunction(&witnesses);
                let rhs = if facts.is_empty() {
                    "True".into()
                } else {
                    facts.join(" ∧ ")
                };
                let proof = if names.is_empty() {
                    "by intros; trivial".into()
                } else {
                    let body = names
                        .into_iter()
                        .rev()
                        .reduce(|tail, x| format!("(And.intro {x} {tail})"))
                        .unwrap();
                    format!("{proof}  exact {body}")
                };
                let mut s = self.theorem(
                    &params,
                    &format!("({witness}) ∧ ({claim} → {rhs})"),
                    &format!("And.intro {exact} ({proof})"),
                );
                for j in 0..self.vars.len() {
                    s = s.replace(&format!("v{j}"), &format!("_v{j}"));
                }
                s
            }
            _ => return Err(MISSING.into()),
        };
        Ok(format!(
            "{}{theorem}\n#print axioms certified\n",
            projection::HEADER
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::{input::parse, DEFAULT_BUDGET};

    #[test]
    fn a_boundary_witness_does_not_make_a_guard_an_equality() {
        let p = parse("Model real x,y; x+y=1; x>=0; y>=0; maximum x").unwrap();
        let mut left = DEFAULT_BUDGET;
        let bound = p.extremum(&mut left, &mut vec![]).unwrap();
        let mut point = [Q::zero(), Q::one()];
        assert!(!p.forced_zero(&bound, &mut point, &mut left).unwrap());
        assert!(point.iter().all(Signed::is_positive));
        assert_eq!(&point[0] + &point[1], Q::one());
    }
}
