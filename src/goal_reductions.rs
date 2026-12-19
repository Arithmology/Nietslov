//! Ask a smaller question only when the requested projection is still open.
//! Keep the original domain. A feature becomes a row only after a proof.
use super::{binary, feasible::charge, Expr, Goal, Int, Problem, Terms, Test, Q};
use crate::{
    goal::{
        projection::{self, UNKNOWN},
        Answer, BoundIdentity, Counterexample, Projection, Reduction, ReductionSearch, Trial,
    },
    Result,
};
use num_traits::{One, Signed, Zero};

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
    fn eligible(&self) -> Result<()> {
        if !matches!(self.task, Goal::Determine | Goal::Minimum | Goal::Maximum)
            || self.quotient.is_some()
            || self.finite.is_some()
            || self.space.is_some()
            || self.guards.is_empty()
            || self.guards.iter().any(|g| matches!(g.test, Test::Integer))
            || self.original.len() != self.rows.len()
        {
            return Err(UNKNOWN.into());
        }
        Ok(())
    }
    fn questions(&self, points: &[Vec<Q>], left: &mut usize) -> Result<Vec<Feature>> {
        let (target, terms, den) = self.target.as_ref().ok_or(UNKNOWN)?;
        let support = target.variables();
        // Work backwards through the premises before choosing which guards to
        // ask about. Keep the larger feature dictionary local to the target.
        let relevant = if support.count_ones() as usize == self.vars.len() {
            support
        } else {
            charge(left, self.original.len() + self.guards.len())?;
            let links = self
                .original
                .iter()
                .chain(self.guards.iter().map(|g| &g.expr))
                .map(Expr::variables)
                .collect::<Vec<_>>();
            crate::goal::composition::closure(support, &links)
        };
        let axes = (0..self.vars.len())
            .filter(|i| support & (1 << i) != 0)
            .collect::<Vec<_>>();
        let learned = hypotheses(points, &axes, left)?;
        let mut seen = std::collections::BTreeSet::from([direction(terms)]);
        let mut out = vec![];
        let mut offer = |expr: &Expr, left: &mut usize| -> Result<()> {
            let mask = expr.variables();
            if mask & relevant == 0 {
                return Ok(());
            }
            charge(left, 1)?;
            let Ok((ts, d)) = expr.compile(self.vars.len()) else {
                return Ok(());
            };
            charge(left, ts.len())?;
            // Replaying the canonical polynomial must fit the shared compiler too.
            let size: usize = ts.iter().map(|(m, _)| 1 + m.iter().sum::<usize>()).sum();
            if size > super::super::EXPR_SIZE {
                return Ok(());
            }
            let key = direction(&ts);
            if !key.is_empty()
                && ts.iter().all(|(m, c)| {
                    m.iter().sum::<usize>() <= projection::MAX_DEGREE && c.bits() <= 1024
                })
                && d.bits() <= 1024
                && seen.insert(key)
            {
                out.push((expr.clone(), ts, d));
            }
            Ok(())
        };
        // Both orientations of a comparison lead to the same question.
        for g in &self.guards {
            if let Expr::Apply('-', a, b) = &g.expr {
                if a.variables() == 0 || b.variables() == 0 {
                    offer(a, left)?;
                    offer(b, left)?;
                    continue;
                }
            }
            offer(&g.expr, left)?;
        }
        // For T bounded by a multiple of G ≥ 0, ask whether T - λG is
        // constant. Cancel a shared monomial to suggest λ. Neither the
        // cancellation nor the observed points establish the bound.
        if matches!(self.task, Goal::Minimum | Goal::Maximum) {
            for g in &self.guards {
                if !matches!(g.test, Test::Nonnegative) {
                    continue;
                }
                charge(left, g.terms.len())?;
                for (powers, c) in &g.terms {
                    if powers.iter().all(|&d| d == 0) {
                        continue;
                    }
                    if let Ok(i) = terms.binary_search_by_key(&powers, |(m, _)| m) {
                        let scale = Q::new(&terms[i].1 * &g.den, c * den);
                        if scale.is_positive() == (self.task == Goal::Minimum) {
                            let part = binary('*', Expr::Number(scale), g.expr.clone());
                            offer(&binary('-', target.clone(), part), left)?;
                        }
                    }
                }
            }
        }
        // A shared coordinate need not have been written in the input.
        for expr in learned {
            offer(&expr, left)?;
        }
        for (k, &i) in axes.iter().enumerate() {
            for &j in &axes[k + 1..] {
                for op in ['+', '-', '*'] {
                    offer(&binary(op, Expr::Variable(i), Expr::Variable(j)), left)?;
                }
            }
        }
        for i in axes {
            offer(&Expr::Variable(i), left)?;
        }
        Ok(out)
    }
}

