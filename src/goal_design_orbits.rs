//! Candidate configurations from finite reflection orbits and signed
//! incidence systems. Only an independent sharp bound can accept one.
use super::super::characters::cartan;
use super::{q, Answer, Design, Field, Meter, Result};
use num_integer::Integer;
use std::collections::{BTreeSet, HashMap};

// The finite simply laced systems and the fivefold edge use the ring
// Z[phi]. In fundamental coordinates the simple reflections are sparse.
type Coeff = [i64; 2];
fn orbit(
    n: usize,
    a: &[Vec<i64>],
    start: usize,
    five: bool,
    m: &mut Meter,
) -> Result<Option<Design>> {
    let d = a.len();
    let mut first = vec![[0, 0]; d];
    first[start] = [1, 0];
    let mut ids = HashMap::from([(first.clone(), 0)]);
    let mut queue = vec![first];
    let mut offsets = vec![[0i64; 2]];
    let mut parent = vec![(0, 0)];
    let mut transitions = vec![];
    while transitions.len() < queue.len() {
        let j = transitions.len();
        m.spend(d * d)?;
        let mut row = vec![];
        for i in 0..d {
            let mut u = queue[j].clone();
            let [x, y] = u[i];
            for (k, v) in u.iter_mut().enumerate() {
                if five && i + k == 1 {
                    v[0] += y;
                    v[1] += x + y;
                } else {
                    v[0] -= x * a[k][i];
                    v[1] -= y * a[k][i];
                }
            }
            if let Some(&v) = ids.get(&u) {
                row.push(v);
                continue;
            }
            if queue.len() == n {
                return Ok(None);
            }
            row.push(queue.len());
            ids.insert(u.clone(), queue.len());
            queue.push(u);
            parent.push((j, i));
            // Track the coefficient of alpha_start in lambda-w. It
            // equals the inner product of that difference with lambda.
            let mut diff = offsets[j];
            if start == i {
                diff[0] += x;
                diff[1] += y;
            }
            offsets.push(diff);
        }
        transitions.push(row);
        m.usage.table(m.live + queue.len() * (40 * d + 96))?;
    }
    if queue.len() != n {
        return Ok(None);
    }
    // The full orbit has zero centroid. Its mean offset gives the
    // squared length without a matrix inverse or any approximate roots.
    let to_field = |v: Coeff| Field(q(v[0]), q(v[1]));
    let sum = offsets
        .iter()
        .fold(Field::constant(0), |s, &v| s.add(&to_field(v)));
    let factor = sum.inverse()?.scale(&q(n));
    let mut levels = vec![];
    let mut keys = HashMap::new();
    let first = offsets
        .iter()
        .map(|&v| {
            *keys.entry(v).or_insert_with(|| {
                levels.push(Field::constant(1).sub(&factor.mul(&to_field(v))));
                levels.len() - 1
            })
        })
        .collect::<Vec<_>>();
    let mut gram = vec![first];
    m.spend(n * n)?;
    for (p, g) in parent.into_iter().skip(1) {
        // Reflect both arguments. Each row is a permutation of an
        // earlier row by the very generator that created its point.
        let row = transitions.iter().map(|t| gram[p][t[g]]).collect();
        gram.push(row);
    }
    Ok(Some(Design { levels, gram }))
}

pub(super) fn search(
    n: usize,
    d: usize,
    m: &mut Meter,
    prove: &mut impl FnMut(Design, &mut Meter) -> Result<Option<Answer>>,
) -> Result<Option<Answer>> {
    for name in ["A", "D", "E", "H"] {
        let five = name == "H";
        if five && !(2..=4).contains(&d) {
            continue;
        }
        let Ok(a) = cartan(&format!("{}{d}", if five { "A" } else { name })) else {
            continue;
        };
        for start in 0..d {
            if let Some(w) = orbit(n, &a, start, five, m)? {
                if let Some(v) = prove(w, m)? {
                    return Ok(Some(v));
                }
            }
        }
    }
    Ok(None)
}

fn signed(n: usize, d: usize, t: usize, blocks: &[u128]) -> Design {
    let levels = vec![
        Field::constant(1),
        Field::number(q(1) / q(t)),
        Field::number(-q(1) / q(t)),
    ];
    let mut gram = vec![vec![1; n]; n];
    for i in 0..n {
        gram[i][i] = 0;
        for j in 0..i {
            let positive = if i < d {
                true
            } else if j < d {
                (blocks[i - d] >> j) & 1 != 0
            } else {
                let diff = (blocks[i - d] ^ blocks[j - d]).count_ones() as usize;
                t * (t - 1) > 2 * diff
            };
            gram[i][j] = if positive { 1 } else { 2 };
            gram[j][i] = gram[i][j];
        }
    }
    Design { levels, gram }
}

pub(super) fn lines(n: usize, d: usize, m: &mut Meter) -> Result<Option<Design>> {
    if n <= d {
        let mut gram = vec![vec![1; n]; n];
        for (i, row) in gram.iter_mut().enumerate() {
            row[i] = 0;
        }
        return Ok(Some(Design {
            levels: vec![Field::constant(1), Field::constant(0)],
            gram,
        }));
    }
    if d > u128::BITS as usize {
        return Ok(None);
    }
    let t = ((n - 1) * d / (n - d)).isqrt();
    if t < 2 || t * t * (n - d) != (n - 1) * d || t * (t - 1) > d {
        return Ok(None);
    }
    // Take d independent lines with Gram ((t-1)I + J)/t. A new
    // line has a signed incidence vector s/t against this basis.
    // The inverse Gram gives ||s||_G=1 iff
    // (2k-d)^2 = (d-t(t-1))(d+t-1) for its support size k.
    let Some(k) = (0..=d / 2).find(|j| (d - 2 * j).pow(2) == (d - t * (t - 1)) * (d + t - 1))
    else {
        return Ok(None);
    };
    let units = (1..d)
        .filter(|a| a.gcd(&d) == 1)
        .map(|a| a * a % d)
        .collect::<BTreeSet<_>>();
    if (units.len() * d) % (n - d) != 0 {
        return Ok(None);
    }
    let mut support = (0..k).collect::<Vec<_>>();
    loop {
        let seed = support.iter().fold(0u128, |v, &i| v | 1 << i);
        let mut blocks = BTreeSet::new();
        // Affine permutations preserve Hamming distance. Transitivity
        // makes checking each distinct image against the seed sufficient.
        'images: for &a in &units {
            for b in 0..d {
                m.spend(k + 1)?;
                let other = support
                    .iter()
                    .fold(0u128, |v, &i| v | 1 << ((a * i + b) % d));
                let diff = (seed ^ other).count_ones() as usize;
                if diff != 0 && (t * (t - 1)).abs_diff(2 * diff) != t - 1 {
                    blocks.clear();
                    break 'images;
                }
                blocks.insert(other);
            }
        }
        if blocks.len() == n - d {
            return Ok(Some(signed(
                n,
                d,
                t,
                &blocks.into_iter().collect::<Vec<_>>(),
            )));
        }
        let Some(i) = (0..k).rev().find(|&j| support[j] < d - k + j) else {
            break;
        };
        support[i] += 1;
        for j in i + 1..k {
            support[j] = support[j - 1] + 1;
        }
    }
    Ok(None)
}
