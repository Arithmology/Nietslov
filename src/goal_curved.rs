//! Two exact bounds from nonnegative squares. The endpoint must be
//! attained in the original domain, even if the identity needs fewer facts.
use super::{affine, charge, Answer, Goal, Problem, Result, Terms, MISSING, Q};
use crate::goal::BoundIdentity;
use num_traits::{One, Signed, Zero};
use std::collections::BTreeSet;

enum Identity {
    Tangent {
        squares: Vec<(Q, Vec<Q>)>,
        residuals: Vec<(usize, Q)>,
        guards: Vec<(usize, Q)>,
        factor: Q,
    },
    Discriminant {
        sum: Q,
        pairs: Q,
        lower: Q,
        upper: Q,
        scale: Box<Q>,
    },
}
pub(super) struct Bound {
    point: Vec<Q>,
    identity: Identity,
}

fn coefficient(terms: &Terms, powers: &[usize]) -> Q {
    terms
        .iter()
        .find(|(m, _)| m == powers)
        .map_or_else(Q::zero, |(_, n)| Q::from_integer(n.clone()))
}

// Complete squares on an affine section. The quadratic is either the
// objective itself or an ellipsoid constraining a linear objective.
fn tangent(p: &Problem, target: &Terms, active: &[usize]) -> Option<Bound> {
    let n = p.vars.len();
    let q = p.rows.iter().position(|(r, _)| !affine(r));
    if affine(target) != q.is_some() {
        return None;
    }
    let size = n + active.len() + p.rows.iter().filter(|(r, _)| !r.is_empty()).count()
        - usize::from(q.is_some());
    let mut system = vec![vec![Q::zero(); size]; size];
    let mut offset = vec![Q::zero(); size];
    let mut grad = offset.clone();
    let mut constraints = vec![];
    let (row, den, sign) = if let Some(i) = q {
        let (r, d) = &p.rows[i];
        let mut pivot = vec![0; n];
        pivot[0] = 2;
        (r, d, coefficient(r, &pivot).signum())
    } else {
        (
            target,
            &p.target.as_ref()?.2,
            if p.task == Goal::Minimum {
                Q::one()
            } else {
                -Q::one()
            },
        )
    };
    let two = crate::Int::from(2);
    for (m, c) in row {
        let coeff = &sign * Q::new(c.clone(), den.clone());
        let mut ids = m
            .iter()
            .enumerate()
            .flat_map(|(i, &k)| std::iter::repeat_n(i, k));
        let Some(i) = ids.next() else { continue };
        if let Some(j) = ids.next() {
            if ids.next().is_some() {
                return None;
            }
            let half = coeff / &two;
            system[i][j] += &half;
            system[j][i] += half;
        } else {
            offset[i] = -coeff / &two
        }
    }
    let equalities = p
        .rows
        .iter()
        .enumerate()
        .filter(|(i, (r, _))| Some(*i) != q && !r.is_empty())
        .map(|(i, (r, d))| (i, r, d));
    let faces = active
        .iter()
        .map(|&i| (i, &p.guards[i].terms, &p.guards[i].den));
    for (i, r, d) in equalities.chain(faces) {
        if !affine(r) {
            return None;
        }
        let k = n + constraints.len();
        constraints.push(i);
        for (m, c) in r {
            let v = Q::new(c.clone(), d.clone());
            if let Some(j) = m.iter().position(|&k| k == 1) {
                system[k][j] = v.clone();
                system[j][k] = v;
            } else {
                offset[k] = -v
            }
        }
    }
    let mut rhs = vec![offset];
    if q.is_some() {
        for (m, c) in target {
            if let Some(j) = m.iter().position(|&k| k == 1) {
                grad[j] = Q::new(c.clone(), p.target.as_ref()?.2.clone());
            }
        }
        rhs.push(grad.clone());
    }
    let factor = crate::linear::factor(&system, &rhs).ok()?;
    if factor.ports.len() != size {
        return None;
    }
    let mut point = factor.queries[0].clone()?;
    let mut residuals = vec![];
    let mut scale = Q::one();
    if let Some(i) = q {
        let normal = factor.queries[1].as_ref()?;
        let radius = -&sign * Problem::evaluate_terms(row, &point[..n]) / den;
        let norm = crate::linear::project(&grad, normal);
        if !norm.is_positive() || !radius.is_positive() {
            return None;
        }
        let mut step = crate::goal::rational_root(&(radius / norm))?;
        if p.task == Goal::Minimum {
            step = -step
        }
        for (x, v) in point.iter_mut().zip(normal) {
            *x += &step * v;
        }
        residuals.push((i, sign));
        scale = Q::one() / (step.abs() * &two);
    }

    let squares = positive_squares(system, n).filter(|s| s.len() == n)?;
    let mut guards = vec![];
    for (j, m) in constraints
        .drain(constraints.len() - active.len()..)
        .zip(point.drain(size - active.len()..))
    {
        // The signed objective gap contains -2m times a nonnegative guard.
        if m.is_positive() {
            return None;
        }
        guards.push((j, -m * &two));
    }
    for (j, m) in constraints.into_iter().zip(point.drain(n..)) {
        residuals.push((j, m * &two));
    }
    Some(Bound {
        point,
        identity: Identity::Tangent {
            squares,
            residuals,
            guards,
            factor: scale,
        },
    })
}