// Build candidate coordinates from the kernel of observed feature differences.
// Only the exact projection or the two bounds can certify a surviving form.
fn hypotheses(points: &[Vec<Q>], axes: &[usize], left: &mut usize) -> Result<Vec<Expr>> {
    if points.len() < 2 {
        return Ok(vec![]);
    }
    let mut out = vec![];
    let linear = axes.iter().copied().map(Expr::Variable).collect::<Vec<_>>();
    let mut quadratic = vec![];
    for (k, &i) in axes.iter().enumerate() {
        for &j in &axes[k..] {
            quadratic.push(binary('*', Expr::Variable(i), Expr::Variable(j)));
        }
    }
    for features in [linear, quadratic] {
        charge(left, points.len() * features.len() * features.len())?;
        let polynomials = features
            .iter()
            .map(|e| e.compile(points[0].len()).map(|r| r.0))
            .collect::<Result<Vec<_>>>()?;
        let encode = |point: &[Q]| {
            polynomials
                .iter()
                .map(|ts| Problem::evaluate_terms(ts, point))
                .collect::<Vec<_>>()
        };
        let origin = encode(&points[0]);
        let rows = points[1..]
            .iter()
            .map(|p| {
                encode(p)
                    .into_iter()
                    .zip(&origin)
                    .map(|(x, y)| x - y)
                    .collect()
            })
            .collect::<Vec<Vec<Q>>>();
        for v in crate::linear::nullspace(&rows)?.basis {
            let mut terms = v.iter().zip(&features).filter(|(c, _)| !c.is_zero());
            let Some((scale, x)) = terms.next() else {
                continue;
            };
            let expr = terms.fold(x.clone(), |sum, (c, e)| {
                let k = c / scale;
                let term = if k.is_one() {
                    e.clone()
                } else {
                    binary('*', Expr::Number(k), e.clone())
                };
                binary('+', sum, term)
            });
            out.push(expr);
        }
    }
    Ok(out)
}

fn evaluate(q: &Feature, x: &[Q]) -> Q {
    Problem::evaluate_terms(&q.1, x) / &q.2
}

impl Problem {
    fn challenge(
        &self,
        questions: &mut Vec<Feature>,
        points: &[Vec<Q>],
        left: &mut usize,
        report: &mut ReductionSearch,
    ) -> Result<()> {
        report.samples = points.len();
        report.candidates = questions.len();
        let target = self.target.as_ref().ok_or(UNKNOWN)?;
        if points.len() >= 2 {
            charge(
                left,
                points.len()
                    * (target.1.len() + questions.iter().map(|q| q.1.len()).sum::<usize>()),
            )?;
            let values = points
                .iter()
                .map(|x| evaluate(target, x))
                .collect::<Vec<_>>();
            let mut pair = values.iter().position(|v| v != &values[0]).map(|j| [0, j]);
            let mut same_on = None;
            questions.retain(|q| {
                let readings = points.iter().map(|x| evaluate(q, x)).collect::<Vec<_>>();
                if same_on.is_none() && pair.is_some() {
                    let mut first = std::collections::BTreeMap::new();
                    for (j, v) in readings.iter().enumerate() {
                        let i = *first.entry(v).or_insert(j);
                        if values[i] != values[j] {
                            pair = Some([i, j]);
                            same_on = Some(form(q));
                            break;
                        }
                    }
                }
                readings.iter().all(|v| v == &readings[0])
            });
            report.refuted = report.candidates - questions.len();
            if let Some(indices) = pair {
                report.counterexample = Some(Counterexample {
                    points: indices.map(|i| {
                        self.vars
                            .iter()
                            .cloned()
                            .zip(points[i].iter().map(ToString::to_string))
                            .collect()
                    }),
                    values: indices.map(|i| values[i].to_string()),
                    same_on,
                });
                if self.task == Goal::Determine {
                    return Err(UNKNOWN.into());
                }
            }
        }
        // Never feed an existing premise straight back into the projection.
        let known = self
            .rows
            .iter()
            .map(|(ts, _)| direction(ts))
            .collect::<Vec<_>>();
        questions.retain(|q| !known.contains(&direction(&q.1)));
        Ok(())
    }
}

