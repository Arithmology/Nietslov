//! An equality component can contain several instances of one map on
//! disjoint axes. Merge its monotone rows once, then join preimages of
//! the same value. No finite bound on the minimum is supplied.
use super::{
    evaluate, extremum, Answer, Graph, Id, Node, Problem, ResourceUsage, Result, EXHAUSTED,
    OVERFLOW,
};
use indexmap::IndexSet;
use std::{cmp::Reverse, collections::BinaryHeap};

type Power = (i128, u32);
type Pair = (usize, usize);

pub(super) struct Images {
    pub(super) copies: Vec<Pair>,
    powers: [Power; 2],
    ordered: bool,
    distinct: bool,
}

impl Graph {
    fn pair(&self, id: Id) -> Option<(Pair, [Power; 2])> {
        let Node::Binary('+', a, b) = self.nodes[id] else {
            return None;
        };
        let (i, c, k) = self.monomial(a)?;
        let (j, d, l) = self.monomial(b)?;
        if k == 0 || l == 0 {
            return None;
        }
        Some(((i, j), [(c, k), (d, l)]))
    }
}

impl Images {
    pub(super) fn compile(g: &Graph) -> Option<Self> {
        let (_, powers) = g.pair(g.target)?;
        let mut group = IndexSet::from([g.target]);
        let mut equal = std::collections::BTreeMap::<Id, Vec<Id>>::new();
        let mut comparisons = vec![];
        for &(a, op, b) in &g.rows {
            if op == "=" {
                equal.entry(a).or_default().push(b);
                equal.entry(b).or_default().push(a);
            }
            if let (Some(i), Some(j)) = (g.var(a), g.var(b)) {
                match op {
                    "<" | "<=" => comparisons.push((i, j, op == "<")),
                    ">" | ">=" => comparisons.push((j, i, op == ">")),
                    _ => (),
                }
            }
        }
        let mut next = 0;
        while next < group.len() {
            if let Some(connected) = equal.get(&group[next]) {
                group.extend(connected.iter().copied());
            }
            next += 1;
        }
        if group.len() < 2 || group.len() * 2 != g.domains.len() {
            return None;
        }
        let mut copies = vec![];
        let mut seen = vec![false; g.domains.len()];
        for id in group {
            let ((mut i, mut j), terms) = g.pair(id)?;
            if terms != powers {
                if [terms[1], terms[0]] != powers {
                    return None;
                }
                std::mem::swap(&mut i, &mut j);
            }
            if i == j || seen[i] || seen[j] {
                return None;
            }
            seen[i] = true;
            seen[j] = true;
            copies.push((i, j));
        }
        // Only discard the lower triangle if every occurrence requires it.
        let ordered = copies
            .iter()
            .all(|&(i, j)| comparisons.iter().any(|&(a, b, _)| (a, b) == (i, j)));
        let distinct = comparisons.iter().any(|&(a, b, strict)| {
            strict
                && (copies.iter().any(|p| p.0 == a) && copies.iter().any(|p| p.0 == b)
                    || copies.iter().any(|p| p.1 == a) && copies.iter().any(|p| p.1 == b))
        });
        Some(Self {
            copies,
            powers,
            ordered,
            distinct,
        })
    }

    fn key(&self, x: usize, y: usize) -> Result<i128> {
        let power = |v: usize, (c, k): Power| (v as i128).checked_pow(k)?.checked_mul(c);
        power(x, self.powers[0])
            .and_then(|a| a.checked_add(power(y, self.powers[1])?))
            .ok_or_else(|| OVERFLOW.into())
    }

    pub(super) fn solve(
        &self,
        g: &Graph,
        p: &Problem,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Answer> {
        // Each live row has exactly one least unvisited value. The next
        // unseen row starts no earlier than the current last row's head.
        type Head = Reverse<(i128, usize, usize)>;
        let mut heap = BinaryHeap::new();
        let mut matches: Vec<Pair> = vec![];
        let mut x = vec![0; g.domains.len()];
        let mut out = vec![0; g.nodes.len()];
        let mut indices = vec![0usize; self.copies.len()];
        let storage = |heads: usize, pairs: usize| {
            heads
                .checked_mul(size_of::<Head>())
                .and_then(|b| b.checked_add(pairs.checked_mul(size_of::<Pair>())?))
                .ok_or("table size overflow")
        };
        usage.table(storage(1, 0)?)?;
        heap.push(Reverse((self.key(0, 0)?, 0, 0)));
        loop {
            let &Reverse((value, _, _)) = heap.peek().unwrap();
            matches.clear();
            while let Some(&Reverse((head, i, j))) = heap.peek() {
                if head != value {
                    break;
                }
                *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
                let start = if self.ordered { i } else { 0 };
                let spawn = j == start;
                usage.table(storage(heap.len() + usize::from(spawn), matches.len() + 1)?)?;
                matches.push((i, j));
                let next = j.checked_add(1).ok_or(OVERFLOW)?;
                *heap.peek_mut().unwrap() = Reverse((self.key(i, next)?, i, next));
                if spawn {
                    let k = i.checked_add(1).ok_or(OVERFLOW)?;
                    let first = if self.ordered { k } else { 0 };
                    heap.push(Reverse((self.key(k, first)?, k, first)));
                }
            }
            if self.distinct && matches.len() < 2 {
                continue;
            }
            // Assign independently, allowing repeated pairs unless an
            // original predicate rules them out. Test every original row.
            loop {
                *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
                for (&(a, b), &k) in self.copies.iter().zip(&indices) {
                    x[a] = matches[k].0 as i128;
                    x[b] = matches[k].1 as i128;
                }
                evaluate(&g.nodes, &x, &mut out)?;
                if g.holds(&out) {
                    return Ok(extremum(p, value, &x));
                }
                if !indices.iter_mut().rev().any(|t| {
                    *t += 1;
                    if *t < matches.len() {
                        true
                    } else {
                        *t = 0;
                        false
                    }
                }) {
                    break;
                }
            }
        }
    }
}