pub(in crate::goal::input) fn positive_squares(
    mut system: Vec<Vec<Q>>,
    n: usize,
) -> Option<Vec<(Q, Vec<Q>)>> {
    // Exact LDLᵀ decomposition. A zero pivot in a semidefinite
    // remainder must have a zero row. Retain all nonzero square terms.
    let mut squares = Vec::new();
    for i in 0..n {
        let d = system[i][i].clone();
        if d.is_zero() && system[i][i..n].iter().all(Zero::is_zero) {
            continue;
        }
        if !d.is_positive() {
            return None;
        }
        let axis: Vec<_> = system[i][..n]
            .iter()
            .enumerate()
            .map(|(j, x)| if j < i { Q::zero() } else { x / &d })
            .collect();
        for j in i + 1..n {
            for k in j..n {
                system[j][k] -= &d * &axis[j] * &axis[k];
            }
        }
        squares.push((d, axis));
    }
    Some(squares)
}

// Orthogonal frames. The positive square root of the objective's Gram
// matrix supplies both a polar factor and the multipliers for a global
// bound. Read the pairing from the bilinear row, independent of names.
fn polar(p: &Problem, target: &Terms) -> Option<Bound> {
    use crate::{linear::project, Int};
    let n = p.vars.len();
    if p.rows.len() != 3 || n < 4 || !affine(target) {
        return None;
    }
    let mut norms = Vec::new();
    let mut pairs = Vec::new();
    let mut cross = None;
    for (i, (row, den)) in p.rows.iter().enumerate() {
        let mut axes = vec![];
        let mut origin = None;
        let mut scale = None;
        for (m, c) in row {
            if m.iter().all(|&d| d == 0) {
                origin = Some(-Q::new(c.clone(), den.clone()));
                continue;
            }
            let q = Q::new(c.clone(), den.clone());
            if scale.get_or_insert(q.clone()) != &q {
                return None;
            }
            if m.iter().sum::<usize>() != 2 {
                return None;
            }
            if let Some(j) = m.iter().position(|&e| e == 2) {
                axes.push(j)
            } else {
                pairs.push((
                    m.iter().position(|&d| d == 1)?,
                    m.iter().rposition(|&d| d == 1)?,
                ))
            }
        }
        let k = scale?;
        if let Some(offset) = origin {
            if axes.len() + 1 != row.len() {
                return None;
            }
            norms.push((i, offset / &k, k, axes));
        } else if axes.is_empty() {
            cross = Some((i, k));
        } else {
            return None;
        }
    }
    let [(i, r, ki, x), (j, s, kj, y)] = norms.as_slice() else {
        return None;
    };
    let (k, kk) = cross?;
    if r != s || !r.is_positive() || x.len() + y.len() != n || pairs.len() * 2 != n {
        return None;
    }
    let mut seen = vec![false; n];
    for (u, v) in &mut pairs {
        if y.contains(u) {
            std::mem::swap(u, v)
        }
        if !x.contains(u) || !y.contains(v) || seen[*u] || seen[*v] {
            return None;
        }
        seen[*u] = true;
        seen[*v] = true;
    }
    let sign = if p.task == Goal::Minimum {
        -Q::one()
    } else {
        Q::one()
    };
    let c = |i| {
        coefficient(target, &crate::goal::coordinate(n, i)) * &sign / &p.target.as_ref().unwrap().2
    };
    let (a, b): (Vec<_>, Vec<_>) = pairs.iter().map(|&(u, v)| (c(u), c(v))).unzip();
    let (aa, ab, bb) = (project(&a, &a), project(&a, &b), project(&b, &b));
    let root = crate::goal::rational_root(&(&aa * &bb - &ab * &ab))?;
    if root.is_zero() {
        return None;
    }
    let d = crate::goal::rational_root(&((&aa + &bb + &root * Int::from(2)) * r))?;
    let (l, m, h) = ((&aa + &root) / &d, ab / d.clone(), (&bb + root) / d);
    let det = &l * &h - &m * &m;
    let mut point = vec![Q::zero(); n];
    let mut matrix = vec![point.clone(); n];
    for ((u, v), (a, b)) in pairs.into_iter().zip(a.iter().zip(&b)) {
        point[u] = (&h * a - &m * b) / &det;
        point[v] = (&l * b - &m * a) / &det;
        matrix[u][u] = l.clone();
        matrix[v][v] = h.clone();
        matrix[u][v] = m.clone();
        matrix[v][u] = m.clone();
    }
    let two = Int::from(2);
    Some(Bound {
        point,
        identity: Identity::Tangent {
            squares: positive_squares(matrix, n)?,
            guards: vec![],
            residuals: vec![(*i, l / ki), (*j, h / kj), (k, m * &two / kk)],
            factor: Q::one() / two,
        },
    })
}

