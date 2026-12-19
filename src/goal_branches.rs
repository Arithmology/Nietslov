//! Preserve both inverse branches. Coefficients determine the decomposition,
//! and recomposition checks it against the original polynomial.
use super::{Answer, Goal, Int, Problem, Result, EXHAUSTED, Q};
use crate::goal::projection::{number, HEADER};
use num_traits::{One, Signed, Zero};

const BAD: &str = "unsupported real inverse branches";
use crate::goal::projection::FIELD;

pub(super) fn absolute(p: &Problem) -> bool {
    p.task == Goal::Solutions && p.original.len() == 1 && p.original[0].abs_pair().is_some()
}

pub(super) fn quadratics(p: &Problem, left: &mut usize) -> Result<Answer> {
    let mut branches = vec![];
    for (row, _) in &p.rows {
        *left = left.checked_sub(row.len() + 1).ok_or(EXHAUSTED)?;
        let mut coeff = [Q::zero(), Q::zero(), Q::zero()];
        for (m, c) in row {
            *coeff.get_mut(m[0]).ok_or(BAD)? = Q::from_integer(c.clone());
        }
        let [c, b, a] = coeff;
        if a.is_zero() {
            return Err(BAD.into());
        }
        let center = -b / (&a * Int::from(2));
        let square = &center * &center - c / a;
        if square.is_negative() {
            return Err(BAD.into());
        }
        branches.push((center.to_string(), square.to_string()));
    }
    Ok(Answer::QuadraticBranches {
        variable: p.vars[0].clone(),
        branches,
    })
}

// A monic polynomial P of degree 2m has at most one monic Q of degree m
// with P = Q² - d. The leading m coefficients determine Q top down.
pub(super) fn nested(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    let n = p.rows[0].0.last().unwrap().0[0];
    if n < 4 || !n.is_power_of_two() {
        return Ok(None);
    }
    let mut f = p.coefficients()?;
    let scale = f[n].clone();
    for x in &mut f {
        *x /= &scale
    }
    let mut offsets = vec![];
    while f.len() > 2 {
        let m = f.len() / 2;
        *left = left.checked_sub(m * m + 1).ok_or(EXHAUSTED)?;
        let mut q = vec![Q::one(); m + 1];
        for i in (0..m).rev() {
            let cross: Q = (i + 1..m).map(|j| &q[j] * &q[m + i - j]).sum();
            q[i] = (&f[m + i] - cross) / Int::from(2);
        }
        offsets.push((&q[0] * &q[0] - &f[0]).to_string());
        f = q;
    }
    let center = (-&f[0]).to_string();
    if product(p, &center, &offsets).is_err() {
        return Ok(None);
    }
    Ok(Some(Answer::NestedPreimages {
        variable: p.vars[0].clone(),
        center,
        offsets,
    }))
}

pub(super) fn product(p: &Problem, center: &str, offsets: &[String]) -> Result<()> {
    let source = p.coefficients()?;
    let degree = source.len() - 1;
    if degree < 4 || !degree.is_power_of_two() || offsets.len() != degree.trailing_zeros() as usize
    {
        return Err(BAD.into());
    }
    let mut f = vec![-number(center)?, Q::one()];
    let mut inner = None;
    for offset in offsets.iter().rev() {
        let d = number(offset)?;
        // |y| < d implies 0 < d+y < d² for d ≥ 2. Thus each step
        // has two real branches and preserves the next open interval.
        if d < Q::from_integer(2.into()) || inner.is_some_and(|x| d > x) {
            return Err(BAD.into());
        }
        let mut g = vec![Q::zero(); 2 * f.len() - 1];
        for (i, u) in f.iter().enumerate() {
            for (j, v) in f.iter().enumerate() {
                g[i + j] += u * v
            }
        }
        g[0] -= &d;
        inner = Some(d);
        f = g;
    }
    let scale = source.last().unwrap();
    if f.iter().zip(&source).all(|(x, y)| x * scale == *y) {
        Ok(())
    } else {
        Err(BAD.into())
    }
}

