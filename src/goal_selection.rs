//! Maximize a binary selection subject to requirements and exclusions.
use super::{Answer, Form, Graph, Node, ResourceUsage, Result, Term, EXHAUSTED};
use crate::goal::bits;

#[path = "goal_affine_caps.rs"]
mod caps;
#[path = "goal_interval_selection.rs"]
mod interval;
type Set = u128;

pub(super) fn spend(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    Ok(())
}

fn mask(g: &Graph, terms: &[Term]) -> Option<Set> {
    let mut s = 0;
    for &(i, c) in terms {
        let Node::Var(x) = g.nodes[i] else {
            return None;
        };
        if c != 1 || s & (1 << x) != 0 {
            return None;
        }
        s |= 1 << x;
    }
    Some(s)
}

pub(super) fn maximize(
    g: &Graph,
    forms: &[Form],
    target: &[Term],
    left: &mut usize,
    usage: &mut ResourceUsage,
) -> Option<Result<Answer>> {
    let n = g.domains.len();
    if n > 128 || target.len() != n || !g.binary_axes() {
        return None;
    }
    let all = mask(g, target)?;
    let mut graph = Choices {
        neighbors: vec![all; n],
        requirements: vec![],
        best: None,
    };
    let mut costs = Charges {
        rows: 0,
        pairs: vec![vec![]; n],
        groups: vec![],
    };
    let mut support: Vec<Set> = (0..n).map(|i| 1 << i).collect();
    for (i, s) in graph.neighbors.iter_mut().enumerate() {
        *s ^= 1 << i
    }
    let mut triples = vec![];
    let mut work = n;
    for form in forms {
        work += form.terms.len();
        let mut items = vec![];
        let mut sign = 0;
        let mut constant = 0;
        for &(i, c) in &form.terms {
            if let Node::Num(n) = g.nodes[i] {
                constant = n.checked_mul(c)?.checked_add(constant)?;
            } else {
                if !matches!(c, -1 | 1) || sign != 0 && sign != c {
                    return None;
                }
                sign = c;
                items.push((i, 1));
            }
        }
        let rhs = constant.checked_mul(-sign)?;
        let (upper, lower) = match (form.op, sign, rhs) {
            ("<=", 1, 2) | (">=", -1, 2) | ("<", 1, 3) | (">", -1, 3) if items.len() == 3 => {
                triples.push(mask(g, &items)?);
                continue;
            }
            ("<=", 1, 1) | (">=", -1, 1) | ("<", 1, 2) | (">", -1, 2) => (true, false),
            (">=", 1, 1) | ("<=", -1, 1) | (">", 1, 0) | ("<", -1, 0) => (false, true),
            ("=", 1 | -1, 1) => (true, true),
            _ => return None,
        };
        if let Some(set) = mask(g, &items) {
            if upper {
                for i in bits(set) {
                    graph.neighbors[i] &= !set
                }
            }
            if lower {
                graph.requirements.push(set)
            }
        } else if !lower && costs.rows < 128 {
            let row = 1 << costs.rows;
            costs.rows += 1;
            for (id, _) in items {
                let Node::Binary('*', a, b) = g.nodes[id] else {
                    return None;
                };
                let (Node::Var(x), Node::Var(y)) = (&g.nodes[a], &g.nodes[b]) else {
                    return None;
                };
                let (u, v) = (1 << *x, 1 << *y);
                if support[*x] & v != 0 {
                    return None;
                }
                support[*x] |= v;
                support[*y] |= u;
                costs.pairs[*x].push((v, row));
                costs.pairs[*y].push((u, row));
            }
        } else {
            return None;
        }
    }
    let mut intervals = None;
    let geometry = if triples.is_empty() {
        None
    } else {
        if triples.len() != forms.len() {
            return None;
        }
        let space = caps::Geometry::read(n, &triples);
        if space.is_none() {
            intervals = Some(interval::Family::read(n, &triples)?)
        }
        space
    };
    if graph.requirements.len() > 128 {
        return None;
    }
    // Only use the degree bound if it accounts for every product.
    // Incomplete blocks keep the shared frontier evaluation.
    if costs.rows > 0 {
        let mut rest = all;
        while rest != 0 {
            let block = support[rest.trailing_zeros() as usize];
            if block.count_ones() > 12 || bits(block).any(|i| support[i] != block) {
                return None;
            }
            costs.groups.push(block);
            rest &= !block;
        }
    }
    Some((|| {
        spend(left, work)?;
        let bytes = (n + graph.requirements.len() + costs.groups.len()) * size_of::<Set>()
            + costs.pairs.iter().map(Vec::len).sum::<usize>() * size_of::<(Set, Set)>();
        let options: usize = costs.groups.iter().map(|s| 1usize << s.count_ones()).sum();
        usage.table(bytes + options * size_of::<Choice>())?;
        let selected = if let Some(space) = geometry {
            usage.table(n * n * size_of::<usize>())?;
            space.maximum(left, usage)?
        } else if let Some(family) = intervals {
            family.maximum(left, usage)?
        } else if costs.rows == 0 {
            let need = (0..graph.requirements.len()).fold(0, |s, i| s | 1 << i);
            graph.search(all, 0, need, left)?;
            graph.best.ok_or("empty conditioning space")?
        } else {
            costs.maximum(&graph, all, left)?
        };
        // Check the attaining assignment on the untouched expressions.
        spend(left, g.nodes.len() + g.rows.len())?;
        let x = (0..n)
            .map(|i| ((selected >> i) & 1) as i128)
            .collect::<Vec<_>>();
        let mut out = vec![0; g.nodes.len()];
        super::super::evaluate(&g.nodes, &x, &mut out)?;
        let value = selected.count_ones();
        if !g.holds(&out) || out[g.target] != i128::from(value) {
            return Err("selection failed validation".into());
        }
        Ok(Answer::Value {
            value: value.to_string(),
        })
    })())
}