// Replay the recorded question without rediscovering it or relying on any
// sampled point. Compile only a bounded, canonical sparse polynomial.
fn recorded(r: &Reduction, n: usize, left: &mut usize) -> Result<Feature> {
    if r.terms.is_empty() || r.terms.len() > super::super::EXPR_SIZE {
        return Err(INVALID.into());
    }
    let mut terms = Vec::new();
    for (powers, c) in &r.terms {
        if powers.len() != n
            || powers.iter().any(|&d| d > projection::MAX_DEGREE)
            || powers.iter().sum::<usize>() > projection::MAX_DEGREE
        {
            return Err(INVALID.into());
        }
        charge(left, n + 1 + powers.iter().sum::<usize>())?;
        let mut term = Expr::Number(projection::number(c)?);
        for (i, &d) in powers.iter().enumerate().filter(|(_, d)| **d != 0) {
            let x = Expr::Variable(i);
            let factor = if d == 1 {
                x
            } else {
                Expr::Power(Box::new(x), d)
            };
            term = if matches!(&term,Expr::Number(c) if c.is_one()) {
                factor
            } else {
                binary('*', term, factor)
            };
        }
        terms.push(term);
    }
    // Bound stack depth even for a long untrusted certificate.
    fn sum(xs: &mut [Expr]) -> Expr {
        if xs.len() == 1 {
            return std::mem::replace(&mut xs[0], Expr::Variable(0));
        }
        let (a, b) = xs.split_at_mut(xs.len() / 2);
        binary('+', sum(a), sum(b))
    }
    let expr = sum(&mut terms);
    let (ts, d) = expr.compile(n)?;
    let q = (expr, ts, d);
    if form(&q) != r.terms {
        return Err(INVALID.into());
    }
    Ok(q)
}