// Read a scaled elementary symmetric equation, in either orientation.
pub(super) fn symmetric(row: &Terms, degree: usize) -> Option<Q> {
    let mut terms = row.iter().filter(|(m, _)| m.iter().any(|&v| v > 0));
    let (_, a) = terms.clone().next()?;
    if !terms.all(|(m, c)| c == a && m.iter().all(|&d| d <= 1) && m.iter().sum::<usize>() == degree)
        || row.iter().filter(|(m, _)| m.contains(&1)).count() != 3
    {
        return None;
    }
    Some(-coefficient(row, &[0; 3]) / a)
}

fn product(p: &Problem, target: &Terms) -> Option<Bound> {
    if p.vars.len() != 3
        || p.rows.len() != 2
        || target.iter().any(|(m, _)| m != &[0; 3] && m != &[1; 3])
    {
        return None;
    }
    let scale = coefficient(target, &[1; 3]) / &p.target.as_ref()?.2;
    if scale.is_zero() {
        return None;
    }
    let elementary = |k| p.rows.iter().find_map(|(row, _)| symmetric(row, k));
    let sum = elementary(1)?;
    let pairs = elementary(2)?;
    let three = crate::Int::from(3);
    let h = crate::goal::rational_root(&(&sum * &sum - &pairs * &three))?;
    if h.is_zero() {
        return None;
    }
    let endpoint = |a: Q| {
        let b = &sum - &a - &a;
        (&a * &a * &b, vec![a.clone(), a, b])
    };
    let (lower, lo) = endpoint((&sum + &h) / &three);
    let (upper, hi) = endpoint((&sum - &h) / &three);
    let take_hi = scale.is_positive() == (p.task == Goal::Maximum);
    Some(Bound {
        point: if take_hi { hi } else { lo },
        identity: Identity::Discriminant {
            sum,
            pairs,
            lower,
            upper,
            scale: Box::new(scale),
        },
    })
}

// A definite Hessian needs n independent directions of the same sign.
// The product rule adds a symmetrized outer product (at most one of
// each sign), a power adds at most one rank-one term. Count syntax
// before spending solver work on a provably singular section.
fn directions(e: &super::super::Expr) -> Option<usize> {
    use super::super::Expr::*;
    Some(match e {
        Number(_) | Variable(_) => 0,
        Apply('+' | '-', a, b) => directions(a)? + directions(b)?,
        Apply('*', a, b) => {
            directions(a)?
                + directions(b)?
                + usize::from(a.depends_on_variables() && b.depends_on_variables())
        }
        Apply('/', a, b) if !b.depends_on_variables() => directions(a)?,
        Power(a, k) => directions(a)? + usize::from(*k > 1),
        _ => return None,
    })
}

