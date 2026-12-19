//! Two exact bounds from nonnegative squares. The endpoint must be
//! attained in the original domain, even if the identity needs fewer facts.
use super::{affine, charge, Answer, Goal, Problem, Result, Terms, MISSING, Q};
use crate::goal::BoundIdentity;
use num_traits::{One, Signed, Zero};

enum Identity {
    Tangent {
        squares: Vec<(Q, Vec<Q>)>,
        residuals: Vec<(usize, Q)>,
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
fn tangent(p: &Problem, target: &Terms) -> Option<Bound> {
    let n = p.vars.len();
    let q = p.rows.iter().position(|(r, _)| !affine(r));
    if affine(target) != q.is_some() {
        return None;
    }
    let size = n + p.rows.iter().filter(|(r, _)| !r.is_empty()).count() - usize::from(q.is_some());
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
    for (i, (r, d)) in p.rows.iter().enumerate() {
        if Some(i) == q || r.is_empty() {
            continue;
        }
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

    // Exact LDLᵀ decomposition: require positive pivots and keep the
    // linear forms, so the verifier can check the sum of squares directly.
    let mut squares = Vec::new();
    for i in 0..n {
        let d = system[i][i].clone();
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
    for (j, m) in constraints.into_iter().zip(point.drain(n..)) {
        residuals.push((j, m * &two));
    }
    Some(Bound {
        point,
        identity: Identity::Tangent {
            squares,
            residuals,
            factor: scale,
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
    tangent(p, target)
        .or_else(|| product(p, target))
        .ok_or_else(|| MISSING.into())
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
            weights: vec![],
            identity: Some(identity),
        })
    }

    pub(super) fn proof(&self, p: &Problem, diff: &str) -> String {
        match &self.identity {
            Identity::Tangent {
                squares,
                residuals,
                factor,
            } => {
                let mut proof = String::new();
                let mut rhs = "(0:K)".to_owned();
                for (i, (d, axis)) in squares.iter().enumerate() {
                    let form = axis
                        .iter()
                        .zip(&self.point)
                        .enumerate()
                        .filter(|(_, (a, _))| !a.is_zero())
                        .map(|(j, (a, x))| format!("({a}:K)*(v{j}-({x}:K))"))
                        .collect::<Vec<_>>()
                        .join("+");
                    proof += &format!(
                        "  have pos{i} : 0 ≤ ({form})^2 := Lean.Grind.OrderedRing.sq_nonneg\n"
                    );
                    rhs += &format!(" + ({d}:K)*({form})^2");
                }
                let mut rewrite = String::new();
                for (j, m) in residuals {
                    rhs += &format!(" - ({m}:K)*{}", p.original[*j].lean());
                    rewrite += &format!("  rw [h{j}] at idn\n");
                }
                proof+=&format!("  have idn : {diff} = ({factor}:K)*({rhs}) := by grind (ringSteps := 500000)\n{rewrite}  grind");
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
