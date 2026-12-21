//! Project a torus character onto determinant powers by multiplying
//! by the Weyl alternant. Weights of a free Lie power come from the
//! multigraded Witt formula, and symmetric powers from a finite product.
use super::{fact, Int, Meter, Module, One, Result, Zero, INVALID};
#[path = "goal_weyl.rs"]
mod roots;

pub(super) fn validate(v: &Module) -> Result<()> {
    use Module::*;
    match v {
        Standard { sl: 2.. } => Ok(()),
        FreeLie { of, .. } if matches!(**of, Standard { .. }) => validate(of),
        TensorPower { of, .. } => match &**of {
            Irreducible { group, dimension } if *dimension > 0 => roots::cartan(group).map(|_| ()),
            Standard { .. } => validate(of),
            _ => Err(INVALID.into()),
        },
        HomogeneousFunctions { of, .. } if matches!(**of, Standard { .. }) => validate(of),
        HomogeneousFunctions { of, .. } if matches!(&**of,HomogeneousFunctions{of,..} if matches!(**of,Standard{..})) => {
            validate(of)
        }
        _ => Err(INVALID.into()),
    }
}

fn alternant(
    rank: usize,
    degree: usize,
    m: &mut Meter,
    mut coefficient: impl FnMut(&[usize], &mut Meter) -> Result<Int>,
) -> Result<Int> {
    if degree % rank != 0 {
        return Ok(Int::zero());
    }
    let mut total = Int::zero();
    let mut p = (0..rank).collect::<Vec<_>>();
    let mut weight = vec![0; rank];
    // Visit each permutation exactly once by transpositions.
    let mut schedule = vec![0; rank];
    let mut positive = true;
    loop {
        m.spend(rank)?;
        if p.iter().enumerate().all(|(i, &a)| a <= degree / rank + i) {
            for (i, &a) in p.iter().enumerate() {
                weight[i] = degree / rank + i - a;
            }
            let value = coefficient(&weight, m)?;
            if positive {
                total += value;
            } else {
                total -= value;
            }
        }
        let mut i = 1;
        while i < rank && schedule[i] == i {
            schedule[i] = 0;
            i += 1;
        }
        if i == rank {
            break;
        }
        p.swap(i, if i % 2 == 0 { 0 } else { schedule[i] });
        positive = !positive;
        schedule[i] += 1;
    }
    Ok(total)
}
fn mobius(mut n: usize) -> i32 {
    let mut sign = 1;
    let mut p = 2;
    while p * p <= n {
        if n % p == 0 {
            n /= p;
            if n % p == 0 {
                return 0;
            }
            sign = -sign;
        }
        p += 1;
    }
    if n == 1 {
        sign
    } else {
        -sign
    }
}
fn tensor(rank: usize, degree: usize, lie: bool, m: &mut Meter) -> Result<Int> {
    if degree == 0 {
        return Ok(Int::from(u8::from(!lie)));
    }
    alternant(rank, degree, m, |weight, m| {
        let mut total = Int::zero();
        let limit = if lie { degree } else { 1 };
        m.spend(limit)?;
        for d in 1..=limit {
            if degree % d != 0 || weight.iter().any(|a| a % d != 0) {
                continue;
            }
            m.spend(2 * degree / d)?;
            let sign = mobius(d);
            if sign != 0 {
                let denominator = weight.iter().map(|a| fact(a / d)).product::<Int>();
                total += sign * (fact(degree / d) / denominator);
            }
        }
        Ok(if lie { total / degree } else { total })
    })
}

// Generate all monomials of a fixed degree. Complete the last coordinate.
fn weights(
    x: &mut [usize],
    i: usize,
    n: usize,
    visit: &mut impl FnMut(&[usize]) -> Result<()>,
) -> Result<()> {
    if i + 1 == x.len() {
        x[i] = n;
        return visit(x);
    }
    for a in 0..=n {
        x[i] = a;
        weights(x, i + 1, n - a, visit)?;
    }
    Ok(())
}

fn symmetric(rank: usize, n: usize, k: usize, m: &mut Meter) -> Result<Int> {
    if n * k == 0 {
        return Ok(Int::one());
    }
    if n * k % rank != 0 {
        return Ok(Int::zero());
    }
    let radix = n * k / rank + rank;
    let cells = radix.checked_pow(rank as u32).ok_or("weight table width")?;
    m.reserve(
        cells
            .checked_mul(size_of::<Int>())
            .ok_or("weight table size")?,
    )?;
    m.spend(cells)?;
    let address = |w: &[usize]| w.iter().rev().fold(0, |v, x| v * radix + x);
    let mut coefficients = vec![Int::zero(); cells];
    coefficients[0] = Int::one();
    let mut x = vec![0; rank];
    let mut digits = vec![0; rank];
    // For each weight w multiply by 1/(1-z^w) in increasing address
    // order. Total weight fixes the outer degree, so no degree axis
    // is needed. Truncation keeps all permuted alternant targets.
    weights(&mut x, 0, k, &mut |w| {
        m.spend(1)?;
        if w.iter().any(|&a| a >= radix) {
            return Ok(());
        }
        let delta = address(w);
        m.spend(w.iter().map(|&a| radix - a).product())?;
        let mut src = 0;
        digits.fill(0);
        loop {
            if !coefficients[src].is_zero() {
                let (lo, hi) = coefficients.split_at_mut(src + delta);
                hi[0] += &lo[src];
            }
            let mut stride = 1;
            let mut i = 0;
            while i < rank && digits[i] + w[i] + 1 == radix {
                src -= digits[i] * stride;
                digits[i] = 0;
                stride *= radix;
                i += 1;
            }
            if i == rank {
                break;
            }
            digits[i] += 1;
            src += stride;
        }
        Ok(())
    })?;
    alternant(rank, n * k, m, |w, _| Ok(coefficients[address(w)].clone()))
}

pub(super) fn fixed(v: &Module, m: &mut Meter) -> Result<Int> {
    use Module::*;
    match v {
        Standard { .. } => Ok(Int::zero()),
        TensorPower { degree, of } => match &**of {
            Standard { sl } => tensor(*sl as usize, *degree as usize, false, m),
            Irreducible { group, dimension } => roots::power(group, *dimension, *degree, m),
            _ => Err(INVALID.into()),
        },
        FreeLie { degree, of } => match **of {
            Standard { sl } => tensor(sl as usize, *degree as usize, true, m),
            _ => Err(INVALID.into()),
        },
        HomogeneousFunctions { degree, of } => match &**of {
            Standard { .. } => Ok(Int::from(u8::from(*degree == 0))),
            HomogeneousFunctions { degree: k, of } => match **of {
                Standard { sl } => symmetric(sl as usize, *degree as usize, *k as usize, m),
                _ => Err(INVALID.into()),
            },
            _ => Err(INVALID.into()),
        },
        _ => Err(INVALID.into()),
    }
}
