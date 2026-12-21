//! Left multiplication by one transposition either cuts one cycle or
//! joins two. Counts refer to one fixed product, not to its whole class.
use super::{HashMap, Int, Meter, One, Result, Zero};
use std::collections::BTreeMap;

fn adjacent(p: &[u8]) -> BTreeMap<Vec<u8>, usize> {
    let mut terms = BTreeMap::new();
    for (i, &a) in p.iter().enumerate() {
        let mut rest = p.to_vec();
        rest.swap_remove(i);
        for b in 1..=a / 2 {
            let mut q = rest.clone();
            q.extend([b, a - b]);
            q.sort_unstable_by(|a, b| b.cmp(a));
            *terms.entry(q).or_default() += if b == a - b {
                a as usize / 2
            } else {
                a as usize
            };
        }
        for j in 0..i {
            let mut q = rest.clone();
            q[j] += a;
            q.sort_unstable_by(|a, b| b.cmp(a));
            *terms.entry(q).or_default() += a as usize * p[j] as usize;
        }
    }
    terms
}

type Series = Vec<Int>;
fn all(n: usize, k: usize, wanted: &mut BTreeMap<Vec<u8>, Series>, m: &mut Meter) -> Result<()> {
    let mut index = HashMap::from([(vec![1; n], 0usize)]);
    let mut nodes = vec![vec![1; n]];
    let mut edges = Vec::new();
    let live = m.live;
    let bytes = 2 * (n + size_of::<Vec<u8>>() + size_of::<Int>() + 2 * k);
    m.reserve(bytes)?;
    // Generate layers from the identity. Partition adjacency is reversible,
    // but the coefficients in the two directions need not agree.
    for _ in 0..k {
        let start = edges.len();
        let end = nodes.len();
        if start == end {
            break;
        }
        for i in start..end {
            m.spend(n * n)?;
            let mut row = vec![];
            for (p, c) in adjacent(&nodes[i]) {
                let j = if let Some(&j) = index.get(&p) {
                    j
                } else {
                    m.reserve(bytes)?;
                    let j = nodes.len();
                    nodes.push(p.clone());
                    index.insert(p, j);
                    j
                };
                m.reserve(size_of::<(usize, usize)>())?;
                row.push((j, c));
            }
            edges.push(row);
        }
    }
    for p in &nodes[edges.len()..] {
        m.spend(n * n)?;
        edges.push(
            adjacent(p)
                .into_iter()
                .filter_map(|(q, c)| index.get(&q).map(|&j| (j, c)))
                .collect::<Vec<_>>(),
        );
        m.reserve(edges.last().unwrap().len() * size_of::<(usize, usize)>())?;
    }
    let mut prev = vec![Int::zero(); nodes.len()];
    let mut next = prev.clone();
    prev[0] = Int::one();
    let mut requests = wanted
        .iter_mut()
        .filter_map(|(a, v)| index.get(a).map(|&j| (j, v)))
        .collect::<Vec<_>>();
    for step in 0..=k {
        if step != 0 {
            for (i, row) in edges.iter().enumerate() {
                let dist = n - nodes[i].len();
                if dist > step || (step - dist) % 2 == 1 {
                    next[i].set_zero();
                    continue;
                }
                m.spend(row.len() + 1)?;
                let mut v = Int::zero();
                for &(j, c) in row {
                    v += &prev[j] * c;
                }
                next[i] = v;
            }
            std::mem::swap(&mut prev, &mut next);
        }
        for (j, out) in &mut requests {
            out[step] = prev[*j].clone();
        }
    }
    m.live = live;
    Ok(())
}

pub(super) fn factor(p: Vec<u8>, k: usize, connected: bool, m: &mut Meter) -> Result<Int> {
    let n = super::size(&p);
    if k < n - p.len() || (k - (n - p.len())) % 2 == 1 || connected && k < n + p.len() - 2 {
        return Ok(Int::zero());
    }
    let mut wants = BTreeMap::<usize, BTreeMap<Vec<u8>, Series>>::new();
    let bytes = (k + 1) * (size_of::<Int>() + 2 * k);
    if !connected || p.len() == 1 {
        m.reserve(bytes)?;
        let mut v = BTreeMap::from([(p, vec![Int::zero(); k + 1])]);
        all(n, k, &mut v, m)?;
        return Ok(v.into_values().next().unwrap().pop().unwrap());
    }
    // Any orbit is a union of cycles. Keep cycles distinguishable even
    // when their lengths coincide. The first cycle anchors the component.
    let subsets = 1usize
        .checked_shl(p.len() as u32)
        .ok_or("subset index overflow")?;
    m.spend(subsets)?;
    m.reserve(
        subsets
            .checked_mul(32 + p.len())
            .ok_or("subset size overflow")?,
    )?;
    let mut shapes = Vec::with_capacity(subsets);
    for mask in 0..subsets {
        let q = (0..p.len())
            .filter(|&j| mask >> j & 1 == 1)
            .map(|j| p[j])
            .collect::<Vec<_>>();
        let s = super::size(&q);
        if s > 0 {
            if let std::collections::btree_map::Entry::Vacant(e) =
                wants.entry(s).or_default().entry(q.clone())
            {
                m.reserve(bytes)?;
                e.insert(vec![Int::zero(); k + 1]);
            }
        }
        shapes.push((s, q));
    }
    for (&s, queries) in &mut wants {
        all(s, k, queries, m)?;
    }
    let lookup = |mask: usize| &wants[&shapes[mask].0][&shapes[mask].1];
    let mut transitive = HashMap::<usize, Series>::new();
    for set in (1..subsets).step_by(2) {
        m.reserve(bytes)?;
        let mut total = lookup(set).clone();
        let mut rest = set - 1;
        while rest != 0 {
            let x = &transitive[&(set ^ rest)];
            let y = lookup(rest);
            m.spend((k + 1) * (k + 2) / 2)?;
            // Interleave the component and the unrestricted complement.
            for (t, v) in total.iter_mut().enumerate() {
                let mut ways = Int::one();
                for i in 0..=t {
                    if !x[i].is_zero() && !y[t - i].is_zero() {
                        *v -= &ways * &x[i] * &y[t - i];
                    }
                    ways = ways * (t - i) / (i + 1);
                }
            }
            rest = (rest - 1) & (set - 1);
        }
        if set == subsets - 1 {
            return Ok(total.pop().unwrap());
        }
        transitive.insert(set, total);
    }
    unreachable!()
}
