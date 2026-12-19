//! Discover on an integer lattice. Certify only by exact polynomial division.
use super::{Answer, Goal, Problem};
use crate::{
    grid,
    questions::{divide, primitive, Poly},
    Int, Nat, Rational as Q, Result,
};
use num_traits::{One, Signed, ToPrimitive, Zero};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearFactor {
    pub linear: String,
    pub constant: String,
    pub multiplicity: usize,
}

#[derive(Debug, Serialize)]
pub struct RootSearch {
    pub scale: String,
    pub radius: String,
    pub states: usize,
    pub candidates: usize,
    pub remaining_degree: usize,
}

const LIMIT: usize = 12;
const EXHAUSTED: &str = "budget exhausted";

#[path = "goal_branches.rs"]
mod branches;
#[path = "goal_quartic.rs"]
mod quartic;
pub(super) use branches::proof as branch_proof;

pub(super) fn applies(p: &Problem) -> bool {
    branches::absolute(p)
        || matches!(p.task, Goal::Factor | Goal::Eigenvalues)
        || (p.task == Goal::Solutions
            && p.finite.is_none()
            && p.rows.len() == 1
            && p.vars.len() == 1
            && p.rows[0].0.last().is_some_and(|(m, _)| m[0] >= 2))
}

fn coefficients(p: &Problem) -> Result<Poly> {
    let terms = &p.rows[0].0;
    if p.vars.len() != 1 || terms.last().is_none_or(|(m, _)| m[0] == 0 || m[0] > LIMIT) {
        return Err("expected a univariate polynomial of degree 1 through 12".into());
    }
    let mut poly = vec![Int::zero(); terms.last().unwrap().0[0] + 1];
    for (m, c) in terms {
        poly[m[0]] = c.clone();
    }
    Ok(poly)
}

// Each distinct candidate must divide the input. Preserve the signed content
// and denominator, even though neither affects the zero set.
fn complete(
    p: &Problem,
    mut poly: Poly,
    candidates: Vec<Q>,
    left: &mut usize,
    degree: &mut usize,
) -> Result<Answer> {
    if candidates.windows(2).any(|w| w[0] >= w[1]) {
        return Err("unordered roots".into());
    }
    let mut roots = vec![];
    let mut factors = vec![];
    for root in candidates {
        let divisor = [-root.numer(), root.denom().clone()];
        let mut multiplicity = 0;
        while poly.len() > 1 {
            *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
            let Some(q) = divide(&poly, &divisor) else {
                break;
            };
            poly = q;
            *degree = poly.len() - 1;
            multiplicity += 1;
        }
        if multiplicity == 0 {
            return Err("invalid root".into());
        }
        match p.task {
            Goal::Factor => factors.push(LinearFactor {
                linear: divisor[1].to_string(),
                constant: divisor[0].to_string(),
                multiplicity,
            }),
            _ => roots.push((root.to_string(), multiplicity)),
        }
    }
    if poly.len() != 1 {
        return Err("unresolved factor".into());
    }
    let variable = p.vars[0].clone();
    Ok(if p.task == Goal::Factor {
        Answer::Factors {
            variable,
            scalar: Q::new(poly.remove(0), p.rows[0].1.clone()).to_string(),
            factors,
        }
    } else if p.task == Goal::Eigenvalues {
        Answer::Eigenvalues { roots }
    } else {
        Answer::Roots { variable, roots }
    })
}

pub(super) fn discover(
    p: &Problem,
    left: &mut usize,
    trace: &mut Option<RootSearch>,
) -> Result<Answer> {
    if *left == 0 {
        return Err(EXHAUSTED.into());
    }
    if branches::absolute(p) {
        return branches::quadratics(p, left);
    }
    let poly = coefficients(p)?;
    let candidates = candidates(&poly, left, trace)?;
    let t = trace.as_mut().unwrap();
    let answer = complete(p, poly, candidates, left, &mut t.remaining_degree);
    if p.task == Goal::Solutions && matches!(&answer, Err(e) if e == "unresolved factor") {
        let branches = match square_preimages(p, left) {
            Ok(None) => branches::nested(p, left)?,
            Err(e) if e == "unresolved factor" => branches::nested(p, left)?,
            result => result?,
        };
        if let Some(found) = branches {
            t.remaining_degree = 0;
            return Ok(found);
        }
    }
    answer
}

