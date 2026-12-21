//! Connected orientable cellular maps. Rooted counts use the
//! Carrell-Chapuy recurrence. Remove the root by the cyclic orbifold
//! formula of Mednykh and Nedela, including reversed edges.
use super::{choose, Int, Maps, Meter, One, Result, Zero};
use num_integer::Integer;

fn rooted(edges: usize, g: usize, m: &mut Meter) -> Result<Vec<Vec<Int>>> {
    m.reserve((edges + 1) * (g + 1) * size_of::<Int>())?;
    m.spend((edges + 1) * (g + 1))?;
    let mut q = vec![vec![Int::zero(); g + 1]; edges + 1];
    q[0][0] = Int::one();
    for n in 1..=edges {
        for h in 0..=g.min(n / 2) {
            m.spend(n * (h + 1))?;
            let mut v = &q[n - 1][h] * (8 * n - 4);
            if h != 0 {
                v += &q[n - 2][h - 1] * ((2 * n - 3) * (n - 1) * (2 * n - 1));
            }
            for k in 1..n {
                let l = n - k;
                for i in 0..=h {
                    v += &q[k - 1][i] * &q[l - 1][h - i] * (3 * (2 * k - 1) * (2 * l - 1));
                }
            }
            q[n][h] = v / (n + 1);
        }
    }
    Ok(q)
}

// The cyclic action has order period. Restrict its monodromies to
// the subgroup of order d for Mobius inversion. A slot of residue x
// has branching defect (period/d)*(d-gcd(x,d)). Convolution counts
// choices at all vertices and faces without enumerating signatures.
fn branches(
    slots: usize,
    defect: usize,
    period: usize,
    d: usize,
    half: usize,
    m: &mut Meter,
) -> Result<Int> {
    if half > 0 && d % 2 != 0 {
        return Ok(Int::zero());
    }
    let scale = period / d;
    if defect % scale != 0 {
        return Ok(Int::zero());
    }
    let target = defect / scale;
    let states = (target + 1) * d;
    let before = m.live;
    m.reserve(2 * states * size_of::<Int>())?;
    m.spend(states)?;
    let mut v = vec![Int::zero(); states];
    v[0] = Int::one();
    let mut next = vec![Int::zero(); states];
    for _ in 0..slots {
        m.spend(states)?;
        next.fill(Int::zero());
        for (i, c) in v.iter().enumerate() {
            if c.is_zero() {
                continue;
            }
            m.spend(d)?;
            for x in 0..d {
                let k = i / d + d - x.gcd(&d);
                if k <= target {
                    next[k * d + (i % d + x) % d] += c;
                }
            }
        }
        std::mem::swap(&mut v, &mut next);
    }
    m.live = before;
    Ok(v[target * d + (half % 2) * (d / 2)].clone())
}

pub(super) fn unrooted(s: &Maps, m: &mut Meter) -> Result<Int> {
    let (n, g) = (s.edges as usize, s.genus as usize);
    if n < 2 * g {
        return Ok(Int::zero());
    }
    let q = rooted(n, g, m)?;
    let mut total = Int::zero();
    for period in 1..=2 * n {
        if 2 * n % period != 0 {
            continue;
        }
        let darts = 2 * n / period;
        // An edge reversed by the action leaves one dangling dart and
        // requires a cone of order two. All others leave two darts.
        for (h, _) in q[n].iter().enumerate() {
            if 2 * g + 2 * period < 2 + 2 * h * period {
                break;
            }
            let delta = 2 * g + 2 * period - 2 - 2 * h * period;
            for half in (darts % 2..=darts).step_by(2) {
                if half != 0 && (period % 2 != 0 || delta < half * period / 2) {
                    break;
                }
                let edges = (darts - half) / 2;
                if edges < 2 * h {
                    break;
                }
                let slots = edges + 2 - 2 * h;
                let defect = delta - half * period / 2;
                let mut epi = Int::zero();
                for d in 1..=period {
                    if period % d != 0 {
                        continue;
                    }
                    m.spend(1)?;
                    let mu = super::mobius(period / d);
                    if mu == 0 {
                        continue;
                    }
                    // The 2h handle generators are unrestricted.
                    let count = branches(slots, defect, period, d, half, m)?;
                    epi += count * Int::from(d).pow(2 * h as u32) * mu;
                }
                total += epi * choose(darts, half) * &q[edges][h];
            }
        }
    }
    let denominator = 2 * n;
    if !(&total % denominator).is_zero() {
        return Err("nonintegral orbit count".into());
    }
    Ok(total / denominator)
}
