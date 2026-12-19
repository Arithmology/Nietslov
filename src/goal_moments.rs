//! A full set of power sums fixes the multiset. Evaluate a separable
//! observation on its support, without forming a common denominator.
use super::{projection, Answer, Expr, Goal, Observation, Problem, Result, INVALID, Q};
use crate::{goal::roots, linear, questions, Int};
use num_traits::{One, Zero};

fn power_sums(p: &Problem) -> Option<Vec<Q>> {
    let n = p.vars.len();
    let mut powers = vec![None; n + 1];
    powers[0] = Some(Q::from_integer(n.into()));
    for (row, _) in &p.rows {
        let mut constant = Int::zero();
        let mut linear = None;
        let mut count = 0;
        for (m, c) in row {
            let k = m.iter().sum::<usize>();
            if k == 0 {
                constant = c.clone();
                continue;
            }
            if k > n || !m.contains(&k) || linear.is_some_and(|prev| prev != (k, c)) {
                return None;
            }
            count += 1;
            linear = Some((k, c));
        }
        let (k, c) = linear?;
        if count != n {
            return None;
        }
        powers[k] = Some(Q::new(-constant, c.clone()));
    }
    powers.into_iter().collect()
}

// Newton identities give the monic annihilator, highest degree first.
fn annihilator(s: &[Q]) -> Vec<Q> {
    let mut coeff = vec![Q::one()];
    for k in 1..s.len() {
        let t: Q = (1..=k).map(|j| &coeff[k - j] * &s[j]).sum();
        coeff.push(-t / Int::from(k));
    }
    coeff
}

pub(super) fn reduce(
    observation: Observation,
    left: &mut usize,
    claim: Option<&Answer>,
    emit: bool,
) -> Result<(Answer, String)> {
    let Observation {
        problem: p,
        task,
        target,
        ..
    } = observation;
    let n = p.vars.len();
    if task != Goal::Determine
        || p.finite.is_some()
        || !(2..=4).contains(&n)
        || p.rows.len() != n
        || !target.valid_observation()
    {
        return Err(INVALID.into());
    }
    let f = target.separable_sum(n).ok_or(INVALID)?;
    let sums = power_sums(&p).ok_or(INVALID)?;
    *left = left.checked_sub(n * n).ok_or("budget exhausted")?;
    let coeff = annihilator(&sums);
    let mut point = vec![];
    if let Some(claim) = claim {
        let Answer::Determined { example, .. } = claim else {
            return Err(INVALID.into());
        };
        for name in &p.vars {
            point.push(projection::number(example.get(name).ok_or(INVALID)?)?)
        }
    } else {
        let mut poly = projection::primitive(&coeff.iter().rev().cloned().collect::<Vec<_>>());
        for root in roots::candidates(&poly, left, &mut None)? {
            let factor = [-root.numer(), root.denom().clone()];
            while poly.len() > 1 {
                let Some(next) = questions::divide(&poly, &factor) else {
                    break;
                };
                point.push(root.clone());
                poly = next;
            }
        }
    }
    // A witness for all n sums also proves that the annihilator splits
    // completely, including repeated values. Evaluate every divisor.
    if point.len() != n || !p.satisfies(&point) {
        return Err(INVALID.into());
    }
    let value = target.evaluate(
        &(0..n)
            .map(Expr::Variable)
            .zip(point.iter().cloned())
            .collect::<Vec<_>>(),
    )?;
    let example = p
        .vars
        .iter()
        .cloned()
        .zip(point.iter().map(ToString::to_string))
        .collect();
    let proof = if emit {
        export(&p, &target, &f, &sums, &coeff, &point, &value)?
    } else {
        String::new()
    };
    Ok((
        Answer::Determined {
            value: value.to_string(),
            example,
        },
        proof,
    ))
}

