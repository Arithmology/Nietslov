//! On Lx = 0, xᵀBx = 1, use a basis of ker L to reduce both forms.
//! Eigenvalues suggest candidates only. Replay checks the signed gap on
//! the whole subspace and attainment in the original coordinates.
use super::{
    affine, charge, curved::positive_squares, linear, projection, Answer, Goal, Int, Problem,
    Result, Terms, INVALID, Q,
};
use crate::goal::input::Expr;
use num_traits::{One, Signed, Zero};

type Matrix = Vec<Vec<Q>>;

struct Section {
    kernel: linear::Kernel,
    objective: Matrix,
    norm: Matrix,
    // Rows of A B⁻¹ when lifting a squared objective.
    image: Option<Matrix>,
}

fn combine(x: &[Q], rows: &Matrix) -> Vec<Q> {
    (0..rows[0].len())
        .map(|j| rows.iter().zip(x).map(|(r, a)| a * &r[j]).sum())
        .collect()
}

fn operator(b: &Matrix, a: &Matrix, left: &mut usize) -> Result<Option<Matrix>> {
    charge(left, 2 * b.len().pow(3))?;
    let f = linear::factor(b, a)?;
    if f.ports.len() != b.len() {
        return Ok(None);
    }
    Ok(f.queries.into_iter().collect())
}

// u vᵀ.
fn products(u: &Matrix, v: &Matrix) -> Matrix {
    u.iter()
        .map(|r| v.iter().map(|c| linear::project(r, c)).collect())
        .collect()
}

fn restrict(basis: &Matrix, terms: &Terms, den: &Int) -> Matrix {
    let n = basis[0].len();
    let mut m = vec![vec![Q::zero(); n]; n];
    for (powers, c) in terms {
        let Some(i) = powers.iter().position(|&e| e != 0) else {
            continue;
        };
        let j = powers.iter().rposition(|&e| e != 0).unwrap();
        let half = Q::new(c.clone(), den * 2);
        m[i][j] += &half;
        m[j][i] += half;
    }
    products(basis, &products(basis, &m))
}

impl Section {
    fn read(p: &Problem, left: &mut usize) -> Result<Option<Self>> {
        let Some((expr, target, den)) = &p.target else {
            return Ok(None);
        };
        if !p.real_coordinates || !p.guards.is_empty() || !p.checks.is_empty() || p.affine() {
            return Ok(None);
        }
        let n = p.vars.len();
        let base;
        let (target, den, squared) = match expr {
            Expr::Power(e, 2)
                if p.task == Goal::Maximum
                    && target.iter().any(|(m, _)| m.iter().sum::<usize>() == 4) =>
            {
                charge(left, target.len())?;
                base = e.compile(n)?;
                (&base.0, &base.1, true)
            }
            _ => (target, den, false),
        };
        if target.is_empty() || target.iter().any(|(m, _)| m.iter().sum::<usize>() != 2) {
            return Ok(None);
        }
        let mut rows = vec![];
        let mut norm = None;
        for (terms, _) in &p.rows {
            if affine(terms) {
                let mut row = vec![Q::zero(); n];
                for (m, c) in terms {
                    let Some(j) = m.iter().position(|&d| d == 1) else {
                        return Ok(None);
                    };
                    row[j] = Q::from_integer(c.clone());
                }
                rows.push(row);
            } else {
                if norm.is_some()
                    || terms
                        .iter()
                        .any(|(m, _)| !matches!(m.iter().sum::<usize>(), 0 | 2))
                {
                    return Ok(None);
                }
                let Some((_, c)) = terms.iter().find(|(m, _)| m.iter().all(Zero::is_zero)) else {
                    return Ok(None);
                };
                norm = Some((terms, -c));
            }
        }
        let Some((terms, scale)) = norm else {
            return Ok(None);
        };
        if rows.is_empty() {
            rows.push(vec![Q::zero(); n]);
        }
        charge(left, rows.len() * n * n)?;
        let kernel = linear::nullspace(&rows)?;
        let r = kernel.basis.len();
        if r == 0 {
            return Ok(None);
        }
        charge(left, terms.len() + target.len() + 2 * r * n * (n + r))?;
        let mut objective = restrict(&kernel.basis, target, den);
        let norm = restrict(&kernel.basis, terms, &scale);
        // Cauchy in the B metric gives (xᵀAx)² ≤ xᵀAB⁻¹Ax on xᵀBx = 1.
        let image = if squared {
            charge(left, r.pow(3))?;
            if !positive_squares(norm.clone(), r).is_some_and(|s| s.len() == r) {
                return Ok(None);
            }
            let Some(t) = operator(&norm, &objective, left)? else {
                return Ok(None);
            };
            charge(left, r.pow(3))?;
            objective = products(&t, &objective);
            Some(t)
        } else {
            None
        };
        Ok(Some(Self {
            kernel,
            objective,
            norm,
            image,
        }))
    }

