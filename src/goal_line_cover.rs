//! Incidence bounds for covering a rectangular array by lines.
//! Validate the complete binary covering system before using geometry.
use super::selection::spend;
use super::{terms, Answer, Graph, Node, ResourceUsage, Result, PLAN_LIMIT};
use crate::goal::bits;

pub(in super::super) struct Board {
    h: usize,
    w: usize,
    lines: Vec<Vec<usize>>,
    work: usize,
}
fn neighborhood(i: usize, j: usize, w: usize) -> bool {
    let dx = (i / w).abs_diff(j / w);
    let dy = (i % w).abs_diff(j % w);
    dx == 0 || dy == 0 || dx == dy
}

impl Board {
    pub(in super::super) fn compile(g: &Graph) -> Option<Self> {
        let n = g.domains.len();
        if g.rows.len() != n || !g.binary_axes() {
            return None;
        }
        let mut allowance = PLAN_LIMIT;
        let target = terms(g, vec![(g.target, 1)], &mut allowance)?;
        if target.len() != n
            || !target
                .iter()
                .all(|&(i, c)| c == 1 && matches!(g.nodes[i], Node::Var(_)))
        {
            return None;
        }
        let mut rows = Vec::with_capacity(n);
        for &(a, op, b) in &g.rows {
            let (sign, required) = match op {
                ">=" => (1, 0),
                "<=" => (-1, 0),
                ">" => (1, 1),
                "<" => (-1, 1),
                _ => return None,
            };
            let mut vars = vec![];
            let mut level = required;
            for (id, c) in terms(g, vec![(a, sign), (b, -sign)], &mut allowance)? {
                match g.nodes[id] {
                    Node::Num(x) => level = i128::checked_sub(level, x.checked_mul(c)?)?,
                    Node::Var(i) if c >= 1 => vars.push(i),
                    _ => return None,
                }
            }
            if level != 1 {
                return None;
            }
            vars.sort_unstable();
            rows.push(vars);
        }
        rows.sort_unstable();
        let mut work = PLAN_LIMIT - allowance;
        for w in 3..=n / 3 {
            if n % w != 0 {
                continue;
            }
            let h = n / w;
            // Each occupied line costs at most two boundary slots.
            if 2 * (w + h) - 4 > 128 {
                continue;
            }
            work += n * n;
            let lines = (0..n)
                .map(|i| {
                    (0..n)
                        .filter(|&j| neighborhood(i, j, w))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            let mut compare = lines.clone();
            compare.sort_unstable();
            if compare == rows {
                return Some(Self { h, w, lines, work });
            }
        }
        None
    }
    pub(in super::super) fn minimum(
        &self,
        g: &Graph,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        let Self { h, w, .. } = *self;
        let n = h * w;
        spend(left, self.work)?;
        usage.table(512 * n + 64 * (h + w) + 8 * self.lines.iter().map(Vec::len).sum::<usize>())?;
        // k choices leave at least h-k and w-k empty lines. If two
        // remain on each axis, their outer rectangle has at least
        // 2(h+w-2k)-4 uncovered boundary sites. Each chosen point
        // reaches at most four of them through its two oblique lines.
        let mut k = (h + w - 2).div_ceil(4).min(h.min(w) - 1);
        let mut witness = None;
        if k + 1 < h.min(w) && 4 * k == h + w - 2 {
            witness = self.tight(k, left)?;
            if witness.is_none() {
                k += 1
            }
        }
        let result = loop {
            if let Some(v) = witness {
                break v;
            }
            if k == h.min(w) {
                break (0..k).map(|i| i * w + i).collect();
            }
            if n <= u64::BITS as usize {
                let masks = self
                    .lines
                    .iter()
                    .map(|line| line.iter().fold(0u64, |m, &j| m | (1 << j)))
                    .collect::<Vec<_>>();
                let mut selected = vec![];
                if packed(&masks, u64::MAX >> (64 - n), k, &mut selected, left)? {
                    break selected;
                }
                k += 1;
                continue;
            }
            if let Some(v) = self.relocate(k, left)? {
                break v;
            }
            let mut selected = vec![];
            if self.complete(k, &mut vec![0; n], &mut selected, left)? {
                break selected;
            }
            k += 1;
        };
        spend(left, g.nodes.len() + g.rows.len())?;
        let mut x = vec![0; n];
        for i in result {
            x[i] = 1;
        }
        let mut regs = vec![0; g.nodes.len()];
        super::super::evaluate(&g.nodes, &x, &mut regs)?;
        if !g.holds(&regs) || regs[g.target] != k as i128 {
            return Err("invalid incidence cover".into());
        }
        Ok(Answer::Value {
            value: k.to_string(),
        })
    }
    // Equality forces distinct selected rows and columns, and exactly
    // four distinct boundary hits per selected point. Reflect either axis
    // so the smaller exterior margin comes first.
    fn tight(&self, k: usize, left: &mut usize) -> Result<Option<Vec<usize>>> {
        for top in 0..=k {
            for bottom in top + self.h - k - 1..self.h - top {
                for a in 0..=k {
                    for b in a + self.w - k - 1..self.w - a {
                        let frame = self.frame([top, bottom, a, b], left)?;
                        let mut chosen = vec![];
                        if frame.search(self, k, frame.full, &mut chosen, left)? {
                            return Ok(Some(chosen));
                        }
                    }
                }
            }
        }
        Ok(None)
    }
    fn frame(&self, [top, bottom, a, b]: [usize; 4], left: &mut usize) -> Result<Frame> {
        let Self { h, w, .. } = *self;
        let mut count = 0;
        let mut fresh = || {
            count += 1;
            1u128 << (count - 1)
        };
        let mut site = vec![0u128; h * w];
        let mut border = vec![];
        spend(left, h * w)?;
        for r in top..=bottom {
            for c in a..=b {
                if r == top || r == bottom || c == a || c == b {
                    site[r * w + c] = fresh();
                    border.push((r, c));
                }
            }
        }
        // An internal row is either occupied, covering its two tokens
        // together, or empty and both its endpoints must be reached
        // diagonally. Every exterior row must be occupied. Likewise columns.
        let rows = (0..h)
            .map(|i| {
                if i < top || i > bottom {
                    fresh()
                } else if i == top || i == bottom {
                    0
                } else {
                    site[i * w + a] | site[i * w + b]
                }
            })
            .collect::<Vec<_>>();
        let cols = (0..w)
            .map(|j| {
                if j < a || j > b {
                    fresh()
                } else if j == a || j == b {
                    0
                } else {
                    site[top * w + j] | site[bottom * w + j]
                }
            })
            .collect::<Vec<_>>();
        let full = u128::MAX >> (128 - count);
        let mut f = Frame {
            full,
            options: vec![vec![]; count],
            masks: vec![0; h * w],
        };
        for (i, &r) in rows.iter().enumerate() {
            if r == 0 {
                continue;
            }
            for (j, &c) in cols.iter().enumerate() {
                if c == 0 {
                    continue;
                }
                spend(left, border.len())?;
                let mut hits = 0;
                for &(x, y) in &border {
                    if x.abs_diff(i) == y.abs_diff(j) {
                        hits |= site[x * w + y];
                    }
                }
                if hits.count_ones() == 4 {
                    let s = r | c | hits;
                    f.masks[i * w + j] = s;
                    for p in bits(s) {
                        f.options[p].push(i * w + j)
                    }
                }
            }
        }
        Ok(f)
    }
    // A constructive search only. Failed restarts are never exclusions.
    fn relocate(&self, k: usize, left: &mut usize) -> Result<Option<Vec<usize>>> {
        let lines = &self.lines;
        let n = lines.len();
        let mut seed = 1u64;
        let mut pick = |range: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize % range
        };
        let mut gain = vec![0isize; n];
        let mut unique = vec![];
        // Try one restart per available site before complete branching.
        for _ in 0..n {
            spend(left, n * k)?;
            let mut pop = vec![0usize; n];
            let mut chosen = (0..k).map(|_| pick(n)).collect::<Vec<_>>();
            for &a in &chosen {
                for &i in &lines[a] {
                    pop[i] += 1;
                }
            }
            let (mut last, mut stale, mut low) = (k, 0, n);
            for _ in 0..2 * n {
                spend(left, n)?;
                let (mut missed, mut target) = (0, 0);
                for (i, &v) in pop.iter().enumerate() {
                    if v == 0 {
                        missed += 1;
                        if pick(missed) == 0 {
                            target = i;
                        }
                    }
                }
                if missed == 0 {
                    return Ok(Some(chosen));
                }
                if missed < low {
                    low = missed;
                    stale = 0;
                }
                stale += 1;
                let choices = &lines[target];
                let (mut index, mut dest) = (0, 0);
                if stale > 2 * k {
                    stale = 0;
                    index = pick(k);
                    dest = choices[pick(choices.len())];
                } else {
                    let mut best = isize::MAX;
                    let mut ties = 0;
                    for &a in choices {
                        spend(left, lines[a].len())?;
                        gain[a] = lines[a].iter().filter(|&&v| pop[v] == 0).count() as isize;
                    }
                    for (j, &v) in chosen.iter().enumerate() {
                        if j == last && k > 1 {
                            continue;
                        }
                        unique.clear();
                        unique.extend(lines[v].iter().copied().filter(|&i| pop[i] == 1));
                        spend(left, lines[v].len() + choices.len() * (unique.len() + 1))?;
                        for &a in choices {
                            let loss = unique
                                .iter()
                                .filter(|&&i| !neighborhood(a, i, self.w))
                                .count();
                            let change = loss as isize - gain[a];
                            if change < best {
                                best = change;
                                ties = 0;
                            }
                            if change == best {
                                ties += 1;
                                if pick(ties) == 0 {
                                    index = j;
                                    dest = a;
                                }
                            }
                        }
                    }
                }
                for &i in &lines[chosen[index]] {
                    pop[i] -= 1;
                }
                chosen[index] = dest;
                last = index;
                for &i in &lines[dest] {
                    pop[i] += 1;
                }
            }
        }
        Ok(None)
    }
    // A solution must include at least one incident choice for the
    // selected missing point. Only complete branch exhaustion can
    // increase the lower bound.
    fn complete(
        &self,
        k: usize,
        pop: &mut [usize],
        selected: &mut Vec<usize>,
        left: &mut usize,
    ) -> Result<bool> {
        spend(left, pop.len())?;
        let Some((i, _)) = pop
            .iter()
            .enumerate()
            .filter(|(_, n)| **n == 0)
            .min_by_key(|(i, _)| self.lines[*i].len())
        else {
            return Ok(true);
        };
        if selected.len() == k {
            return Ok(false);
        }
        for &a in &self.lines[i] {
            spend(left, 2 * self.lines[a].len())?;
            for &j in &self.lines[a] {
                pop[j] += 1;
            }
            selected.push(a);
            if self.complete(k, pop, selected, left)? {
                return Ok(true);
            }
            selected.pop();
            for &j in &self.lines[a] {
                pop[j] -= 1;
            }
        }
        Ok(false)
    }
}

// Single-word instances branch directly on uncovered sites.
fn packed(
    masks: &[u64],
    need: u64,
    k: usize,
    chosen: &mut Vec<usize>,
    left: &mut usize,
) -> Result<bool> {
    spend(left, 1)?;
    if need == 0 {
        return Ok(true);
    }
    if chosen.len() == k {
        return Ok(false);
    }
    let i = need.trailing_zeros() as usize;
    for a in bits(masks[i].into()) {
        chosen.push(a);
        if packed(masks, need & !masks[a], k, chosen, left)? {
            return Ok(true);
        }
        chosen.pop();
    }
    Ok(false)
}

struct Frame {
    full: u128,
    options: Vec<Vec<usize>>,
    masks: Vec<u128>,
}
impl Frame {
    fn search(
        &self,
        board: &Board,
        k: usize,
        need: u128,
        chosen: &mut Vec<usize>,
        left: &mut usize,
    ) -> Result<bool> {
        if need == 0 {
            spend(left, k * board.lines.len())?;
            return Ok(chosen.len() == k
                && (0..board.lines.len())
                    .all(|i| chosen.iter().any(|&a| neighborhood(i, a, board.w))));
        }
        if chosen.len() == k {
            return Ok(false);
        }
        let (mut branch, mut min) = (0, usize::MAX);
        for p in bits(need) {
            let mut n = 0;
            spend(left, self.options[p].len() + 1)?;
            for &i in &self.options[p] {
                if self.masks[i] & !need == 0 {
                    n += 1;
                }
                if n == min {
                    break;
                }
            }
            if n == 0 {
                return Ok(false);
            }
            if n < min {
                min = n;
                branch = p;
            }
        }
        for &i in &self.options[branch] {
            let s = self.masks[i];
            if s & !need == 0 {
                chosen.push(i);
                if self.search(board, k, need ^ s, chosen, left)? {
                    return Ok(true);
                }
                chosen.pop();
            }
        }
        Ok(false)
    }
}