// A violated closed half-space suggests a tighter affine section.
// Replay solves just the submitted section. Wrong multiplier signs,
// singular sections and inadmissible points never certify a bound.
pub(super) fn faces(
    p: &Problem,
    left: &mut usize,
    replay: Option<&[(usize, String)]>,
) -> Result<Bound> {
    let (expr, target, _) = p.target.as_ref().ok_or(MISSING)?;
    let n = p.vars.len();
    if !p.real_coordinates
        || !p.affine()
        || p.guards.is_empty()
        || directions(expr).is_some_and(|k| k < n)
        || !p
            .guards
            .iter()
            .all(|g| matches!(g.test, super::Test::Nonnegative) && affine(&g.terms))
    {
        return Err(MISSING.into());
    }
    let mut active = vec![];
    if let Some(weights) = replay {
        if weights.len() > n || weights.iter().any(|(i, _)| *i >= p.guards.len()) {
            return Err(MISSING.into());
        }
        active.extend(weights.iter().map(|(i, _)| *i));
    }
    let scan: usize = p.guards.iter().map(|g| g.terms.len() + 1).sum();
    let setup = 1 + target.len() + p.rows.iter().map(|(r, _)| r.len()).sum::<usize>();
    // Leave the previous routes available if even one face would not fit.
    if replay.is_none() && *left < setup + (n + p.rows.len()).pow(3) + scan {
        return Err(MISSING.into());
    }
    charge(left, setup)?;
    loop {
        charge(left, (n + p.rows.len() + active.len()).pow(3) + scan)?;
        let b = tangent(p, target, &active).ok_or(MISSING)?;
        if replay.is_some() {
            return Ok(b);
        }
        let worst = p
            .guards
            .iter()
            .enumerate()
            .map(|(i, g)| (Problem::evaluate_terms(&g.terms, &b.point) / &g.den, i))
            .min();
        match worst {
            Some((v, i)) if v.is_negative() && active.len() < n => active.push(i),
            _ => return Ok(b),
        }
    }
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Bound> {
    let target = &p.target.as_ref().ok_or(MISSING)?.1;
    charge(
        left,
        1 + target.len() + p.rows.iter().map(|(r, _)| r.len()).sum::<usize>(),
    )?;
    if affine(target) != p.rows.iter().all(|(r, _)| affine(r)) {
        charge(
            left,
            (p.vars.len() + p.rows.len() - usize::from(affine(target))).pow(2),
        )?;
    }
    tangent(p, target, &[])
        .or_else(|| polar(p, target))
        .or_else(|| product(p, target))
        .ok_or_else(|| MISSING.into())
}

// A distinct inverse for each denominator can swamp ring normalization.
// Let Lean check 1/d = (D/d)·(1/D) for each divisor independently.
fn shared_inverse(ds: &BTreeSet<crate::Int>) -> String {
    use num_integer::Integer;
    if ds.len() < 2 {
        return String::new();
    }
    let common = ds.iter().fold(crate::Int::one(), |a, b| a.lcm(b));
    let mut steps = "    simp only [Lean.Grind.Field.div_eq_mul_inv]\n".to_string();
    for d in ds {
        if d != &common {
            let multiple = &common / d;
            steps += &format!(
                "    have inv : ({d}:K)⁻¹ = ({multiple}:K)*({common}:K)⁻¹ := by grind
    simp only [inv]
    clear inv
"
            );
        }
    }
    steps
}

impl Bound {
    pub(super) fn answer(&self, p: &Problem, left: &mut usize) -> Result<Answer> {
        let (_, ts, den) = p.target.as_ref().ok_or(MISSING)?;
        if !p.satisfies(&self.point) || !p.admissible(&self.point, left)? {
            return Err(MISSING.into());
        }
        let value = Problem::evaluate_terms(ts, &self.point) / den;
        let identity = match self.identity {
            Identity::Tangent { .. } => BoundIdentity::Tangent,
            Identity::Discriminant { .. } => BoundIdentity::Discriminant,
        };
        Ok(Answer::Extremum {
            value: value.to_string(),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(self.point.iter().map(ToString::to_string))
                .collect(),
            weights: match &self.identity {
                Identity::Tangent { guards, .. } => {
                    guards.iter().map(|(i, w)| (*i, w.to_string())).collect()
                }
                _ => vec![],
            },
            identity: Some(identity),
        })
    }

    pub(super) fn proof(&self, p: &Problem, diff: &str) -> String {
        match &self.identity {
            Identity::Tangent {
                squares,
                residuals,
                guards,
                factor,
            } => {
                let facts = (0..p.original.len())
                    .map(|i| format!(" h{i}"))
                    .collect::<String>();
                let mut divisors = BTreeSet::new();
                let mut use_coefficient = |q: &Q| {
                    if !q.denom().is_one() {
                        divisors.insert(q.denom().clone());
                    }
                };
                use_coefficient(factor);
                let mut rhs = "(0:K)".to_owned();
                let mut nonnegative = "(show (0:K) ≤ 0 by grind)".to_owned();
                for (d, axis) in squares {
                    use_coefficient(d);
                    let form = axis
                        .iter()
                        .zip(&self.point)
                        .enumerate()
                        .filter(|(_, (a, _))| !a.is_zero())
                        .map(|(j, (a, x))| {
                            use_coefficient(a);
                            use_coefficient(x);
                            format!("({a}:K)*(v{j}-({x}:K))")
                        })
                        .collect::<Vec<_>>()
                        .join("+");
                    rhs += &format!(" + ({d}:K)*({form})^2");
                    let term = "Lean.Grind.OrderedRing.mul_nonneg (by grind) Lean.Grind.OrderedRing.sq_nonneg";
                    nonnegative = format!("(plus _ _ {nonnegative} ({term}))");
                }
                for (j, m) in guards {
                    use_coefficient(m);
                    let expr = p.guards[*j].expr.lean();
                    rhs += &format!(" + ({m}:K)*({expr})");
                    let term = format!(
                        "Lean.Grind.OrderedRing.mul_nonneg (by grind) (show (0:K) ≤ {expr} by grind)"
                    );
                    nonnegative = format!("(plus _ _ {nonnegative} ({term}))");
                }
                for (j, m) in residuals {
                    use_coefficient(m);
                    rhs += &format!(" - ({m}:K)*{}", p.original[*j].lean());
                }
                // The polynomial identity is unconditional. Prove it before
                // substituting any constraints or reasoning about signs.
                let mut proof = format!(
                    "  have idn : {diff} = ({factor}:K)*({rhs}) := by\n    clear guard{facts}\n"
                );
                proof += &shared_inverse(&divisors);
                let clear = if guards.is_empty() { " guard" } else { "" };
                proof +=
                    &format!("    grind (ringSteps := 500000)\n  rw [idn]\n  clear idn{clear}\n");
                if !residuals.is_empty() {
                    // Cancel entire multiplier terms from the outside in.
                    // An equation can also occur inside a square.
                    let cancel = residuals
                        .iter()
                        .rev()
                        .map(|(j, _)| format!("sub _ _ _ h{j}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    proof += "  have sub : ∀ a b c : K, c = 0 → a - b*c = a := by grind\n";
                    proof += &format!("  rw [{cancel}]\n");
                }
                if !facts.is_empty() {
                    proof += &format!("  clear{facts}\n");
                }
                proof += "  apply Lean.Grind.OrderedRing.mul_nonneg (by grind)\n";
                proof += "  have plus : ∀ a b : K, 0 ≤ a → 0 ≤ b → 0 ≤ a + b := by grind\n";
                proof += &format!("  exact {nonnegative}");
                proof
            }
            Identity::Discriminant {
                sum,
                pairs,
                lower,
                upper,
                scale,
            } => {
                let end = if scale.is_positive() == (p.task == Goal::Maximum) {
                    upper
                } else {
                    lower
                };
                let k = (upper - lower) * crate::Int::from(27) / scale.abs();
                let prod = "(v0*v1*v2)";
                let sq = "((v0-v1)*(v1-v2)*(v2-v0))^2";
                let s = "(v0+v1+v2)";
                let b = "(v0*v1+v1*v2+v2*v0)";
                format!("  have hs : {s} = ({sum}:K) := by grind
  have hp : {b} = ({pairs}:K) := by grind
  have disc : {sq} = {s}^2*{b}^2 - 4*{b}^3 - 4*{s}^3*{prod} - 27*{prod}^2 + 18*{s}*{b}*{prod} := by grind (ringSteps := 500000)
  rw [hs,hp] at disc
  have identity : ({k}:K)*({diff}) = {sq} + 27*({prod}-({end}:K))^2 := by rw [disc]; grind (ringSteps := 500000)
  have pd : 0 ≤ {sq} := Lean.Grind.OrderedRing.sq_nonneg
  have pe : 0 ≤ ({prod}-({end}:K))^2 := Lean.Grind.OrderedRing.sq_nonneg
  grind")
            }
        }
    }
}