// A projected equation can also supply just one existence witness.
// Only a caller that checks the full factorization may claim exhaustiveness.
pub(super) fn candidates(
    poly: &Poly,
    left: &mut usize,
    trace: &mut Option<RootSearch>,
) -> Result<Vec<Q>> {
    if *left == 0 || !(2..=LIMIT + 1).contains(&poly.len()) {
        return Err(EXHAUSTED.into());
    }
    let mut base = primitive(poly.clone());
    // If a is the primitive leading coefficient, a*x is integral at
    // every rational root. Cauchy's bound gives |a*x| <= a + max |c_i|.
    let a = base.pop().unwrap();
    let radius = &a + base.iter().map(Signed::abs).max().unwrap();
    if radius.bits() > 64 {
        return Err("root lattice limit".into());
    }
    let x = json!([
        "*",
        ["-", "x0", radius.to_string()],
        Q::new(Int::one(), a.clone()).to_string()
    ]);
    let mut h = json!(a.to_string());
    for c in base.iter().rev() {
        h = json!(["+", ["*", h, x], c.to_string()]);
    }
    let score = json!(["-", 0, ["*", h, h]]);
    let index = grid::index(&[radius.magnitude() << 1], &score, None, Some(*left), false)?;
    let states = index.stats["states"];
    *left = left.checked_sub(states).ok_or(EXHAUSTED)?;
    let graph = index.graph.ok_or(EXHAUSTED)?;
    let n = graph
        .count()
        .to_usize()
        .filter(|&n| n < poly.len())
        .ok_or("invalid root count")?;
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    let mut candidates = Vec::with_capacity(n);
    for i in 0..n {
        let u = graph.point(&Nat::from(i))?.remove(0);
        candidates.push(Q::new(Int::from(u) - &radius, a.clone()));
    }
    candidates.sort_unstable();
    *trace = Some(RootSearch {
        scale: a.to_string(),
        radius: radius.to_string(),
        states,
        candidates: n,
        remaining_degree: poly.len() - 1,
    });
    Ok(candidates)
}

// No grid, candidate bound or search transcript is trusted on replay.
pub(super) fn verify(p: &Problem, answer: &Answer, mut left: usize) -> Result<bool> {
    if branches::absolute(p) {
        return Ok(&branches::quadratics(p, &mut left)? == answer);
    }
    Ok(verify_product(p, answer))
}

fn verify_product(p: &Problem, answer: &Answer) -> bool {
    if let Answer::RadicalPairs {
        variable,
        center,
        pairs,
    } = answer
    {
        return p.task == Goal::Solutions
            && variable == &p.vars[0]
            && quartic::product(p, center, pairs).is_ok();
    }
    if let Answer::NestedPreimages {
        variable,
        center,
        offsets,
    } = answer
    {
        return p.task == Goal::Solutions
            && variable == &p.vars[0]
            && branches::product(p, center, offsets).is_ok();
    }
    if let Answer::SquarePreimages {
        variable,
        center,
        squares,
    } = answer
    {
        return p.task == Goal::Solutions
            && *variable == p.vars[0]
            && square_product(p, center, squares).is_ok();
    }
    let small = |s: &str| (s.len() <= 64).then(|| s.parse::<Int>().ok()).flatten();
    let candidates: Option<Vec<Q>> = match answer {
        Answer::Roots { roots, .. } | Answer::Eigenvalues { roots } if roots.len() <= LIMIT => {
            roots
                .iter()
                .map(|(r, _)| {
                    if r.len() > 128 {
                        return None;
                    }
                    r.parse().ok()
                })
                .collect()
        }
        Answer::Factors { factors, .. } if factors.len() <= LIMIT => factors
            .iter()
            .map(|f| {
                let d = small(&f.linear)?;
                if !d.is_positive() {
                    return None;
                }
                Some(Q::new(-small(&f.constant)?, d))
            })
            .collect(),
        _ => None,
    };
    let (Ok(poly), Some(candidates)) = (coefficients(p), candidates) else {
        return false;
    };
    let mut left = 2 * LIMIT;
    let mut degree = poly.len() - 1;
    complete(p, poly, candidates, &mut left, &mut degree).as_ref() == Ok(answer)
}

