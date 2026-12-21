//! A finite ideal in a product of chains is a descending sequence
//! of ideals of one lower dimension. Condition on the second slice.
//! It has at most half the total size, and separates the free head
//! with a floor from a tail with a ceiling.
use super::{HashMap, Meter, Result};
use std::rc::Rc;
type Poly = Rc<[u128]>;
const WIDTH: &str = "partition count exceeds representation";
type Id = usize;
type Shape = Vec<Id>;
struct Levels {
    part: Vec<Vec<u8>>,
    weight: Vec<usize>,
    below: Vec<Vec<Id>>,
    above: Vec<Vec<Id>>,
}
fn generate(row: &mut Vec<u8>, bounds: &[u8], left: usize, out: &mut Vec<Vec<u8>>) {
    out.push(row.clone());
    if let Some(&v) = bounds.get(row.len()) {
        for j in 1..=left
            .min(v as usize)
            .min(row.last().copied().unwrap_or(u8::MAX) as usize)
        {
            row.push(j as u8);
            generate(row, bounds, left - j, out);
            row.pop();
        }
    }
}
impl Levels {
    fn new(n: usize, m: &mut Meter) -> Result<Self> {
        let mut sizes = vec![0usize; n + 1];
        sizes[0] = 1;
        for i in 1..=n {
            for j in i..=n {
                sizes[j] = sizes[j].checked_add(sizes[j - i]).ok_or(WIDTH)?;
            }
        }
        let total = sizes
            .into_iter()
            .try_fold(0usize, usize::checked_add)
            .ok_or(WIDTH)?;
        m.reserve(total.checked_mul(256).ok_or(WIDTH)?)?;
        m.spend(total)?;
        let mut part = Vec::new();
        part.try_reserve_exact(total).map_err(|_| WIDTH)?;
        generate(&mut vec![], &vec![n as u8; n], n, &mut part);
        let size = |a: &Vec<u8>| a.iter().map(|&x| x as usize).sum::<usize>();
        part.sort_by_key(size);

        let weight = part.iter().map(size).collect();
        let indices = part
            .iter()
            .enumerate()
            .map(|(i, p)| (p, i))
            .collect::<HashMap<_, _>>();
        let mut below = vec![vec![]; part.len()];
        let mut above = below.clone();
        for (i, p) in part.iter().enumerate() {
            let mut list = vec![];
            generate(&mut vec![], p, n, &mut list);
            m.spend(list.len() * (p.len() + 1))?;
            m.reserve(list.len() * 32)?;
            for s in list {
                let j = indices[&s];
                below[i].push(j);
                above[j].push(i);
            }
            below[i].sort_unstable();
        }
        Ok(Self {
            part,
            weight,
            above,
            below,
        })
    }
}
#[derive(Default)]
struct Cache {
    plane: HashMap<Shape, Poly>,
    chain: HashMap<Shape, Poly>,
    top: HashMap<Vec<u8>, Poly>,
}
fn add(a: &mut [u128], v: &[u128], shift: usize, m: &mut Meter) -> Result<()> {
    m.spend(a.len() - shift)?;
    for (x, y) in a[shift..].iter_mut().zip(v) {
        *x = x.checked_add(*y).ok_or(WIDTH)?;
    }
    Ok(())
}
fn store<K: Eq + std::hash::Hash>(
    dict: &mut HashMap<K, Poly>,
    key: K,
    v: Vec<u128>,
    m: &mut Meter,
) -> Result<Poly> {
    let ans: Poly = v.into();
    let old = dict.insert(key, ans.clone());
    if let Some(x) = old {
        m.reserve(16 * (ans.len() - x.len()))?
    } else {
        m.reserve(192 + 16 * ans.len())?
    }
    Ok(ans)
}
// Ordinary partitions above a floor, counted by excess.
fn upper(floor: &[u8], cap: u8, k: usize, c: &mut Cache, m: &mut Meter) -> Result<Poly> {
    let mut key = vec![cap];
    key.extend_from_slice(floor);
    if let Some(x) = c.top.get(&key) {
        if x.len() > k {
            return Ok(x.clone());
        }
    }
    let mut v = vec![0u128; k + 1];
    let base = floor.first().copied().unwrap_or(0);
    if base == 0 {
        v[0] = 1
    }
    for x in 1.max(base)..=cap.min(base.saturating_add(k as u8)) {
        let cost = (x - base) as usize;
        let sub = upper(floor.get(1..).unwrap_or_default(), x, k - cost, c, m)?;
        add(&mut v, &sub, cost, m)?;
    }
    store(&mut c.top, key, v, m)
}
// Descending chain of ordinary partitions, ceiling q and floors f.
fn chain(q: Id, f: &[Id], k: usize, u: &Levels, c: &mut Cache, m: &mut Meter) -> Result<Poly> {
    let mut key = vec![q];
    key.extend_from_slice(f);
    if let Some(x) = c.chain.get(&key) {
        if x.len() > k {
            return Ok(x.clone());
        }
    }
    let mut v = vec![0u128; k + 1];
    let lo = f.first().copied().unwrap_or(0);
    if lo == 0 {
        v[0] = 1
    }
    for &x in &u.below[q][1..] {
        let w = u.weight[x];
        if w > u.weight[lo] + k {
            break;
        }
        m.spend(1)?;
        if w < u.weight[lo]
            || (x == q && lo == 0)
            || (lo != 0 && u.below[x].binary_search(&lo).is_err())
        {
            continue;
        }
        let shift = w - u.weight[lo];
        let sub = chain(x, f.get(1..).unwrap_or_default(), k - shift, u, c, m)?;
        add(&mut v, &sub, shift, m)?;
    }
    if lo == 0 && q != 0 {
        for j in u.weight[q]..=k {
            v[j] = v[j].checked_add(v[j - u.weight[q]]).ok_or(WIDTH)?;
        }
    }
    store(&mut c.chain, key, v, m)
}
fn subshapes(
    prefix: &mut Shape,
    cap: &[Id],
    k: usize,
    u: &Levels,
    m: &mut Meter,
    visit: &mut impl FnMut(&[Id], usize, &mut Meter) -> Result<()>,
) -> Result<()> {
    let i = prefix.len();
    if i == cap.len() {
        return Ok(());
    }
    let high = cap[i];
    let prev = prefix.last().copied().unwrap_or(high);
    let (a, b) = if u.below[high].len() < u.below[prev].len() {
        (high, prev)
    } else {
        (prev, high)
    };
    for &v in &u.below[a][1..] {
        if u.weight[v] > k {
            break;
        }
        m.spend(1)?;
        if a != b && u.below[b].binary_search(&v).is_err() {
            continue;
        }
        prefix.push(v);
        let rest = k - u.weight[v];
        visit(prefix, rest, m)?;
        subshapes(prefix, cap, rest, u, m, visit)?;
        prefix.pop();
    }
    Ok(())
}
// Descending chains of planes under q. Separate an initial copy
// of q from strict decreases, then sum its geometric factor.
fn plane(q: &[Id], k: usize, u: &Levels, c: &mut Cache, m: &mut Meter, keep: bool) -> Result<Poly> {
    if let Some(x) = c.plane.get(q) {
        if x.len() > k {
            return Ok(x.clone());
        }
    }
    let mut v = vec![0u128; k + 1];
    v[0] = 1;
    let size = q.iter().map(|&x| u.weight[x]).sum::<usize>();
    subshapes(&mut vec![], q, k, u, m, &mut |x, rest, m| {
        if x != q {
            let sub = plane(x, rest, u, c, m, true)?;
            add(&mut v, &sub, k - rest, m)?;
        }
        Ok(())
    })?;
    if size > 0 {
        for j in size..=k {
            v[j] = v[j].checked_add(v[j - size]).ok_or(WIDTH)?
        }
    }
    if keep {
        store(&mut c.plane, q.to_vec(), v, m)
    } else {
        Ok(v.into())
    }
}
// B is the second plane. Its excess budget e excludes two copies
// of B. The second row y of the head contains B[1]. The first row
// must contain both y and B[0]. Their pointwise maximum is the entire
// interface to the first row. The three remaining series are independent.
fn term(b: &[Id], e: usize, u: &Levels, c: &mut Cache, m: &mut Meter) -> Result<u128> {
    let t = plane(b, e, u, c, m, false)?;
    let p = b.first().copied().unwrap_or(0);
    let q = b.get(1).copied().unwrap_or(0);
    let rest = b.get(2..).unwrap_or_default();
    let mut total = 0u128;
    for &y in &u.above[q] {
        let excess = u.weight[y] - u.weight[q];
        if excess + (u.weight[y].saturating_sub(u.weight[p])) > e {
            break;
        }
        let mut mu = u.part[p].clone();
        mu.resize(mu.len().max(u.part[y].len()), 0);
        let mut cost = excess;
        m.spend(1 + mu.len())?;
        for (v, &j) in mu.iter_mut().zip(&u.part[y]) {
            if *v < j {
                cost += (j - *v) as usize;
                *v = j;
            }
        }
        if cost > e {
            continue;
        }
        let k = e - cost;
        let x = upper(&mu, u8::MAX, k, c, m)?;
        let z = chain(y, rest, k, u, c, m)?;
        m.spend((k + 1) * (k + 2) / 2)?;
        for j in 0..=k {
            let mut w = 0u128;
            for i in 0..=j {
                w = w
                    .checked_add(x[i].checked_mul(z[j - i]).ok_or(WIDTH)?)
                    .ok_or(WIDTH)?
            }
            total = total
                .checked_add(w.checked_mul(t[k - j]).ok_or(WIDTH)?)
                .ok_or(WIDTH)?;
        }
    }
    Ok(total)
}
pub(super) fn count(d: usize, n: usize, m: &mut Meter) -> Result<u128> {
    m.spend(n + 1)?;
    if d == 1 {
        return Ok(1);
    }
    if d == 2 {
        return Ok(upper(&[], u8::MAX, n, &mut Cache::default(), m)?[n]);
    }
    let u = Levels::new(n / 2, m)?;
    let mut cache = Cache::default();
    let mut total = term(&[], n, &u, &mut cache, m)?;
    if d == 3 {
        return Ok(total);
    }
    // Order the three bounding lengths of the middle slice.
    // Equal lengths may still give different shapes. Enumerate all
    // of those and restore only the distinct orders of lengths.
    for i in 1..u.part.len() {
        let h = u.part[i].len();
        let w = u.part[i][0] as usize;
        if h > w {
            continue;
        }
        let cap = vec![i; h - 1];
        let z = n / 2 - u.weight[i];
        let mut visit = |tail: &[Id], k: usize, m: &mut Meter| -> Result<()> {
            let mut b = vec![i];
            b.extend_from_slice(tail);
            let d = b.len();
            let sym = if d == w {
                1
            } else if d == h || w == h {
                3
            } else {
                6
            };

            total = total
                .checked_add(
                    term(&b, n % 2 + 2 * k, &u, &mut cache, m)?
                        .checked_mul(sym)
                        .ok_or(WIDTH)?,
                )
                .ok_or(WIDTH)?;
            Ok(())
        };
        visit(&[], z, m)?;
        subshapes(&mut vec![], &cap, z, &u, m, &mut visit)?;
    }
    Ok(total)
}