fn export(
    p: &Problem,
    target: &Expr,
    f: &Expr,
    sums: &[Q],
    coeff: &[Q],
    point: &[Q],
    value: &Q,
) -> Result<String> {
    let n = point.len();
    let vars = (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
    let names = vars.join(" ");
    let facts = p
        .original
        .iter()
        .map(|e| format!("{}=0", e.lean()))
        .collect::<Vec<_>>()
        .join(" ∧ ");
    let mut guards = vec![];
    super::scalar_guards(target, &mut guards);
    guards.push(format!("{}=({value}:K)", target.lean()));
    let claim = format!(
        "(∃ {names} : K, {facts}) ∧ (∀ {names} : K, ({facts}) → {})",
        guards.join(" ∧ ").replace("Rat", "K")
    );
    let witness = point
        .iter()
        .map(|q| format!("({q}:K)"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut proof =
        format!("by\n  constructor\n  · refine ⟨{witness},?_⟩\n    grind\n  · intro {names} h\n");
    let mut s = vec![];
    let mut a = vec![];
    let mut rules = vec![];
    for k in 0..=n {
        s.push(format!(
            "({})",
            vars.iter()
                .map(|v| format!("{v}^{k}"))
                .collect::<Vec<_>>()
                .join("+")
        ));
        let terms = (1usize..1 << n)
            .filter(|m| m.count_ones() == k as u32)
            .map(|m| {
                (0..n)
                    .filter(|&j| m >> j & 1 == 1)
                    .map(|i| vars[i].as_str())
                    .collect::<Vec<_>>()
                    .join("*")
            })
            .collect::<Vec<_>>();
        let sign = if k % 2 == 1 { "-" } else { "" };
        a.push(if k == 0 {
            "(1:K)".into()
        } else {
            format!("({sign}({}))", terms.join("+"))
        });
        if k == 0 {
            continue;
        }
        proof += &format!("    have s{k} : {}=({}:K) := by grind\n", s[k], sums[k]);
        rules.push(format!("s{k}"));
        let rhs = (1..=k)
            .map(|j| format!("{}*{}", a[k - j], s[j]))
            .collect::<Vec<_>>()
            .join("+");
        proof+=&format!("    have a{k} : {}=({}:K) := by\n      have eq : {k}*{}+({rhs})=0 := by grind (ringSteps := 500000)\n      rw [{}] at eq\n      grind\n",a[k],coeff[k],a[k],rules.join(","));
        rules.push(format!("a{k}"));
    }
    let poly = point
        .iter()
        .map(|q| format!("(t-({q}:K))"))
        .collect::<Vec<_>>()
        .join("*");
    let lhs = vars
        .iter()
        .map(|v| format!("(t-{v})"))
        .collect::<Vec<_>>()
        .join("*");
    let expanded = (0..=n)
        .map(|k| format!("{}*t^{}", a[k], n - k))
        .collect::<Vec<_>>()
        .join("+");
    let replace = (1..=n)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(",");
    proof+=&format!("    have split : ∀ t : K, {lhs}={poly} := by\n      intro t\n      have eq : {lhs}={expanded} := by grind\n      rw [{replace}] at eq\n      grind\n");
    // Interpolate on distinct roots. The original sums now suffice for
    // the final equation without a case split over all n! permutations.
    let mut support = point.to_vec();
    support.sort();
    support.dedup();
    let m = support.len();
    let vs = (0..m)
        .map(|k| support.iter().map(|x| x.pow(k as i32)).collect())
        .collect::<Vec<_>>();
    let ys = support
        .iter()
        .map(|q| f.evaluate(&[(Expr::Variable(0), q.clone())]))
        .collect::<Result<Vec<_>>>()?;
    let interp = linear::factor(&vs, &[ys])?
        .queries
        .remove(0)
        .ok_or(INVALID)?;
    let mut per = vec![];
    super::scalar_guards(f, &mut per);
    let terms = interp
        .iter()
        .enumerate()
        .map(|(k, q)| format!("({q}:K)*t^{k}"))
        .collect::<Vec<_>>()
        .join("+");
    per.push(format!("{}={terms}", f.lean()));
    let cases = support
        .iter()
        .map(|q| format!("t=({q}:K)"))
        .collect::<Vec<_>>()
        .join(" ∨ ");
    let names = vec!["ht"; m].join(" | ");
    proof+=&format!("    have eval : ∀ t : K, {poly}=0 → {} := by\n      intro t he\n      have cases : {cases} := by grind\n      rcases cases with {names} <;> subst t <;> grind\n",per.join(" ∧ ").replace("Rat","K").replace("v0","t"));
    for (i, v) in vars.iter().enumerate() {
        proof += &format!("    have e{i} := eval {v} (by rw [←split]; grind)\n");
    }
    proof += "    grind (ringSteps := 500000)";
    Ok(format!(
        "{}{}\n#print axioms certified\n",
        projection::HEADER,
        p.theorem(
            " {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]",
            &claim,
            &proof
        )
    ))
}