// A nonzero constant product transfers a known weak sign to a strict
// sign on the other factor. Propagate along the product graph to closure.
// Keep the derivations local, including when a new row exposes a product.
impl Problem {
    fn signs(&mut self, left: &mut usize, emit: bool) -> Result<String> {
        let n = self.vars.len();
        let mut edges = vec![vec![]; n];
        for (ts, _) in &self.rows {
            charge(left, 1)?;
            let [(m, c), (powers, a)] = ts.as_slice() else {
                continue;
            };
            if m.iter().any(|&d| d != 0)
                || c.is_zero()
                || a.is_zero()
                || powers.iter().sum::<usize>() != 2
            {
                continue;
            }
            let mut vars = powers
                .iter()
                .enumerate()
                .filter(|(_, d)| **d == 1)
                .map(|(i, _)| i);
            let (Some(i), Some(j)) = (vars.next(), vars.next()) else {
                continue;
            };
            let same = a.is_positive() != c.is_positive();
            edges[i].push((j, same));
            edges[j].push((i, same));
        }
        let mut queue = std::collections::VecDeque::new();
        let mut seen = vec![false; n];
        for g in &self.guards {
            charge(left, 1)?;
            if !matches!(g.test, Test::Nonnegative | Test::Positive) || !g.den.is_positive() {
                continue;
            }
            if let Some((i, a, b)) = super::axis(&g.terms) {
                if b.is_none_or(|x| !x.is_positive()) && !seen[i] {
                    queue.push_back((i, a.is_positive()));
                    seen[i] = true;
                }
            }
        }
        let mut steps = String::new();
        let signed = |i, positive| {
            if positive {
                Expr::Variable(i)
            } else {
                binary('-', super::number(0), Expr::Variable(i))
            }
        };
        while let Some((i, s)) = queue.pop_front() {
            for &(j, same) in &edges[i] {
                if seen[j] {
                    continue;
                }
                let sign = s == same;
                seen[j] = true;
                queue.push_back((j, sign));
                let expr = signed(j, sign);
                let (terms, den) = expr.compile(n)?;
                charge(left, terms.len() + 1)?;
                if emit {
                    let a = signed(i, s).lean();
                    let b = expr.lean();
                    steps+=&format!("  have sign{j} : 0 < {b} := by\n    by_cases h : 0 < {b}\n    · exact h\n    · have hp : 0 < {a} * {b} := by grind\n      have hn := Lean.Grind.OrderedRing.mul_nonneg (a := {a}) (b := -{b}) (by grind) (by grind)\n      grind\n");
                }
                self.guards.push(super::Guard {
                    expr,
                    test: Test::Positive,
                    terms,
                    den,
                });
            }
        }
        Ok(steps)
    }
}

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
        report: &mut Option<ReductionSearch>,
    ) -> Result<(Answer, Option<Projection>, Vec<Reduction>)> {
        self.eligible()?;
        let points = projection::probes(self, left)?;
        let mut questions = self.questions(&points, left)?;
        let report = report.insert(ReductionSearch::default());
        self.challenge(&mut questions, &points, left, report)?;
        let goal = self.task;
        self.task = Goal::Determine;
        let mut chain = vec![];
        let guards = self.guards.len();
        self.signs(left, false)?;
        if report.counterexample.is_none()
            && guards != self.guards.len()
            && self
                .target
                .as_ref()
                .is_some_and(|(_, ts, _)| super::bounds::affine(ts))
        {
            match projection::discover(self, left) {
                Ok((a, proof)) if supported(&proof) => return Ok((a, Some(proof), chain)),
                Err(e) if e == "budget exhausted" => return Err(e),
                _ => (),
            }
        }
        // Newly proved rows can settle a question that was previously open.
        // Consume each successful direction once, always retrying the goal first.
        while !questions.is_empty() {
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
            self.signs(left, false)?;
            chain.push(Reduction {
                terms,
                value,
                projection: proof,
            });
            if report.counterexample.is_none() {
                match projection::discover(self, left) {
                    Ok((a, proof)) if supported(&proof) => return Ok((a, Some(proof), chain)),
                    Err(e) if e == "budget exhausted" => return Err(e),
                    _ => (),
                }
            }
            if matches!(goal, Goal::Minimum | Goal::Maximum) {
                self.task = goal;
                let bound = self.extremum(left, trace);
                self.task = Goal::Determine;
                match bound {
                    Ok(a @ Answer::Extremum { identity: None, .. }) => return Ok((a, None, chain)),
                    Err(e) if e == "budget exhausted" => return Err(e),
                    _ => (),
                }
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
            let alternatives = std::iter::once(value)
                .chain(proof.excluded.iter().map(|(r, _)| r.as_str()))
                .map(|r| format!("t = ({r} : K)"))
                .collect::<Vec<_>>()
                .join(" ∨ ");
            cases = format!("  have choices : {alternatives} := by grind\n");
        }
        Ok(format!("  let t : K := {expr}\n  have ht : t - {expr} = 0 := by grind\n  {ident}\n  simp only [*] at ident\n{cases}  grind (ringSteps := 500000)"))
    }

    pub(in crate::goal) fn check_reductions(
        &mut self,
        chain: &[Reduction],
        answer: &Answer,
        final_proof: Option<&Projection>,
        mut left: usize,
        emit: bool,
    ) -> Result<String> {
        let goal = self.task;
        self.eligible()?;
        // A projected constant proves the stronger equality. A varying
        // objective instead needs weights and an attained endpoint.
        let constant;
        let (answer, value, example) = match (goal, answer, final_proof) {
            (Goal::Determine, Answer::Determined { value, example }, Some(p)) if supported(p) => {
                (answer, value, example)
            }
            (
                Goal::Minimum | Goal::Maximum,
                Answer::Extremum {
                    identity: Some(BoundIdentity::Constant),
                    value,
                    example,
                    weights,
                },
                Some(p),
            ) if supported(p) && weights.is_empty() => {
                constant = Answer::Determined {
                    value: value.clone(),
                    example: example.clone(),
                };
                (&constant, value, example)
            }
            (
                Goal::Minimum | Goal::Maximum,
                Answer::Extremum {
                    identity: None,
                    value,
                    example,
                    ..
                },
                None,
            ) if !chain.is_empty() => (answer, value, example),
            _ => return Err(INVALID.into()),
        };
        self.task = Goal::Determine;
        let target = self.target.as_ref().ok_or(INVALID)?;
        let mut seen = std::collections::BTreeSet::from([direction(&target.1)]);
        let base = self.rows.len();
        let guards = self.guards.len();
        let mut steps = self.signs(&mut left, emit)?;
        if chain.is_empty() && guards == self.guards.len() {
            return Err(INVALID.into());
        }
        for r in chain {
            let q = recorded(r, self.vars.len(), &mut left)?;
            let key = direction(&q.1);
            if key.is_empty() || !seen.insert(key) {
                return Err(INVALID.into());
            }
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
            steps += &self.signs(&mut left, emit)?;
        }
        let conclusion = if let Some(proof) = final_proof {
            proof.check(self, answer, &mut left)?;
            if !emit {
                return Ok(String::new());
            }
            steps += &self.local_identity(proof, value)?;
            let target = self.target.as_ref().ok_or(INVALID)?.0.lean();
            format!("{target} = ({value} : K)")
        } else {
            self.task = goal;
            self.check_bound(answer, &mut left)?;
            if !emit {
                return Ok(String::new());
            }
            let (diff, end) = self.bound_steps(answer, left)?;
            steps += &end;
            format!("0 ≤ {diff}")
        };
        self.guards.truncate(guards);
        self.rows.truncate(base);
        self.original.truncate(base);
        let (params, claim, intro) = self.bound_context();
        let claim = format!("{claim} → {conclusion}");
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
        let qs = p.questions(&[], &mut 1000).unwrap();
        assert_eq!(qs.len(), 5);
        assert!(qs.iter().all(|(q, _, _)| q.variables() & 4 == 0));
        assert!(qs
            .iter()
            .any(|q| form(q) == vec![(vec![0, 1, 0], "1".into()), (vec![1, 0, 0], "1".into())]));
        assert!(p.questions(&[], &mut 0).is_err());
    }
}
