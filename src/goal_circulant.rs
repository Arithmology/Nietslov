//! Extremal vertex selections on a cyclic group. Prove edge orbits
//! directly from the supplied relation before quotienting the search.
use super::{Answer, Meter, Result, INVALID};
use num_integer::Integer;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub(super) const PREFIX: &str = "Cyclic selection ";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub domain: Domain,
    pub constraints: [Relation; 1],
    pub maximum: Size,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    pub vertex_sets: VertexSets,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct VertexSets {
    pub cayley: Cyclic,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cyclic {
    pub cyclic: u16,
    pub differences: Differences,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged)]
pub enum Differences {
    List(Vec<i32>),
    Powers(Powers),
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Powers {
    NonzeroSquares,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Clique,
    Independent,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Size,
}

impl Objective {
    fn relation(&self) -> Result<Vec<bool>> {
        let g = &self.domain.vertex_sets.cayley;
        let n = g.cyclic as usize;
        if n == 0 {
            return Err(INVALID.into());
        }
        let mut d = vec![false; n];
        match &g.differences {
            Differences::List(a) => {
                for &x in a {
                    d[x.rem_euclid(n as i32) as usize] = true;
                }
            }
            Differences::Powers(Powers::NonzeroSquares) => {
                for x in 1..n {
                    d[x * x % n] = true;
                }
                d[0] = false;
            }
        }
        if d[0] || (1..n).any(|x| d[x] != d[n - x]) {
            return Err("expected symmetric loop-free differences".into());
        }
        if self.constraints[0] == Relation::Independent {
            for t in &mut d[1..] {
                *t = !*t;
            }
        }
        Ok(d)
    }
    pub(super) fn compile(&self) -> Result<String> {
        self.relation()?;
        Ok(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Answer> {
        let d = self.relation()?;
        let n = d.len();
        m.reserve(42 * n)?;
        m.spend(n)?;
        let mut chosen = vec![0];
        let diffs = (1..n).filter(|&x| d[x]).collect::<Vec<_>>();
        let mut seen = vec![false; n];
        let mut units = vec![];
        for a in 1..n {
            m.spend(1)?;
            if a.gcd(&n) == 1 {
                m.spend(diffs.len())?;
                if diffs.iter().all(|&x| d[a * x % n]) {
                    units.push(a);
                }
            }
        }
        for &x in &diffs {
            if seen[x] {
                continue;
            }
            // Translate the first vertex to zero. A unit stabilizing
            // the entire relation takes this edge to another valid anchor.
            m.spend(units.len() + diffs.len())?;
            for &a in &units {
                seen[a * x % n] = true
            }
            let common = diffs
                .iter()
                .copied()
                .filter(|&y| d[(y + n - x) % n])
                .collect::<Vec<_>>();
            if common.len() + 2 <= chosen.len() {
                continue;
            }
            let base = m.live;
            let local = maximum(&common, &d, chosen.len().saturating_sub(2), m)?;
            if local.len() + 2 > chosen.len() {
                chosen = vec![0, x];
                chosen.extend(local.into_iter().map(|j| common[j]));
            }
            m.live = base;
        }
        m.spend(chosen.len() * chosen.len())?;
        for (i, &x) in chosen.iter().enumerate() {
            if chosen[..i].iter().any(|&y| !d[(y + n - x) % n]) {
                return Err("invalid cyclic selection".into());
            }
        }
        Ok(Answer::Value {
            value: chosen.len().to_string(),
        })
    }
}

// Independent color classes bound every prefix. Keep an explicit
// stack so the call depth does not depend on the clique size.
struct Frame {
    candidates: Vec<u64>,
    order: Vec<(usize, usize)>,
    bytes: usize,
}

fn frame(candidates: Vec<u64>, adjacent: &[Vec<u64>], m: &mut Meter) -> Result<Frame> {
    let size = candidates
        .iter()
        .map(|u| u.count_ones() as usize)
        .sum::<usize>();
    let bytes = 160 + 24 * candidates.len() + size * 16;
    m.reserve(bytes)?;
    m.spend(1 + size * (1 + candidates.len()))?;
    let mut order = Vec::with_capacity(size);
    let mut left = candidates.clone();
    let mut free = left.clone();
    let mut color = 0;
    while order.len() != size {
        color += 1;
        free.copy_from_slice(&left);
        for j in 0..free.len() {
            while free[j] != 0 {
                let b = free[j].trailing_zeros() as usize;
                let v = 64 * j + b;
                order.push((v, color));
                free[j] &= free[j] - 1;
                left[j] &= !(1 << b);
                for (u, y) in free[j..].iter_mut().zip(&adjacent[v][j..]) {
                    *u &= !*y;
                }
            }
        }
    }
    Ok(Frame {
        candidates,
        order,
        bytes,
    })
}

fn maximum(vertices: &[usize], d: &[bool], floor: usize, m: &mut Meter) -> Result<Vec<usize>> {
    let n = vertices.len();
    let words = n.div_ceil(64);
    m.reserve(n * (8 * words + 48))?;
    m.spend(n * n)?;
    let mut adjacent = vec![vec![0u64; words]; n];
    let mut all = vec![0u64; words];
    for (i, &x) in vertices.iter().enumerate() {
        all[i / 64] |= 1 << (i % 64);
        for (j, &y) in vertices.iter().enumerate() {
            if d[(x + d.len() - y) % d.len()] {
                adjacent[i][j / 64] |= 1 << (j % 64);
            }
        }
    }
    let mut best = vec![];
    let mut selected = vec![];
    let mut stack = vec![frame(all, &adjacent, m)?];
    while let Some(top) = stack.last_mut() {
        m.spend(1)?;
        if let Some((v, cap)) = top.order.pop() {
            if cap + selected.len() > floor.max(best.len()) {
                top.candidates[v / 64] &= !(1 << (v % 64));
                selected.push(v);
                if selected.len() > best.len() {
                    best.clone_from(&selected);
                }
                let next = top
                    .candidates
                    .iter()
                    .zip(&adjacent[v])
                    .map(|(x, y)| x & y)
                    .collect();
                stack.push(frame(next, &adjacent, m)?);
                continue;
            }
        }
        m.live -= top.bytes;
        stack.pop();
        selected.pop();
    }
    Ok(best)
}