struct Choices {
    neighbors: Vec<Set>,
    requirements: Vec<Set>,
    best: Option<Set>,
}

impl Choices {
    fn search(
        &mut self,
        mut candidates: Set,
        selected: Set,
        need: Set,
        left: &mut usize,
    ) -> Result<()> {
        let k = selected.count_ones();
        spend(left, 1 + need.count_ones() as usize)?;
        if need == 0 && self.best.is_none_or(|b| k > b.count_ones()) {
            self.best = Some(selected)
        }
        if self
            .best
            .is_some_and(|b| k + candidates.count_ones() <= b.count_ones())
        {
            return Ok(());
        }
        // Every completion must hit the tightest unmet requirement.
        let mut branch = candidates;
        for i in bits(need) {
            let available = self.requirements[i] & candidates;
            if available == 0 {
                return Ok(());
            }
            if available.count_ones() < branch.count_ones() {
                branch = available
            }
        }
        // Each independent color class contributes at most one vertex.
        // The same bound holds for every prefix of this ordering.
        spend(left, candidates.count_ones() as usize)?;
        let mut order = Vec::new();
        let mut remaining = candidates;
        let mut bound = k;
        while remaining != 0 {
            bound += 1;
            let mut color = remaining;
            while color != 0 {
                let i = color.trailing_zeros() as usize;
                order.push((i, bound));
                remaining ^= 1 << i;
                color &= remaining & !self.neighbors[i];
            }
        }
        if self.best.is_some_and(|b| bound <= b.count_ones()) {
            return Ok(());
        }
        for (i, cap) in order.into_iter().rev() {
            if need == 0 && self.best.is_some_and(|b| cap <= b.count_ones()) {
                break;
            }
            let bit = 1 << i;
            if branch & bit == 0 {
                continue;
            }
            candidates ^= bit;
            let next = bits(need).fold(need, |s, j| {
                if self.requirements[j] & bit != 0 {
                    s ^ (1 << j)
                } else {
                    s
                }
            });
            self.search(candidates & self.neighbors[i], selected | bit, next, left)?;
        }
        Ok(())
    }
}

// A product is a unit charge against the row in which it appears.
// In a complete block each extra vertex costs as many units as
// the number already selected. Buying the cheapest increments first,
// ignoring the row labels, bounds every completion from above.
struct Charges {
    groups: Vec<Set>,
    pairs: Vec<Vec<(Set, Set)>>,
    rows: u32,
}

#[derive(Clone, Copy)]
struct Choice {
    take: Set,
    allow: Set,
    spent: Set,
    hits: Set,
}

impl Charges {
    // Precompute each block once. Two choices from different
    // blocks only interact through conflicts, hits and spent rows.
    fn maximum(&self, g: &Choices, all: Set, left: &mut usize) -> Result<Set> {
        let mut blocks = vec![];
        for &s in &self.groups {
            let mut list = Vec::with_capacity(1 << s.count_ones());
            list.push(Choice {
                take: 0,
                allow: all,
                spent: 0,
                hits: 0,
            });
            for i in bits(s) {
                let bit = 1 << i;
                let mut hits = 0;
                for (j, h) in g.requirements.iter().enumerate() {
                    if bit & h != 0 {
                        hits |= 1 << j
                    }
                }
                spend(
                    left,
                    g.requirements.len() + list.len() * (1 + self.pairs[i].len()),
                )?;
                for j in 0..list.len() {
                    let mut option = list[j];
                    if option.allow & bit == 0 {
                        continue;
                    }
                    let valid = self.pairs[i].iter().all(|&(other, r)| {
                        if option.take & other == 0 {
                            return true;
                        }
                        if option.spent & r != 0 {
                            return false;
                        }
                        option.spent |= r;
                        true
                    });
                    if valid {
                        option.take |= bit;
                        option.allow &= g.neighbors[i];
                        option.hits |= hits;
                        list.push(option);
                    }
                }
            }
            list.sort_by_key(|x| std::cmp::Reverse(x.take.count_ones()));
            blocks.push(list);
        }
        let need = (0..g.requirements.len()).fold(0, |s, i| s | 1 << i);
        for target in (0..=all.count_ones()).rev() {
            if let Some(s) = self.combine(&blocks, target, all, need, 0, left)? {
                return Ok(s);
            }
        }
        Err("empty conditioning space".into())
    }
    fn combine(
        &self,
        blocks: &[Vec<Choice>],
        target: u32,
        allowed: Set,
        need: Set,
        spent: Set,
        left: &mut usize,
    ) -> Result<Option<Set>> {
        spend(left, 1)?;
        if target == 0 {
            return Ok((need == 0).then_some(0));
        }
        let Some((list, rest)) = blocks.split_first() else {
            return Ok(None);
        };
        if !fits(target, blocks.len(), self.rows - spent.count_ones()) {
            return Ok(None);
        }
        for &c in list {
            spend(left, 1)?;
            let k = c.take.count_ones();
            if k > target || c.take & !allowed != 0 || spent & c.spent != 0 {
                continue;
            }
            if let Some(s) = self.combine(
                rest,
                target - k,
                allowed & c.allow,
                need & !c.hits,
                spent | c.spent,
                left,
            )? {
                return Ok(Some(s | c.take));
            }
        }
        Ok(None)
    }
}

// Balancing any two block sizes that differ by at least two
// strictly reduces the number of pairs.
fn fits(total: u32, blocks: usize, room: u32) -> bool {
    let n = blocks as u32;
    let q = total / n;
    n * q * q.saturating_sub(1) / 2 + (total % n) * q <= room
}
