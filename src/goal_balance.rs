//! Balance three positive monomials. Solve the exponent equations for a
//! common square-root scale, then check every factor at the proposed point.
use super::{charge, linear, projection, Answer, Goal, Int, Problem, Result, Test, Q};
use crate::goal::{rational_root, BoundIdentity};
use num_traits::{One, Signed, ToPrimitive, Zero};

pub(super) struct Balance {
    factors: Vec<(Vec<usize>, Q)>,
    mean: Q,
    scale: Q,
    value: Q,
    rad: Q,
    point: Vec<Q>,
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Balance>> {
    if p.rows.len() != 1 || p.vars.len() != 3 {
        return Ok(None);
    }
    charge(left, 27 + p.guards.len() + p.rows[0].0.len())?;
    Ok(balance(p))
}

fn balance(p: &Problem) -> Option<Balance> {
    let mut positive = [false; 3];
    for g in &p.guards {
        let [(m, c)] = g.terms.as_slice() else {
            return None;
        };
        if !matches!(g.test, Test::Nonnegative | Test::Positive)
            || m.iter().sum::<usize>() != 1
            || !c.is_positive()
        {
            return None;
        }
        positive[m.iter().position(|&e| e == 1)?] = true;
    }
    if positive.contains(&false) {
        return None;
    }
    let row = &p.rows[0].0;
    let total = -row.iter().find(|(m, _)| m == &[0; 3])?.1.clone();
    let mean = Q::new(total.abs(), 3.into());
    let mut product = [0; 3];
    let mut factors = vec![];
    let mut exponents = vec![];
    for (m, c) in row {
        if m == &[0; 3] {
            continue;
        }
        if c.signum() != total.signum() || m.iter().sum::<usize>() > 2 {
            return None;
        }
        let mut ids = vec![];
        for (i, &e) in m.iter().enumerate() {
            product[i] += e;
            ids.extend(std::iter::repeat_n(i, e));
        }
        factors.push((ids, Q::from_integer(c.abs())));
        exponents.push(m.iter().map(|&e| Q::from_integer(e.into())).collect());
    }
    if factors.len() != 3 {
        return None;
    }
    let (_, target, den) = p.target.as_ref()?;
    let mut value = Q::zero();
    let mut scale = Q::zero();
    for (m, c) in target {
        let q = Q::new(c.clone(), den.clone());
        if m == &[0; 3] {
            value = q
        } else if m == &product {
            scale = q / factors.iter().map(|(_, a)| a).product::<Q>()
        } else {
            return None;
        }
    }
    if scale.is_zero() || scale.is_positive() != (p.task == Goal::Maximum) {
        return None;
    }
    value += &scale * mean.pow(3);
    let axes: Vec<_> = (0..3)
        .map(|i| {
            (0..3)
                .map(|j| if i == j { Q::one() } else { Q::zero() })
                .collect()
        })
        .collect();
    let f = linear::factor(&exponents, &axes).ok()?;
    let mut squares = vec![];
    for query in f.queries {
        let mut square = Q::one();
        for (w, (_, a)) in query?.iter().zip(&factors) {
            let power = w * Int::from(2);
            if !power.is_integer() {
                return None;
            }
            square *= (&mean / a).pow(power.to_integer().to_i32()?);
        }
        squares.push(square);
    }
    let rad = squares
        .iter()
        .find(|s| rational_root(s).is_none())
        .cloned()
        .unwrap_or_else(Q::one);
    let point = squares
        .iter()
        .map(|s| rational_root(&(s / &rad)))
        .collect::<Option<Vec<_>>>()?;
    for (ids, a) in &factors {
        let mut actual = a * ids.iter().map(|&i| &point[i]).product::<Q>();
        if ids.len() == 2 {
            actual *= &rad;
        } else if !rad.is_one() {
            return None;
        }
        if actual != mean {
            return None;
        }
    }
    Some(Balance {
        factors,
        mean,
        scale: scale.abs(),
        value,
        point,
        rad,
    })
}

impl Balance {
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        Answer::Extremum {
            value: self.value.to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::BalancedProduct),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(self.point.iter().map(|x| {
                    if self.rad.is_one() {
                        x.to_string()
                    } else {
                        format!("{x}*sqrt({})", self.rad)
                    }
                }))
                .collect(),
        }
    }
    pub(super) fn proof(&self, p: &Problem) -> String {
        let Self {
            mean: r,
            scale,
            value,
            point,
            rad,
            ..
        } = self;
        let given = format!("{} ∧ {}=0", p.order_claim(), p.original[0].lean());
        let target = p.target.as_ref().unwrap().0.lean();
        let delta = if p.task == Goal::Minimum {
            format!("{target}-({value}:K)")
        } else {
            format!("({value}:K)-{target}")
        };
        let claim=format!("(∃ v0 v1 v2 : K, {given} ∧ {target}=({value}:K)) ∧ (∀ v0 v1 v2 : K, ({given}) → 0 ≤ {delta})");
        let mut pos = String::new();
        let mut terms = vec![];
        for (i, (ids, c)) in self.factors.iter().enumerate() {
            let mut s = format!("({c}:K)");
            for &j in ids {
                s += &format!("*v{j}");
            }
            if let [j, k] = ids.as_slice() {
                pos+=&format!("    have hp{i} : 0 ≤ v{j}*v{k} := Lean.Grind.OrderedRing.mul_nonneg (by grind) (by grind)\n");
            }
            pos += &format!("    have hn{i} : 0 ≤ {s} := by grind\n");
            terms.push(format!("({s})"));
        }
        let (a, b, c) = (&terms[0], &terms[1], &terms[2]);
        let (field, setup, suffix) = if rad.is_one() {
            (projection::ORDERED, String::new(), "")
        } else {
            (
                projection::FIELD,
                format!(
                    "have root : ∃ z : K, 0 < z ∧ z^2=({rad}:K) := by
      obtain ⟨u,hu⟩ := squares ({rad}:K) (by grind)
      by_cases h : 0 < u
      · exact ⟨u,h,hu⟩
      · exact ⟨-u,by grind,by grind⟩
    obtain ⟨z,hz,hs⟩ := root\n    "
                ),
                "*z",
            )
        };
        let xs = point
            .iter()
            .map(|q| format!("({q}:K){suffix}"))
            .collect::<Vec<_>>()
            .join(",");
        let proof=format!("by
  constructor
  · {setup}refine ⟨{xs},?_⟩
    grind (ringSteps := 500000)
  · intro v0 v1 v2 h
{pos}    have sum : {a}+{b}+{c}=3*({r}:K) := by grind
    have left := Lean.Grind.OrderedRing.mul_nonneg (a:=({a}-({r}:K))^2) (b:=4*({r}:K)-{a}) Lean.Grind.OrderedRing.sq_nonneg (by grind)
    have right := Lean.Grind.OrderedRing.mul_nonneg hn0 (Lean.Grind.OrderedRing.sq_nonneg (a:={b}-{c}))
    have idn : 4*({delta})=({scale}:K)*(({a}-({r}:K))^2*(4*({r}:K)-{a})+{a}*({b}-{c})^2+{a}*(3*({r}:K)-({a}+{b}+{c}))*(3*({r}:K)-{a}+{b}+{c})) := by grind (ringSteps := 500000)
    rw [sum] at idn
    grind");
        let theorem = p.theorem(field, &claim, &proof);
        format!("{}{theorem}\n#print axioms certified\n", projection::HEADER)
    }
}
