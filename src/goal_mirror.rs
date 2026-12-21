//! Genus-zero mirror theorem for smooth complete intersections of
//! Calabi-Yau dimension three. All series are truncated after the
//! requested coefficient. The coordinate change is unit triangular.
use super::{Coefficients, Int, Meter, One, Rational as Q, Result, Zero};
fn product(a: &[Q], b: &[Q]) -> Vec<Q> {
    (0..a.len())
        .map(|n| (0..=n).map(|k| &a[k] * &b[n - k]).sum())
        .collect()
}
fn quotient(a: &[Q], b: &[Q]) -> Vec<Q> {
    debug_assert!(b[0].is_one());
    let mut v = vec![a[0].clone()];
    for j in 1..a.len() {
        let x = (0..j).map(|i| &v[i] * &b[j - i]).sum::<Q>();
        v.push(&a[j] - x);
    }
    v
}

pub(super) fn coefficient(c: &Coefficients, m: &mut Meter) -> Result<Q> {
    let d = c.index as usize;
    let x = &c.given.gromov_witten;
    let n = 1 + x.projective_space as usize;
    m.spend((d + 1).pow(3) + d * n)?;
    m.reserve((d + 1) * size_of::<Q>() * 12)?;
    let degrees = x
        .hypersurfaces
        .iter()
        .map(|&v| v as usize)
        .collect::<Vec<_>>();
    let cup = degrees.iter().copied().map(Int::from).product::<Int>();
    let scale = degrees
        .iter()
        .map(|&v| Int::from(v).pow(v as u32))
        .product::<Int>();
    let mut period = vec![Q::one()];
    let mut log = vec![Q::zero()];
    let mut discriminant = vec![Q::from_integer(cup)];
    let mut correction = Q::zero();
    let mut a = Int::one();
    for j in 1..=d {
        for &v in &degrees {
            for i in v * (j - 1) + 1..=v * j {
                a *= i;
                correction += Q::new(v.into(), i.into());
            }
        }
        a /= Int::from(j).pow(n as u32);
        correction -= Q::new(n.into(), j.into());
        period.push(Q::from_integer(a.clone()));
        log.push(&correction * &a);
        discriminant.push(&discriminant[j - 1] * &scale);
    }
    // q=z exp(f), f=regular part of the logarithmic period / I_0.
    let f = quotient(&log, &period);
    let mut derivative = vec![Q::one()];
    let mut exp = vec![Q::one()];
    for j in 1..=d {
        derivative.push(&f[j] * Int::from(j));
        exp.push((1..=j).map(|k| &derivative[k] * &exp[j - k]).sum::<Q>() / Int::from(j));
    }
    // The Yukawa series in z equals cup/((1-Cz) I_0^2 (1+z f')^3).
    let mut y = discriminant;
    for b in [&period, &period, &derivative, &derivative, &derivative] {
        y = quotient(&y, b);
    }
    let mut power = exp.clone();
    let mut value = Q::zero();
    for i in 1..=d {
        // In the flat coordinate the coefficient is i^3 N_i.
        let coeff = y[i].clone();
        if d % i == 0 {
            let k = d / i;
            let scale = Q::from_integer(k.into()).pow(c.divisor_convolution.power as i32);
            value += &coeff * scale * Int::from(super::mobius(k)) / Int::from(i).pow(3);
        }
        for j in i + 1..=d {
            y[j] -= &coeff * &power[j - i];
        }
        if i < d {
            power.truncate(d - i);
            power = product(&power, &exp);
        }
    }
    Ok(value)
}
