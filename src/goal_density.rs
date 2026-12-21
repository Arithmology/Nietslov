//! Integrate polynomial weights over unions of intervals. A squared
//! Vandermonde gives a moment determinant. Repeating each evaluation
//! column with its derivative gives the fourth power and a skew moment
//! Pfaffian. The common permutation factor cancels in the ratio.
use super::*;

pub(super) struct Plan<'a> {
    n: usize,
    full: (Q, Q),
    parts: Vec<(Q, Q)>,
    weight: &'a Weight,
}
impl<'a> Plan<'a> {
    pub(super) fn new(law: &'a Density, event: &Each) -> Result<Self> {
        let n = law.product.len();
        let mut support = law
            .product
            .iter()
            .map(|i| -> Result<_> { Ok((i.interval[0].exact()?, i.interval[1].exact()?)) });
        let (a, b) = support.next().ok_or(INVALID)??;
        if a >= b || !matches!(law.density.pair_difference_power, 0 | 2 | 4) {
            return Err(INVALID.into());
        }
        for p in support {
            let (c, d) = p?;
            if c != a || d != b {
                return Err(INVALID.into());
            }
        }
        for f in &law.density.each {
            if f.power == 0 {
                continue;
            }
            let [c, d] = f.linear;
            let linear = |x: &Q| x * Int::from(d) + Int::from(c);
            if (c == 0 && d == 0)
                || f.power % 2 == 1 && (linear(&a) < Q::zero() || linear(&b) < Q::zero())
            {
                return Err("density requires a nonnegative nonzero weight".into());
            }
        }
        let mut cuts = vec![];
        for [lo, hi] in &event.each_in {
            let (lo, hi) = (lo.exact()?, hi.exact()?);
            if lo > hi {
                return Err("reversed interval".into());
            }
            let (u, v) = (lo.max(a.clone()), hi.min(b.clone()));
            if u < v {
                cuts.push((u, v));
            }
        }
        cuts.sort_unstable();
        let mut parts: Vec<(Q, Q)> = vec![];
        for (u, v) in cuts {
            if let Some((_, right)) = parts.last_mut().filter(|(_, r)| *r >= u) {
                if v > *right {
                    *right = v;
                }
            } else {
                parts.push((u, v));
            }
        }
        Ok(Self {
            n,
            full: (a, b),
            parts,
            weight: &law.density,
        })
    }

    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Q> {
        if self.parts.is_empty() {
            return Ok(Q::zero());
        }
        let mut coeff = vec![Int::one()];
        for factor in &self.weight.each {
            let [a, b] = factor.linear;
            for _ in 0..factor.power {
                m.spend(coeff.len())?;
                m.reserve(std::mem::size_of::<Int>())?;
                coeff.push(Int::zero());
                for i in (1..coeff.len()).rev() {
                    coeff[i] = &coeff[i] * a + &coeff[i - 1] * b;
                }
                coeff[0] *= a;
            }
        }
        let beta = self.weight.pair_difference_power;
        let n = match beta {
            0 => 1,
            2 => self.n,
            _ => 2 * self.n,
        };
        let size = cells(n, m)?;
        let len = match beta {
            0 => 1,
            2 => 2 * n - 1,
            _ => 2 * n - 3,
        };
        let mut mass = |set: &[(Q, Q)]| -> Result<Q> {
            let start = m.live;
            let count = len + coeff.len() - 1;
            m.reserve(
                count
                    .checked_mul(2 * std::mem::size_of::<Q>())
                    .ok_or(WIDTH)?,
            )?;
            let mut moments = vec![Q::zero(); count];
            for (u, v) in set {
                m.spend(count)?;
                let (mut a, mut b) = (Q::one(), Q::one());
                for (i, t) in moments.iter_mut().enumerate() {
                    a *= u;
                    b *= v;
                    *t += (&b - &a) / Int::from(i + 1);
                }
            }
            let den = moments.iter().fold(Int::one(), |d, x| d.lcm(x.denom()));
            let scaled = moments
                .iter()
                .map(|x| x.numer() * (&den / x.denom()))
                .collect::<Vec<_>>();
            m.spend(len * coeff.len())?;
            let vals = scaled
                .windows(coeff.len())
                .map(|r| r.iter().zip(&coeff).map(|(x, y)| x * y).sum::<Int>())
                .collect::<Vec<_>>();
            m.live = start;
            if beta == 0 {
                return Ok(
                    Q::new(vals[0].clone(), den).pow(i32::try_from(self.n).map_err(|_| WIDTH)?)
                );
            }
            let mut matrix = vec![Int::zero(); size];
            for i in 0..n {
                if beta == 2 {
                    matrix[i * n..(i + 1) * n].clone_from_slice(&vals[i..i + n]);
                } else {
                    for j in i + 1..n {
                        matrix[i * n + j] = &vals[i + j - 1] * (j - i);
                    }
                }
            }
            let value = if beta == 2 {
                det(matrix, n, m)?
            } else {
                pfaffian(matrix, n, m)?
            };
            Ok(Q::new(value, den.pow(self.n as u32)))
        };
        let num = mass(&self.parts)?;
        let den = mass(std::slice::from_ref(&self.full))?;
        if den <= Q::zero() || num < Q::zero() || num > den {
            return Err("invalid mass".into());
        }
        Ok(num / den)
    }
}

// Each leading Pfaffian is a positive lower-dimensional mass. The
// skew Schur complement below stores numerators with a common scale.
fn pfaffian(mut a: Vec<Int>, n: usize, m: &mut Meter) -> Result<Int> {
    let mut d = Int::one();
    for k in (0..n).step_by(2) {
        let pivot = a[k * n + k + 1].clone();
        if pivot <= Int::zero() {
            return Err("nonpositive skew moment".into());
        }
        for i in k + 2..n {
            m.spend(n - i - 1)?;
            for j in i + 1..n {
                a[i * n + j] = divide(
                    &pivot * &a[i * n + j] - &a[k * n + i] * &a[(k + 1) * n + j]
                        + &a[k * n + j] * &a[(k + 1) * n + i],
                    &d,
                )?;
            }
        }
        d = pivot;
    }
    Ok(d)
}
