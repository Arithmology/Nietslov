//! Multiplicative statistics integrate as determinants of compressed
//! multiplication operators. Additive statistics are derivatives of
//! that same determinant. Work with derivatives, avoiding factorial
//! denominators and stability assumptions on the matrix size.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum Basis {
    Fourier,
    Sine,
    Hermite(u32),
}
type Poly = Vec<(usize, Int)>;

struct Factor {
    polynomial: Poly,
    denominator: Int,
    power: usize,
}

pub(super) struct Plan {
    basis: Basis,
    n: usize,
    determinants: bool,
    factors: Vec<Factor>,
    covariance: bool,
}

impl Plan {
    pub(super) fn new(domain: &Matrix, factors: &[Observable], covariance: bool) -> Result<Self> {
        let (basis, n, name) = match domain {
            Matrix::Haar(Group::Unitary(n)) => (Basis::Fourier, *n, "U"),
            Matrix::Haar(Group::UnitarySymplectic(n)) if n % 2 == 0 => (Basis::Sine, n / 2, "U"),
            Matrix::HermitianGaussian {
                order,
                diagonal_variance: v,
                off_diagonal_component_variance: s,
            } if *v > 0 && s.exact()? == Q::new((*v).into(), 2.into()) => {
                (Basis::Hermite(*v), *order, "H")
            }
            _ => return Err(INVALID.into()),
        };
        if n == 0 || factors.is_empty() {
            return Err(INVALID.into());
        }
        let determinants = matches!(factors[0], Observable::AbsDet { .. });
        if covariance && basis == Basis::Fourier && !determinants {
            return Err("covariance requires real statistics".into());
        }
        let factors = factors
            .iter()
            .map(|f| {
                let (poly, power) = match f {
                    Observable::Trace { trace, power } if !determinants => (trace, *power),
                    Observable::AbsDet { abs_det, power } if determinants && power % 2 == 0 => {
                        (abs_det, *power)
                    }
                    _ => return Err(INVALID.to_string()),
                };
                let (raw, denominator) =
                    crate::goal::polynomial_terms(poly, &[name.into(), "I".into()])?;
                let mut p = BTreeMap::<usize, Int>::new();
                for (powers, c) in raw {
                    *p.entry(powers[0]).or_default() += c;
                }
                let polynomial = p.into_iter().filter(|(_, c)| !c.is_zero()).collect();
                Ok(Factor {
                    polynomial,
                    denominator,
                    power: power as usize,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            basis,
            n: n.into(),
            determinants,
            factors,
            covariance,
        })
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Q> {
        let mut result = self.moment(&self.factors, m)?;
        if self.covariance {
            result -= self.moment(&self.factors[..1], m)? * self.moment(&self.factors[1..], m)?;
        }
        Ok(result)
    }
    fn moment(&self, f: &[Factor], m: &mut Meter) -> Result<Q> {
        let start = m.live;
        let mut denominator = Int::one();
        let mut limits = vec![];
        let mut reach = 0usize;
        for x in f {
            let d = x.power * if self.determinants { self.n } else { 1 };
            m.spend(x.power + 1)?;
            if !x.denominator.is_one() {
                let bits = d.checked_mul(x.denominator.bits() as usize).ok_or(WIDTH)?;
                m.reserve(bits.div_ceil(8))?;
                m.spend(bits.div_ceil(64))?;
                denominator *= x.denominator.pow(u32::try_from(d).map_err(|_| WIDTH)?);
            }
            if x.power > 0 && x.polynomial.is_empty() {
                m.live = start;
                return Ok(Q::zero());
            }
            let width = x.polynomial.last().map_or(0, |t| t.0);
            reach = reach
                .checked_add(x.power.checked_mul(width).ok_or(WIDTH)?)
                .ok_or(WIDTH)?;
            limits.push(x.power);
        }
        let stride = if self.basis == Basis::Fourier && self.determinants {
            reach
        } else {
            0
        };
        let width = self
            .n
            .checked_add(reach)
            .and_then(|v| v.checked_add(stride))
            .ok_or(WIDTH)?;
        m.reserve(
            width
                .checked_mul(3 * std::mem::size_of::<Int>())
                .ok_or(WIDTH)?,
        )?;
        let op = |powers: &[usize], m: &mut Meter| -> Result<Vec<Int>> {
            let mut matrix = vec![Int::zero(); cells(self.n, m)?];
            for j in 0..self.n {
                let mut v = vec![Int::zero(); width];
                v[j + stride] = Int::one();
                for (p, &k) in f.iter().zip(powers) {
                    for i in 0..k {
                        v = self
                            .basis
                            .apply(&p.polynomial, &v, self.determinants, i < k / 2, m)?;
                    }
                }
                for i in 0..self.n {
                    matrix[i * self.n + j] = std::mem::take(&mut v[i + stride]);
                }
            }
            Ok(matrix)
        };
        let value = if self.determinants {
            det(op(&limits, m)?, self.n, m)?
        } else {
            derivatives(&limits, self.n, op, m)?
        };
        m.live = start;
        Ok(Q::new(value, denominator))
    }
}

impl Basis {
    fn apply(
        self,
        poly: &Poly,
        v: &[Int],
        determinant: bool,
        reverse: bool,
        m: &mut Meter,
    ) -> Result<Vec<Int>> {
        let mut w = vec![Int::zero(); v.len()];
        let degree = poly.last().map_or(0, |x| x.0);
        // A Hermite recurrence raises or lowers degree. Keep the unprojected
        // tails until every factor has acted, including repeated occurrences.
        if let Self::Hermite(variance) = self {
            m.spend(v.len() * (degree + poly.len()))?;
            let mut p = v.to_vec();
            let mut terms = poly.iter().peekable();
            for k in 0..=degree {
                if let Some((_, c)) = terms.next_if(|(d, _)| *d == k) {
                    for (y, x) in w.iter_mut().zip(&p) {
                        *y += x * c;
                    }
                }
                if k < degree {
                    let mut next = vec![Int::zero(); v.len()];
                    for (i, x) in p.iter().enumerate().filter(|(_, x)| !x.is_zero()) {
                        if i > 0 {
                            next[i - 1] += x * i * variance;
                        }
                        if i + 1 < v.len() {
                            next[i + 1] += x;
                        }
                    }
                    p = next;
                }
            }
            return Ok(w);
        }
        let cost = if self == Basis::Sine && determinant {
            poly.len() * poly.len()
        } else {
            poly.len()
        };
        m.spend(v.len().checked_mul(cost).ok_or(WIDTH)?)?;
        for (d, c) in poly {
            for (i, x) in v.iter().enumerate().filter(|(_, x)| !x.is_zero()) {
                let y = x * c;
                if self == Basis::Fourier {
                    if determinant && reverse {
                        if i >= *d {
                            w[i - d] += &y;
                        }
                    } else if i + d < v.len() {
                        w[i + d] += &y;
                    }
                } else {
                    // Eigenvalues come in conjugate pairs. A trace uses
                    // z^d+z^-d. An absolute determinant instead contributes
                    // P(z)P(1/z) for each pair.
                    if determinant {
                        for (e, b) in poly {
                            if e > d {
                                continue;
                            }
                            let z = &y * b;
                            add_sines(&mut w, i, d - e, &z, e != d);
                        }
                    } else {
                        add_sines(&mut w, i, *d, &y, true);
                    }
                }
            }
        }
        Ok(w)
    }
}

fn add_sines(w: &mut [Int], i: usize, d: usize, y: &Int, two: bool) {
    if i + d < w.len() {
        w[i + d] += y;
    }
    if !two {
        return;
    }
    if i >= d {
        w[i - d] += y;
    } else if d > i + 1 && d - i - 2 < w.len() {
        w[d - i - 2] -= y;
    }
}

// D=det(A), B=adj(A). At zero A=I. Differentiate BA=DI and
// dD=trace(B dA) in increasing multi-index order. All lower derivatives
// needed by the two products are already available.
fn derivatives(
    limits: &[usize],
    n: usize,
    mut op: impl FnMut(&[usize], &mut Meter) -> Result<Vec<Int>>,
    m: &mut Meter,
) -> Result<Int> {
    let mut step = Vec::new();
    let mut size = 1usize;
    for &p in limits {
        step.push(size);
        size = size.checked_mul(p + 1).ok_or(WIDTH)?;
    }
    if size == 1 {
        return Ok(Int::one());
    }
    m.spend(size)?;
    let mut derivatives = vec![vec![]];
    let mut id = vec![Int::zero(); cells(n, m)?];
    for i in 0..n {
        id[i * n + i] = Int::one();
    }
    let mut adj = vec![id];
    for ix in 1..size {
        let alpha = step
            .iter()
            .zip(limits)
            .map(|(s, p)| ix / s % (p + 1))
            .collect::<Vec<_>>();
        let h = alpha.iter().position(|&a| a > 0).ok_or(INVALID)?;
        derivatives.push(op(&alpha, m)?);
        let mut d = Int::zero();
        let last = ix + 1 == size;
        let mut b = if last {
            vec![]
        } else {
            vec![Int::zero(); cells(n, m)?]
        };
        let mut beta = vec![0; alpha.len()];
        let mut k = 0;
        while k < ix {
            m.spend(if last { n * n } else { n * n * n })?;
            let weight = alpha
                .iter()
                .zip(&beta)
                .map(|(&a, &b)| super::super::cycles::choose(a, b))
                .product::<Int>();
            let prev = &adj[k];
            let da = &derivatives[ix - k];
            let mut tr = Int::zero();
            for i in 0..n {
                for l in 0..n {
                    let u = &prev[i * n + l];
                    if u.is_zero() {
                        continue;
                    }
                    tr += u * &da[l * n + i];
                    if !last {
                        let scaled = u * &weight;
                        for j in 0..n {
                            let a = &da[l * n + j];
                            if !a.is_zero() {
                                b[i * n + j] -= &scaled * a;
                            }
                        }
                    }
                }
            }
            // The h-th derivative selects one factor of the
            // multi-binomial, replacing C(a,b) with C(a-1,b).
            d += tr * weight * (alpha[h] - beta[h]) / alpha[h];
            for j in 0..beta.len() {
                if beta[j] < alpha[j] {
                    beta[j] += 1;
                    k += step[j];
                    break;
                }
                k -= beta[j] * step[j];
                beta[j] = 0;
            }
        }
        if last {
            return Ok(d);
        }
        for i in 0..n {
            b[i * n + i] += &d;
        }
        adj.push(b);
    }
    Err(INVALID.into())
}