    fn gap(&self, task: Goal, value: &Q, left: &mut usize) -> Result<Option<Matrix>> {
        let n = self.norm.len();
        charge(left, n.pow(2) + n.pow(3))?;
        let gap: Matrix = self
            .objective
            .iter()
            .zip(&self.norm)
            .map(|(a, b)| {
                a.iter()
                    .zip(b)
                    .map(|(x, y)| {
                        let d = x - value * y;
                        if task == Goal::Minimum {
                            d
                        } else {
                            -d
                        }
                    })
                    .collect()
            })
            .collect();
        Ok(positive_squares(gap.clone(), n).map(|_| gap))
    }

    // Faddeev–LeVerrier on A B⁻¹. Factor B once for all right hand sides.
    fn candidates(&self, left: &mut usize) -> Result<Vec<Q>> {
        let n = self.norm.len();
        let matrix = if let Some(t) = &self.image {
            charge(left, n.pow(3))?;
            t.iter().map(|r| combine(r, t)).collect()
        } else if let Some(t) = operator(&self.norm, &self.objective, left)? {
            t
        } else {
            return Ok(vec![]);
        };
        let mut c = vec![Q::one()];
        let mut w = matrix.clone();
        for k in 1..=n {
            charge(left, n)?;
            let ck = -(0..n).map(|j| &w[j][j]).sum::<Q>() / Int::from(k);
            if k < n {
                charge(left, n.pow(3))?;
                for (j, row) in w.iter_mut().enumerate() {
                    row[j] += &ck;
                }
                w = matrix.iter().map(|r| combine(r, &w)).collect();
            }
            c.push(ck);
        }
        c.reverse();
        projection::candidates(&c, left)
    }

    // For a squared target T=B⁻¹A is self-adjoint in B. Equality in the
    // reduced bound gives T²v = value v. Choose the sign of Tv so
    // v ± Tv/√value is nonzero. Its normalization attains the square.
    fn witness(
        &self,
        p: &Problem,
        ray: &[Q],
        value: &Q,
        left: &mut usize,
    ) -> Result<Option<Answer>> {
        let n = ray.len();
        charge(left, 2 * n * (n + p.vars.len()))?;
        let scale = linear::project(&combine(ray, &self.norm), ray);
        if !scale.is_positive()
            || linear::project(&combine(ray, &self.objective), ray) != value * &scale
        {
            return Ok(None);
        }
        let lift = |v: &[Q]| {
            p.vars
                .iter()
                .cloned()
                .zip(
                    combine(v, &self.kernel.basis)
                        .iter()
                        .map(ToString::to_string),
                )
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let companion = if let Some(t) = &self.image {
            if !value.is_positive() {
                return Ok(None);
            }
            charge(left, n * (2 * n + p.vars.len()))?;
            let mut y = combine(ray, t);
            if linear::project(&combine(&y, &self.norm), ray).is_negative() {
                for a in &mut y {
                    *a = -&*a;
                }
            }
            Some(lift(&y))
        } else {
            None
        };
        let direction = lift(ray);
        let value = value.to_string();
        let squared_norm = scale.to_string();
        if direction
            .values()
            .chain(companion.iter().flat_map(|m| m.values()))
            .chain([&value, &squared_norm])
            .any(|q| projection::number(q).is_err())
        {
            return Ok(None);
        }
        Ok(Some(Answer::NormalizedExtremum {
            value,
            direction,
            squared_norm,
            companion,
        }))
    }
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    let Some(s) = Section::read(p, left)? else {
        return Ok(None);
    };
    let n = s.norm.len();
    let mut roots = match s.candidates(left) {
        Ok(v) => v,
        Err(e) if e != "budget exhausted" => return Ok(None),
        Err(e) => return Err(e),
    };
    if p.task == Goal::Maximum {
        roots.reverse();
    }
    for value in roots {
        let Some(gap) = s.gap(p.task, &value, left)? else {
            continue;
        };
        charge(left, n.pow(3))?;
        for ray in linear::nullspace(&gap)?.basis {
            if let Some(answer) = s.witness(p, &ray, &value, left)? {
                return Ok(Some(answer));
            }
        }
    }
    Ok(None)
}

pub(super) fn check(p: &Problem, a: &Answer, left: &mut usize) -> Result<()> {
    let Answer::NormalizedExtremum {
        value, direction, ..
    } = a
    else {
        return Err(INVALID.into());
    };
    let s = Section::read(p, left)?.ok_or(INVALID)?;
    let value = projection::number(value)?;
    let ray = s
        .kernel
        .free
        .iter()
        .map(|&j| projection::number(direction.get(&p.vars[j]).ok_or(INVALID)?))
        .collect::<Result<Vec<_>>>()?;
    if s.gap(p.task, &value, left)?.is_none()
        || s.witness(p, &ray, &value, left)?.as_ref() != Some(a)
    {
        return Err(INVALID.into());
    }
    Ok(())
}