// For P(x) = H((x-c)²) the two highest coefficients force c. Recover
// it even from expanded input, then test every odd coefficient exactly.
fn square_preimages(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    let mut a = p.coefficients()?;
    let n = a.len() - 1;
    if n % 2 != 0 {
        return Ok(None);
    }
    *left = left.checked_sub(n * (n + 1) / 2).ok_or(EXHAUSTED)?;
    let center = -&a[n - 1] / (&a[n] * Int::from(n));
    for i in (0..n).rev() {
        for j in i..n {
            let term = &center * &a[j + 1];
            a[j] += term;
        }
    }
    if a.iter().skip(1).step_by(2).any(|x| !x.is_zero()) {
        return Ok(None);
    }
    let h = super::projection::primitive(&a.into_iter().step_by(2).collect::<Vec<_>>());
    let xs = if h.len() == 2 {
        vec![Q::new(-&h[0], h[1].clone())]
    } else {
        candidates(&h, left, &mut None)?
    };
    if xs.iter().any(|x| !x.is_positive()) {
        return Ok(None);
    }
    if h.len() == 5 && xs.is_empty() {
        return quartic::split(p, &center, &h, left);
    }
    let mut remaining = n / 2;
    let Answer::Roots {
        variable,
        roots: squares,
    } = complete(p, h, xs, left, &mut remaining)?
    else {
        unreachable!()
    };
    let center = center.to_string();
    square_product(p, &center, &squares)?;
    Ok(Some(Answer::SquarePreimages {
        variable,
        center,
        squares,
    }))
}

// Replay by multiplying the claimed quadratic factors in the original
// coordinate. No centering, root search or numerical approximations.
fn square_product(p: &Problem, center: &str, squares: &[(String, usize)]) -> Result<()> {
    const BAD: &str = "invalid square factorization";
    let c = super::projection::number(center)?;
    let input = p.coefficients()?;
    let mut prod = vec![input.last().unwrap().clone()];
    let mut prev = Q::zero();
    if squares.is_empty() || squares.len() > LIMIT / 2 {
        return Err(BAD.into());
    }
    for (s, m) in squares {
        let d = super::projection::number(s)?;
        if d <= prev || *m == 0 || *m > (input.len() - prod.len()) / 2 {
            return Err(BAD.into());
        }
        let constant = &c * &c - &d;
        let linear = -&c - &c;
        for _ in 0..*m {
            let mut out = vec![Q::zero(); prod.len() + 2];
            for (i, v) in prod.into_iter().enumerate() {
                out[i] += &v * &constant;
                out[i + 1] += &v * &linear;
                out[i + 2] += v;
            }
            prod = out;
        }
        prev = d;
    }
    if prod != input {
        return Err(BAD.into());
    }
    Ok(())
}

pub(super) fn square_proof(
    p: &Problem,
    center: &str,
    squares: &[(String, usize)],
) -> Result<String> {
    let mut product = format!("({} : K)", p.coefficients()?.last().unwrap());
    let mut choices = vec![];
    let mut setup = String::new();
    let mut binders = vec![];
    let mut conditions = vec![];
    let mut witnesses = vec![];
    for (i, (d, m)) in squares.iter().enumerate() {
        let q = super::projection::number(d)?;
        setup += &format!("  obtain ⟨s{i}, hs{i}⟩ := squares {} {} (by decide)\n  have h{i} : s{i}^2 = ({d} : K) := by grind\n", q.numer(), q.denom());
        binders.push(format!("s{i}"));
        conditions.push(format!("s{i}^2 = ({d} : K)"));
        witnesses.push(format!("h{i}"));
        for op in ["-", "+"] {
            let root = format!("(({center} : K) {op} s{i})");
            product += &format!(" * (v0 - {root})^{m}");
            choices.push(format!("v0 = {root}"));
        }
    }
    let params=" {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] (squares : ∀ n d : Nat, d ≠ 0 → ∃ z : K, z^2 = (OfNat.ofNat n:K)/(OfNat.ofNat d:K))";
    let e = p.original[0].lean();
    let claim = format!(
        "∃ {} : K, {} ∧ ∀ v0 : K, ({e} = {product}) ∧ ({e} = 0 ↔ ({}))",
        binders.join(" "),
        conditions.join(" ∧ "),
        choices.join(" ∨ ")
    );
    let proof = format!(
        "by\n{setup}  refine ⟨{}, {}, ?_⟩
  intro v0
  have ident : {e} = {product} := by grind (ringSteps := 500000)
  refine ⟨ident, ?_⟩
  rw [ident]
  grind",
        binders.join(", "),
        witnesses.join(", ")
    );
    let theorem = p.theorem(params, &claim, &proof);
    Ok(format!(
        "{}{theorem}\n#print axioms certified\n",
        super::projection::HEADER
    ))
}
