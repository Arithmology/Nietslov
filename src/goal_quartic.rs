//! Split a quartic in the squared coordinate without guessing radical
//! values. Replay needs only the two exact factors and their sign tests.
use super::{Answer, Int, Problem, Result, Q};
use crate::goal::projection::{number, primitive};
use num_traits::{Signed, Zero};

const BAD: &str = "invalid quadratic pair";

pub(super) fn split(
    p: &Problem,
    center: &Q,
    h: &[Int],
    left: &mut usize,
) -> Result<Option<Answer>> {
    // (y²+u y+v)(y²+w y+z). The resolvent has v+z as a root.
    let coeff = |i: usize| Q::new(h[i].clone(), h[4].clone());
    let (a, b, c, d) = (coeff(3), coeff(2), coeff(1), coeff(0));
    let four = Int::from(4);
    let resolvent = primitive(&[
        (&b * &four - &a * &a) * &d - &c * &c,
        &a * &c - &d * &four,
        -&b,
        Q::from_integer(1.into()),
    ]);
    for s in super::candidates(&resolvent, left, &mut None)? {
        let half = |q: Q| q / Int::from(2);
        let q = &s * &s - &d * &four;
        if !q.is_positive() {
            continue;
        }
        let Some(delta) = crate::goal::rational_root(&q) else {
            continue;
        };
        let v = half(&s - &delta);
        let z = half(&s + &delta);
        let u = (&c - &a * &v) / delta;
        let w = &a - &u;
        let pair = |u: Q, v: Q| {
            let a = half(-u);
            (a.to_string(), (&a * &a - v).to_string())
        };
        let pairs = vec![pair(u, v), pair(w, z)];
        let center = center.to_string();
        if product(p, &center, &pairs).is_ok() {
            return Ok(Some(Answer::RadicalPairs {
                variable: p.vars[0].clone(),
                center,
                pairs,
            }));
        }
    }
    Ok(None)
}

pub(super) fn product(p: &Problem, center: &str, pairs: &[(String, String)]) -> Result<()> {
    let c = number(center)?;
    let f = p.coefficients()?;
    if f.len() != 9 || pairs.len() != 2 {
        return Err(BAD.into());
    }
    let mut product = vec![f[8].clone()];
    for (a, d) in pairs {
        let a = number(a)?;
        let d = number(d)?;
        if !a.is_positive() || !d.is_positive() || &a * &a <= d {
            return Err(BAD.into());
        }
        let t = [&c * &c - a, -&c - &c, Q::from_integer(1.into())];
        let mut next = vec![Q::zero(); product.len() + 4];
        for (i, u) in product.iter().enumerate() {
            next[i] -= u * &d;
            for (j, v) in t.iter().enumerate() {
                for (k, w) in t.iter().enumerate() {
                    next[i + j + k] += u * v * w
                }
            }
        }
        product = next;
    }
    if f != product {
        return Err(BAD.into());
    }
    Ok(())
}

pub(super) fn proof(
    p: &Problem,
    center: &str,
    pairs: &[(String, String)],
) -> Result<(String, String)> {
    let mut setup = String::from(
        "by
  have between : ∀ s a : K, 0 < a → s^2 < a^2 → 0 ≤ a+s ∧ 0 ≤ a-s := by
    intro s a ha h
    by_cases h1 : 0 ≤ a+s
    · by_cases h2 : 0 ≤ a-s
      · exact ⟨h1,h2⟩
      · have := Lean.Grind.OrderedRing.mul_nonneg (a:=s-a) (b:=s+a) (by grind) (by grind)
        grind
    · have := Lean.Grind.OrderedRing.mul_nonneg (a := -s-a) (b := -s+a) (by grind) (by grind)
      grind
  have inv : ∀ x a s u v : K, u^2=a+s → v^2=a-s →
    ((x^2-a)^2-s^2=0 ↔ (x=u ∨ x= -u ∨ x=v ∨ x= -v)) := by
    intro x a s u v hu hv
    have splitSq : ∀ r t : K, r^2=t^2 ↔ (r=t ∨ r= -t) := by grind
    rw [Lean.Grind.AddCommGroup.sub_eq_zero_iff, splitSq]
    have pos : x^2-a=s ↔ x^2=u^2 := by rw [hu]; grind
    have neg : x^2-a= -s ↔ x^2=v^2 := by rw [hv]; grind
    rw [pos, neg, splitSq, splitSq]
    exact or_assoc
",
    );
    let mut binders = vec![];
    let mut facts = vec![];
    let mut evidence = vec![];
    let mut choices = vec![];
    let mut steps = String::new();
    let x = format!("(v0-({center}:K))");
    let mut factors = vec![];
    for (i, (a, d)) in pairs.iter().enumerate() {
        setup += &format!(
            "  obtain ⟨s{i}, hs{i}⟩ := squares ({d}:K) (by grind)
  have b{i} := between s{i} ({a}:K) (by grind) (by grind)
  obtain ⟨u{i}, hu{i}⟩ := squares (({a}:K)+s{i}) b{i}.1
  obtain ⟨w{i}, hw{i}⟩ := squares (({a}:K)-s{i}) b{i}.2\n"
        );
        binders.push(format!("s{i} u{i} w{i}"));
        facts.push(format!(
            "s{i}^2=({d}:K) ∧ u{i}^2=({a}:K)+s{i} ∧ w{i}^2=({a}:K)-s{i}"
        ));
        evidence.push(format!("hs{i},hu{i},hw{i}"));
        let factor = format!("(({x}^2-({a}:K))^2-({d}:K))");
        let choices_i = format!("({x}=u{i} ∨ {x}= -u{i} ∨ {x}=w{i} ∨ {x}= -w{i})");
        steps += &format!(
            "  have eq{i} : {factor}=0 ↔ {choices_i} := by
    have root := inv {x} ({a}:K) s{i} u{i} w{i} hu{i} hw{i}
    rw [hs{i}] at root
    exact root\n"
        );
        choices.push(choices_i);
        factors.push(factor);
    }
    let expr = p.original[0].lean();
    let claim = format!(
        "∃ {} : K, {} ∧ ∀ v0 : K, {expr}=0 ↔ ({})",
        binders.join(" "),
        facts.join(" ∧ "),
        choices.join(" ∨ ")
    );
    setup+=&format!("  refine ⟨{}, {}, ?_⟩\n  intro v0\n{steps}  rw [← eq0, ← eq1]\n  clear eq0 eq1 hs0 hs1 hu0 hu1 hw0 hw1 b0 b1 inv between\n  have ident : {expr} = ({}:K)*{} := by grind (ringSteps := 500000)\n  rw [ident]\n  grind",binders.join(" ").replace(' ',", "),evidence.join(", "),p.coefficients()?[8],factors.join("*"));
    Ok((claim, setup))
}
