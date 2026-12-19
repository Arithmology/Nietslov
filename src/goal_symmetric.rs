//! Triangular reduction in elementary symmetric polynomials. If only the
//! product varies, a quadratic in that product can have an interior optimum.
use super::{charge, curved, projection, Answer, Goal, Int, Problem, Result, Test, Q};
use crate::goal::BoundIdentity;
use num_traits::{Signed, Zero};
use std::collections::BTreeMap;

pub(super) struct Vertex {
    expansion: Vec<([usize; 3], Q)>,
    sum: Q,
    pairs: Q,
    product: Q,
    height: Q,
    curvature: Q,
    center: Q,
    square: Q,
}

pub(super) fn vertex(p: &Problem, left: &mut usize) -> Result<Option<Vertex>> {
    if p.vars.len() != 3 || p.rows.len() != 2 {
        return Ok(None);
    }
    let get = |k| p.rows.iter().find_map(|(r, _)| curved::symmetric(r, k));
    let (Some(sum), Some(pairs), Some((_, terms, den))) = (get(1), get(2), &p.target) else {
        return Ok(None);
    };
    let mut residual = BTreeMap::new();
    for (m, c) in terms {
        if m.iter().sum::<usize>() > 6 {
            return Ok(None);
        }
        residual.insert([m[0], m[1], m[2]], Q::new(c.clone(), den.clone()));
    }
    let mut expansion = vec![];
    let mut coeff = [Q::zero(), Q::zero(), Q::zero()];
    // Leading monomial of e₁^i e₂^j e₃^k is x^(i+j+k) y^(j+k) z^k.
    while let Some((&[a, b, c], q)) = residual.last_key_value() {
        if a < b || b < c {
            return Ok(None);
        }
        let q = q.clone();
        let (i, j) = (a - b, b - c);
        expansion.push(([i, j, c], q.clone()));
        coeff[c] += &q * sum.pow(i as i32) * pairs.pow(j as i32);
        let mut part = BTreeMap::from([([c; 3], q)]);
        for step in 0..i + j {
            let mut next = BTreeMap::new();
            charge(left, 3 * part.len())?;
            for (m, v) in part {
                for axis in 0..3 {
                    let mut r = m;
                    for (k, t) in r.iter_mut().enumerate() {
                        if (step < i) == (k == axis) {
                            *t += 1
                        }
                    }
                    *next.entry(r).or_insert_with(Q::zero) += &v;
                }
            }
            part = next;
        }
        for (m, v) in part {
            let x = residual.entry(m).or_insert_with(Q::zero);
            *x -= v;
            if x.is_zero() {
                residual.remove(&m);
            }
        }
    }
    let [a, b, c] = coeff;
    if c.is_zero() || c.is_positive() != (p.task == Goal::Minimum) {
        return Ok(None);
    }
    let product = -b / (&c * Int::from(2));
    let height = a - &c * &product * &product;
    // The centered section has coordinates r, r+s, r-s. It is an
    // attainment proof only when its product equals the vertex exactly.
    let center = &sum / Int::from(3);
    let square = &center * &sum - &pairs;
    if square.is_negative() || &center * (&center * &center - &square) != product {
        return Ok(None);
    }
    if !p.guards.is_empty()
        && (!center.is_positive()
            || &center * &center <= square
            || p.guards.iter().any(|g| {
                !matches!(g.test, Test::Nonnegative | Test::Positive)
                    || g.terms.len() != 1
                    || g.terms[0].0.iter().sum::<usize>() != 1
                    || !g.terms[0].1.is_positive()
                    || !g.den.is_positive()
            }))
    {
        return Ok(None);
    }
    Ok(Some(Vertex {
        expansion,
        sum,
        pairs,
        product,
        height,
        curvature: c.abs(),
        center,
        square,
    }))
}

impl Vertex {
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        let r = &self.center;
        let d = &self.square;
        Answer::Extremum {
            value: self.height.to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::SymmetricVertex),
            example: p
                .vars
                .iter()
                .cloned()
                .zip([
                    r.to_string(),
                    format!("{r}+sqrt({d})"),
                    format!("{r}-sqrt({d})"),
                ])
                .collect(),
        }
    }
    pub(super) fn proof(&self, p: &Problem) -> String {
        let Self {
            expansion,
            sum,
            pairs,
            product,
            height,
            curvature,
            center: r,
            square: d,
        } = self;
        let t = p.target.as_ref().unwrap().0.lean();
        let s = "(v0+v1+v2)";
        let b = "(v0*v1+v1*v2+v2*v0)";
        let u = "(v0*v1*v2)";
        let mut poly = "(0:K)".to_owned();
        for (powers, q) in expansion {
            poly += &format!("+({q}:K)");
            for (e, k) in [s, b, u].iter().zip(powers) {
                if *k != 0 {
                    poly += &format!("*{e}^{k}")
                }
            }
        }
        let given = format!(
            "{} ∧ {}=0 ∧ {}=0",
            p.order_claim(),
            p.original[0].lean(),
            p.original[1].lean()
        );
        let delta = if p.task == Goal::Minimum {
            format!("{t}-({height}:K)")
        } else {
            format!("({height}:K)-{t}")
        };
        let claim=format!("(∃ v0 v1 v2 : K, {given} ∧ {t}=({height}:K)) ∧ (∀ v0 v1 v2 : K, ({given}) → 0 ≤ {delta})");
        let mut pos = String::new();
        if !p.guards.is_empty() {
            for x in ["z", "(-z)"] {
                pos+=&format!("    have : 0 < ({r}:K)+{x} := by
      by_cases h : 0 < ({r}:K)+{x}
      · exact h
      · have := Lean.Grind.OrderedRing.mul_nonneg (a:= -{x}-({r}:K)) (b:= -{x}+({r}:K)) (by grind) (by grind)
        grind\n");
            }
        }
        let proof = format!(
            "by
  constructor
  · obtain ⟨z,hz⟩ := squares ({d}:K) (by grind)
{pos}    refine ⟨({r}:K),({r}:K)+z,({r}:K)-z,?_⟩
    grind (ringSteps := 500000)
  · intro v0 v1 v2 h
    have hs : {s}=({sum}:K) := by grind
    have hp : {b}=({pairs}:K) := by grind
    have expansion : {t}={poly} := by grind (ringSteps := 500000)
    try rw [hs] at expansion
    try rw [hp] at expansion
    have idn : {delta}=({curvature}:K)*({u}-({product}:K))^2 := by rw [expansion]; grind
    rw [idn]
    exact Lean.Grind.OrderedRing.mul_nonneg (by grind) Lean.Grind.OrderedRing.sq_nonneg"
        );
        let theorem = p.theorem(projection::FIELD, &claim, &proof);
        format!("{}{theorem}\n#print axioms certified\n", projection::HEADER)
    }
}
