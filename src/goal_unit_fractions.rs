//! Recognize symmetric reciprocal sums. The three-term case has a Lean proof.
//! With a ≤ b ≤ c the first two denominators have sharp finite bounds
//! and the final one is forced. Count the distinct orders of each triple.
use super::{Answer, Expr, Goal, Problem, Result};
use num_traits::{One, Signed, ToPrimitive};

pub(super) fn parameters(p: &Problem) -> Option<(u128, u128)> {
    if p.task != Goal::Count || p.positive_rows.is_none() || p.vars.len() < 3 {
        return None;
    }
    let [Expr::Apply('-', a, b)] = p.original.as_slice() else {
        return None;
    };
    let (sum, q) = if let Some(q) = b.constant() {
        (a, q)
    } else {
        (b, a.constant()?)
    };
    let Expr::Apply('/', one, x) = sum.separable_sum(p.vars.len())? else {
        return None;
    };
    if !q.is_positive() || !one.constant()?.is_one() || *x != Expr::Variable(0) {
        return None;
    }
    Some((q.numer().to_u32()?.into(), q.denom().to_u32()?.into()))
}

pub(super) fn count(m: u128, n: u128, left: &mut usize) -> Result<Answer> {
    // Charge for both ranges before entering them. The 32-bit fraction
    // and the work limit keep all products within u128.
    let mut reserve = |size: u128| -> Result<()> {
        if size > *left as u128 {
            return Err("budget exhausted".into());
        }
        *left -= size as usize;
        Ok(())
    };
    let mut total = 0;
    reserve(3 * n / m + 1)?;
    for a in n / m + 1..=3 * n / m {
        let r = m * a - n;
        let s = n * a;
        reserve(2 * s / r + 1)?;
        for b in a.max(s / r + 1)..=2 * s / r {
            let d = r * b - s;
            if s * b % d != 0 {
                continue;
            }
            let c = s * b / d;
            total += if a == c {
                1
            } else if a == b || b == c {
                3
            } else {
                6
            };
        }
    }
    Ok(Answer::Count {
        count: total.to_string(),
    })
}

pub(super) fn proof(p: &Problem, m: u128, n: u128, count: &str) -> String {
    let expr = p.original[0].lean_over("Rat");
    let claim=format!("(∀ v0 v1 v2 : Nat, (v0,v1,v2) ∈ triples {m} {n} ↔ 0<v0 ∧ 0<v1 ∧ 0<v2 ∧ {expr}=0) ∧ (triples {m} {n}).Nodup ∧ (triples {m} {n}).length={count}");
    let proof = format!(
        "by
  refine ⟨?_,by decide +kernel,by decide +kernel⟩
  intro a b c
  rw [complete (by decide) (by decide)]
  unfold accepts
  have cast : {m}*a*b*c={n}*(a*b+a*c+b*c) ↔ ({m}:Rat)*a*b*c={n}*(a*b+a*c+b*c) := by
    rw [← Rat.natCast_inj]
    simp
  rw [cast]
  apply and_congr_right; intro ha
  apply and_congr_right; intro hb
  apply and_congr_right; intro hc
  have ca : (a:Rat) ≠ 0 := by simp; omega
  have cb : (b:Rat) ≠ 0 := by simp; omega
  have cc : (c:Rat) ≠ 0 := by simp; omega
  grind"
    );
    format!(
        "{}\n{}\n#print axioms certified\n",
        include_str!("../lean/UnitFractions.lean"),
        p.theorem("", &claim, &proof)
    )
}
