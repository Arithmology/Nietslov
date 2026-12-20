//! Recover a permutation from incidence alone. A path through all
//! vertices and a transitive orientation have the same prefix operation.
use super::{Answer, Goal, Graph, ResourceUsage, Result, EXHAUSTED, OVERFLOW};
use crate::goal::bits;
use num_traits::ToPrimitive;
use std::collections::BTreeSet;

type Mask = u128;

pub(super) struct Order {
    costs: Vec<Vec<i128>>,
    requires: Vec<usize>,
    cycle: bool,
    arcs: Option<(Vec<Mask>, Vec<Mask>)>,
    constant: i128,
}

fn linear(g: &Graph, roots: &[(usize, i32)], left: &mut usize) -> Option<(Vec<i128>, i128)> {
    let mut row = g
        .form(roots, g.domains.len(), left)
        .ok()?
        .into_iter()
        .map(|q| q.is_integer().then(|| q.to_integer().to_i128()).flatten())
        .collect::<Option<Vec<_>>>()?;
    let constant = row.pop()?;
    Some((row, constant))
}

impl Order {
    pub(super) fn discover(
        g: &Graph,
        goal: Goal,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Option<Self>> {
        let m = g.domains.len();
        if !matches!(goal, Goal::Minimum | Goal::Maximum)
            || m > Mask::BITS as usize
            || !g.distinct.is_empty()
            || !g.binary_axes()
        {
            return Ok(None);
        }
        // Up to 16 vertices with one mask bit per unordered pair.
        let start = if g.witness { 3usize } else { 5 };
        let shape = (start..=16).find_map(|n| {
            if m == n * (n - 1) && g.rows.len() == 2 * n + (1 << n) - 2 {
                Some((n, true))
            } else if !g.witness
                && m == n * (n - 1) / 2
                && g.rows.len() >= n * (n - 1) * (n - 2) / 3
            {
                Some((n, false))
            } else {
                None
            }
        });
        let Some((n, cycle)) = shape else {
            return Ok(None);
        };
        usage.table(g.rows.len() * size_of::<(Mask, Mask)>())?;
        let Some((cost, constant)) = linear(g, &[(g.target, 1)], left) else {
            return Ok(None);
        };
        let mut order = Self {
            costs: vec![vec![0; n]; n],
            requires: vec![0; n],
            cycle,
            arcs: None,
            constant,
        };
        let recognized = if cycle {
            order.arcs(g, &cost, left)
        } else {
            order.pairs(g, &cost, left)
        };
        if recognized.is_none() {
            return Ok(None);
        }
        Ok(Some(order))
    }

    // The two complete partitions into one-choice sets are the two
    // colors of the intersection graph. A missing intersection is the
    // absent loop, identifying the two copies of the same vertex.
    fn arcs(&mut self, g: &Graph, cost: &[i128], left: &mut usize) -> Option<()> {
        let n = self.costs.len();
        let mut stars = vec![];
        let mut cuts = BTreeSet::new();
        for &(a, op, b) in &g.rows {
            let (r, c) = linear(g, &[(a, 1), (b, -1)], left)?;
            let mut mask = 0;
            for (i, &w) in r.iter().enumerate() {
                match w {
                    0 => (),
                    1 => mask |= 1u128 << i,
                    _ => return None,
                }
            }
            match (op, c) {
                ("=", -1) if mask.count_ones() as usize == n - 1 => stars.push(mask),
                (">=", -1) | (">", 0) => {
                    cuts.insert(mask);
                }
                _ => return None,
            }
        }
        if stars.len() != 2 * n || cuts.len() != (1 << n) - 2 {
            return None;
        }
        let mut color = vec![None; 2 * n];
        color[0] = Some(true);
        let mut todo = vec![0];
        while let Some(i) = todo.pop() {
            for j in 0..2 * n {
                if i == j || stars[i] & stars[j] == 0 {
                    continue;
                }
                let c = !color[i]?;
                if color[j].is_none() {
                    todo.push(j);
                    color[j] = Some(c);
                }
                if color[j] != Some(c) {
                    return None;
                }
            }
        }
        let side = |c| {
            stars
                .iter()
                .zip(&color)
                .filter_map(|(&s, &v)| (v == Some(c)).then_some(s))
                .collect::<Vec<_>>()
        };
        let out = side(true);
        let mut unmatched = side(false);
        if out.len() != n || unmatched.len() != n {
            return None;
        }
        let mut incoming = vec![];
        for &s in &out {
            let p = unmatched.iter().position(|&t| s & t == 0)?;
            incoming.push(unmatched.remove(p));
        }
        for (i, &s) in out.iter().enumerate() {
            for (j, &t) in incoming.iter().enumerate() {
                if i == j {
                    continue;
                }
                let e = s & t;
                if !e.is_power_of_two() {
                    return None;
                }
                self.costs[i][j] = cost[e.trailing_zeros() as usize];
            }
        }
        // Every proper nonempty subset must have an exit. Omitting
        // even one unchecked cut could change the feasible tours.
        for set in 1..(1usize << n) - 1 {
            *left = left.checked_sub(1)?;
            let (mut a, mut b) = (0, 0);
            for i in 0..n {
                if set >> i & 1 == 1 {
                    a |= out[i]
                } else {
                    b |= incoming[i]
                }
            }
            if !cuts.remove(&(a & b)) {
                return None;
            }
        }
        if g.witness {
            self.arcs = Some((out, incoming));
        }
        Some(())
    }

    fn pairs(&mut self, g: &Graph, cost: &[i128], left: &mut usize) -> Option<()> {
        let n = self.costs.len();
        let mut forbidden = BTreeSet::new();
        let mut fixed = vec![];
        for &(a, op, b) in &g.rows {
            let (row, c) = linear(g, &[(a, 1), (b, -1)], left)?;
            let (mut pos, mut neg) = (0u128, 0u128);
            for (i, &w) in row.iter().enumerate() {
                match w {
                    0 => (),
                    1 => pos |= 1 << i,
                    -1 => neg |= 1 << i,
                    _ => return None,
                }
            }
            let mask = pos | neg;
            if op == "=" && mask.is_power_of_two() {
                let value = match (pos != 0, c) {
                    (_, 0) => false,
                    (true, -1) | (false, 1) => true,
                    _ => return None,
                };
                fixed.push((mask.trailing_zeros() as usize, value));
                continue;
            }
            if mask.count_ones() != 3 {
                return None;
            }
            // A unit inequality excludes exactly its minimizing corner.
            let bad = match op {
                ">=" if c == i128::from(neg.count_ones()) - 1 => neg,
                "<=" if c == 1 - i128::from(pos.count_ones()) => pos,
                _ => return None,
            };
            forbidden.insert((mask, bad));
        }
        let ends = Self::orient(n, &forbidden)?;
        for (e, (a, b)) in ends.iter().enumerate() {
            self.costs[*a][*b] = cost[e];
        }
        for (i, value) in fixed {
            let (a, b) = ends[i];
            let (a, b) = if value { (a, b) } else { (b, a) };
            self.requires[b] |= 1 << a;
        }
        Some(())
    }

    // Directed triangle exclusions fix the orientation of every
    // unordered pair up to simultaneous reversal.
    pub(super) fn orient(
        n: usize,
        forbidden: &BTreeSet<(Mask, Mask)>,
    ) -> Option<Vec<(usize, usize)>> {
        let m = n * (n - 1) / 2;
        let mut neighbors = vec![0u128; m];
        for &(mask, _) in forbidden {
            for i in bits(mask) {
                neighbors[i] |= mask;
            }
        }
        if forbidden.len() != n * (n - 1) * (n - 2) / 3 {
            return None;
        }
        // In a triangle, the common neighbors of two edges outside
        // that triangle are all other edges at their common endpoint.
        let mut stars = BTreeSet::new();
        for &(mask, _) in forbidden {
            for i in bits(mask) {
                let pair = mask ^ (1 << i);
                let mut ids = bits(pair);
                let common = neighbors[ids.next()?] & neighbors[ids.next()?];
                stars.insert(pair | (common & !mask));
            }
        }
        if stars.len() != n {
            return None;
        }
        let mut edge = vec![vec![None; n]; n];
        let mut ends = vec![];
        for e in 0..m {
            let mut vertices = stars
                .iter()
                .enumerate()
                .filter(|(_, s)| *s >> e & 1 != 0)
                .map(|(i, _)| i);
            let (a, b) = (vertices.next()?, vertices.next()?);
            if vertices.next().is_some() || edge[a][b].is_some() {
                return None;
            }
            edge[a][b] = Some(e);
            edge[b][a] = Some(e);
            ends.push((a, b));
        }
        // Fix a global reversal. Propagate signs and require every
        // forbidden assignment to be exactly a directed triangle.
        let mut forward = vec![None; m];
        forward[0] = Some(true);
        // The first pass reaches every edge at the seed endpoints.
        // The second reaches all other edges. The last checks every
        // triple, including ones encountered before any sign was known.
        for pass in 0..3 {
            if pass == 2 && forward.iter().any(Option::is_none) {
                return None;
            }
            for &(mask, bad) in forbidden {
                let Some(i) = bits(mask).find(|&i| forward[i].is_some()) else {
                    continue;
                };
                let (mut a, mut b) = ends[i];
                if forward[i]? != (bad >> i & 1 != 0) {
                    std::mem::swap(&mut a, &mut b);
                }
                let j = bits(mask ^ (1 << i)).next()?;
                let (u, v) = ends[j];
                let c = if u == a || u == b { v } else { u };
                let mut actual = 1 << i;
                for (s, t) in [(b, c), (c, a)] {
                    let j = edge[s][t]?;
                    actual |= 1 << j;
                    let sign = (bad >> j & 1 != 0) == (s < t);
                    if forward[j].replace(sign).is_some_and(|x| x != sign) {
                        return None;
                    }
                }
                if actual != mask {
                    return None;
                }
            }
        }
        for (e, (a, b)) in ends.iter_mut().enumerate() {
            if !forward[e]? {
                std::mem::swap(a, b)
            }
        }
        Some(ends)
    }

    pub(super) fn optimize(
        &self,
        p: &super::Problem,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let goal = p.task;
        let n = self.costs.len();
        let width = if self.cycle { n } else { 1 };
        let full = (1usize << n) - 1;
        let size = (full + 1) * width;
        usage.table(size * size_of::<Option<i128>>())?;
        let mut paths = vec![None; size];
        let first = usize::from(self.cycle);
        paths[first * width] = Some(self.constant);
        let better = |a: i128, b: i128| {
            if goal == Goal::Minimum {
                a.min(b)
            } else {
                a.max(b)
            }
        };
        let mut answer = None;
        for mask in first..=full {
            for prev in 0..width {
                let Some(base) = paths[mask * width + prev] else {
                    continue;
                };
                if mask == full {
                    let v = base.checked_add(self.costs[prev][0]).ok_or(OVERFLOW)?;
                    answer = Some(answer.map_or(v, |a| better(a, v)));
                    continue;
                }
                for j in bits((full ^ mask) as Mask) {
                    *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
                    if self.requires[j] & !mask != 0 {
                        continue;
                    }
                    let mut v = base;
                    if self.cycle {
                        v = v.checked_add(self.costs[prev][j]).ok_or(OVERFLOW)?
                    } else {
                        for i in bits(mask as Mask) {
                            v = v.checked_add(self.costs[i][j]).ok_or(OVERFLOW)?
                        }
                    }
                    let idx = (mask | 1 << j) * width + if self.cycle { j } else { 0 };
                    paths[idx] = Some(paths[idx].map_or(v, |a| better(a, v)));
                }
            }
        }
        let value = answer.ok_or("empty conditioning space")?;
        if let Some((out, incoming)) = &self.arcs {
            // Recover an attaining cycle from tight transitions. Start at
            // the closing edge and walk back to the one-vertex path.
            let (mut mask, mut next, mut cost) = (full, 0, value);
            let mut x = vec![0; p.vars.len()];
            while mask != 0 {
                let mut found = None;
                for i in bits(mask as Mask) {
                    *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
                    if let Some(base) = paths[mask * width + i] {
                        if base.checked_add(self.costs[i][next]) == Some(cost) {
                            found = Some((i, base));
                            break;
                        }
                    }
                }
                let (i, base) = found.ok_or("missing optimal predecessor")?;
                let e = out[i] & incoming[next];
                x[e.trailing_zeros() as usize] = 1;
                cost = base;
                next = i;
                mask ^= 1 << i;
            }
            return Ok(super::assignment(p, value, &x, None));
        }
        Ok(Answer::Value {
            value: value.to_string(),
        })
    }
}