pub(in crate::goal) fn proof(p: &Problem, a: &Answer) -> Result<String> {
    let (claim, proof) = match a {
        Answer::QuadraticBranches { branches, .. } => {
            let (a, b) = p.original[0].abs_pair().ok_or(BAD)?;
            let (x, y) = (a.lean(), b.lean());
            let [(c, d), (e, f)] = branches.as_slice() else {
                return Err(BAD.into());
            };
            let claim=format!("∃ r s : K, r^2=({d}:K) ∧ s^2=({f}:K) ∧ ∀ v0 : K, ((if {x}<0 then -{x} else {x}) = (if {y}<0 then -{y} else {y})) ↔ ((v0=({c}:K)+r ∨ v0=({c}:K)-r) ∨ (v0=({e}:K)+s ∨ v0=({e}:K)-s))");
            let proof=format!("by
  obtain ⟨r, hr⟩ := squares ({d}:K) (by grind)
  obtain ⟨s, hs⟩ := squares ({f}:K) (by grind)
  refine ⟨r, s, hr, hs, ?_⟩
  intro v0
  have splitAbs : ∀ a b : K, ((if a<0 then -a else a) = (if b<0 then -b else b)) ↔ (a=b ∨ a= -b) := by
    intro a b
    split <;> split <;> grind
  rw [splitAbs]
  have first : {x}={y} ↔ (v0=({c}:K)+r ∨ v0=({c}:K)-r) := by grind
  have second : {x}= -{y} ↔ (v0=({e}:K)+s ∨ v0=({e}:K)-s) := by grind
  exact or_congr first second");
            (claim, proof)
        }
        Answer::RadicalPairs { center, pairs, .. } => super::quartic::proof(p, center, pairs)?,
        Answer::NestedPreimages {
            center, offsets, ..
        } => nested_proof(p, center, offsets)?,
        _ => return Err(BAD.into()),
    };
    let theorem = p.theorem(FIELD, &claim, &proof);
    Ok(format!(
        "{HEADER}open scoped Classical\n{theorem}\n#print axioms certified\n"
    ))
}

fn nested_proof(p: &Problem, center: &str, offsets: &[String]) -> Result<(String, String)> {
    let mut proof = String::from(
        "by
  have inside : ∀ z d : K, 0 < d → z^2 < d^2 → -d < z ∧ z < d := by
    intro z d hd h
    by_cases hz : z < d
    · by_cases lo : -d < z
      · exact ⟨lo,hz⟩
      · have := Lean.Grind.OrderedRing.mul_nonneg (a := -z-d) (b := -z+d) (by grind) (by grind)
        grind
    · have := Lean.Grind.OrderedRing.mul_nonneg (a := z-d) (b := z+d) (by grind) (by grind)
      grind
  have inv : ∀ w y s d : K, s^2=d+y → (w^2-d=y ↔ (w=s ∨ w= -s)) := by grind
",
    );
    let mut layers = vec![format!("(v0-({center}:K))")];
    for d in offsets.iter().rev() {
        layers.push(format!("({}^2-({d}:K))", layers.last().unwrap()));
    }
    let mut binders = vec![];
    let mut facts = vec![];
    let mut witnesses = vec![];
    let mut values = vec!["(0:K)".to_string()];
    let mut steps = String::new();
    for (i, d) in offsets.iter().enumerate() {
        let mut next = vec![];
        let layer = &layers[offsets.len() - i - 1];
        for y in values {
            let j = binders.len();
            proof += &format!("  obtain ⟨s{j}, h{j}⟩ := squares (({d}:K)+{y}) (by grind)\n");
            if i + 1 < offsets.len() {
                proof += &format!("  have b{j} := inside s{j} ({d}:K) (by grind) (by grind)\n");
            }
            binders.push(format!("s{j}"));
            facts.push(format!("s{j}^2=({d}:K)+{y}"));
            witnesses.push(format!("h{j}"));
            steps += &format!("  rw [inv {layer} {y} s{j} ({d}:K) h{j}]\n");
            next.extend([format!("s{j}"), format!("(-s{j})")]);
        }
        values = next;
    }
    let e = p.original[0].lean();
    let scale = p.coefficients()?.pop().unwrap();
    let rhs = values
        .iter()
        .map(|x| format!("{}={x}", layers[0]))
        .collect::<Vec<_>>()
        .join(" ∨ ");
    let claim = format!(
        "∃ {} : K, {} ∧ ∀ v0 : K, {e}=0 ↔ ({rhs})",
        binders.join(" "),
        facts.join(" ∧ ")
    );
    proof+=&format!("  refine ⟨{}, {}, ?_⟩\n  intro v0\n  have start : {e}=0 ↔ {}=0 := by\n    have ident : {e}=({scale}:K)*{} := by grind (ringSteps := 500000)\n    rw [ident]\n    grind\n  rw [start]\n{steps}  grind",binders.join(", "),witnesses.join(", "),layers.last().unwrap(),layers.last().unwrap());
    Ok((claim, proof))
}
