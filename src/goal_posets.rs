//! Count relations specified by opposite pairs and transitive closure.
//! Recover the vertices by the same directed triangles used by order
//! optimization, then use inclusion-exclusion over maximal elements.
use super::{orders, Answer, Graph, Node, ResourceUsage, Result, EXHAUSTED};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Relations {
    n: usize,
    total: bool,
    work: usize,
}
impl Relations {
    pub(super) fn compile(g: &Graph) -> Option<Self> {
        let m = g.domains.len();
        let n = (3..=12).find(|&n| n * (n - 1) == m)?;
        if !g.distinct.is_empty() || g.rows.len() < m / 2 + m * (n - 2) || !g.binary_axes() {
            return None;
        }
        let var = |id| {
            if let Node::Var(x) = g.nodes[id] {
                Some(x)
            } else {
                None
            }
        };
        let mut pairs = BTreeSet::new();
        let mut rules = vec![];
        let mut total = None;
        for &(a, op, b) in &g.rows {
            let (l, r) = match op {
                ">=" => (b, a),
                "<=" => (a, b),
                "=" if matches!(g.nodes[a], Node::Num(_)) => (b, a),
                "=" => (a, b),
                _ => return None,
            };
            let Node::Binary(f, x, y) = g.nodes[l] else {
                return None;
            };
            let (x, y) = (var(x)?, var(y)?);
            if x == y {
                return None;
            }
            match (f, &g.nodes[r]) {
                ('+', Node::Num(1)) | ('*', Node::Num(0)) => {
                    let full = f == '+' && op == "=";
                    if total.replace(full).is_some_and(|t| t != full) {
                        return None;
                    }
                    pairs.insert((x.min(y), x.max(y)));
                }
                ('*', Node::Var(z)) if op != "=" => rules.push((x, y, *z)),
                ('+', Node::Binary('+', a, b)) if op != "=" => {
                    let z = if matches!(g.nodes[*a], Node::Num(1)) {
                        var(*b)?
                    } else if matches!(g.nodes[*b], Node::Num(1)) {
                        var(*a)?
                    } else {
                        return None;
                    };
                    rules.push((x, y, z));
                }
                _ => return None,
            }
        }
        if pairs.len() != m / 2 {
            return None;
        }
        let mut arcs = vec![None; m];
        for (i, (a, b)) in pairs.into_iter().enumerate() {
            if arcs[a].replace((i, true)).is_some() || arcs[b].replace((i, false)).is_some() {
                return None;
            }
        }
        // Each implication excludes a cyclic orientation if the
        // consequent is reversed. For partial orders all three choices
        // of consequent are essential: the missing arc can be absent.
        let mut clauses = BTreeMap::new();
        for (x, y, z) in rules {
            let mut mask = 0u128;
            let mut bad = 0u128;
            for v in [x, y, z] {
                let (i, sign) = arcs[v]?;
                mask |= 1 << i;
                if sign != (v == z) {
                    bad |= 1 << i;
                }
            }
            if mask.count_ones() != 3 {
                return None;
            }
            *clauses.entry((mask, bad)).or_insert(0u128) |= 1 << arcs[z]?.0;
        }
        if clauses
            .iter()
            .any(|(&(mask, _), &conclusions)| mask != conclusions)
        {
            return None;
        }
        orders::Order::orient(n, &clauses.into_keys().collect())?;
        Some(Self {
            n,
            total: total?,
            work: g.rows.len() * 3 + m * m / 2,
        })
    }

    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        spend(left, self.work)?;
        let ways = if self.total {
            (1..=self.n as i128).product()
        } else {
            count(self.n, left, usage)?
        };
        Ok(Answer::Count {
            count: ways.to_string(),
        })
    }
}
fn spend(left: &mut usize, n: usize) -> Result<()> {
    *left = left.checked_sub(n).ok_or(EXHAUSTED)?;
    Ok(())
}

// Store strict predecessors in a topological ordering.
type Order = [u16; 9];

// Lexicographically least list of predecessor masks over all
// topological orders. Interchanging twins leaves the relation unchanged.
fn canon(p: &Order, n: usize, left: &mut usize) -> Result<Order> {
    let mut above = [0; 9];
    for (i, &pred) in p[..n].iter().enumerate() {
        for (j, a) in above[..i].iter_mut().enumerate() {
            if pred >> j & 1 != 0 {
                *a |= 1 << i;
            }
        }
    }
    fn visit(
        p: &Order,
        above: &Order,
        rest: u16,
        prefix: Order,
        i: usize,
        left: &mut usize,
    ) -> Result<Order> {
        if rest == 0 {
            return Ok([0; 9]);
        }
        spend(left, rest.count_ones() as usize)?;
        let mut options = rest;
        let mut best = None;
        while options != 0 {
            let j = options.trailing_zeros() as usize;
            options &= options - 1;
            if p[j] & rest != 0 {
                continue;
            }
            if (0..j).any(|k| rest >> k & 1 != 0 && p[k] == p[j] && above[k] == above[j]) {
                continue;
            }
            let mut mask = 0;
            for (k, &v) in prefix[..i].iter().enumerate() {
                if p[j] >> v & 1 != 0 {
                    mask |= 1 << k;
                }
            }
            if best.as_ref().is_some_and(|b: &Order| b[i] < mask) {
                continue;
            }
            let mut chosen = prefix;
            chosen[i] = j as u16;
            let mut out = visit(p, above, rest ^ (1 << j), chosen, i + 1, left)?;
            out[i] = mask;
            best = Some(best.map_or(out, |b| b.min(out)));
        }
        Ok(best.unwrap())
    }
    visit(p, &above, (1 << n) - 1, [0; 9], 0, left)
}

#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq)]
enum Top {
    Empty,
    One,
    Pair,
    Chain,
}
use Top::*;
type Terms = BTreeMap<(usize, Top, u32), i128>;

// Select k labeled vertices required to be maximal in the remaining
// order. Inclusion-exclusion counts each nonempty order once. Continue
// until at most n_original - 3 vertices remain. Before the last selection
// there can only be zero, one or two removed vertices. Two in the same
// selection are incomparable. Across selections either relation is possible.
fn expand(n: usize, top: Top, factor: i128, cap: usize, terms: &mut Terms) {
    let mut w = factor;
    for k in 1..=n {
        w = w * (n + 1 - k) as i128 / k as i128;
        let s = if k % 2 == 1 { w } else { -w };
        let q = n - k;
        if q <= cap {
            *terms.entry((q, top, k as u32)).or_default() += s;
        } else {
            match (top, k) {
                (Empty, 1) => expand(q, One, s, cap, terms),
                (Empty, 2) => expand(q, Pair, s, cap, terms),
                (One, 1) => {
                    expand(q, Pair, s, cap, terms);
                    expand(q, Chain, s, cap, terms);
                }
                _ => unreachable!(),
            }
        }
    }
}

// A new maximal vertex can have any downward closed predecessor set.
fn ideals(p: &Order, q: usize, left: &mut usize) -> Result<Vec<usize>> {
    let mut sets = vec![0];
    for (i, &a) in p[..q].iter().enumerate() {
        spend(left, sets.len())?;
        for j in 0..sets.len() {
            let x = sets[j];
            if x & a as usize == a as usize {
                sets.push(x | (1 << i));
            }
        }
    }
    Ok(sets)
}

// For each previously removed vertex choose its ideal in the base
// order. A selected maximum can be under neither, one or both of
// two incomparable vertices. Its predecessors must belong to every
// corresponding ideal. For a chain the ideals are nested and only
// three placements remain. The k selected maxima choose independently.
// With q base vertices and t earlier vertices, each unsigned sum is
// bounded by 2^(qt + k(q+t)) <= 2^48 for q+k+t <= 12.
fn value(sets: &[usize], terms: &[(Top, u32, i128)], left: &mut usize) -> Result<i128> {
    let j = sets.len() as u64;
    let mut size = [0u64; 512];
    spend(left, sets.len() * sets.len())?;
    for &a in sets {
        for &b in sets {
            size[a] += u64::from(a & b == b);
        }
    }
    let mut sum = 0;
    for &(top, k, w) in terms {
        let mut v = 0;
        match top {
            Empty => v = j.pow(k),
            One => {
                spend(left, sets.len())?;
                for &a in sets {
                    v += (j + size[a]).pow(k);
                }
            }
            Pair | Chain => {
                spend(left, sets.len() * sets.len())?;
                for &a in sets {
                    for &b in sets {
                        if top == Pair {
                            v += (j + size[a] + size[b] + size[a & b]).pow(k);
                        } else if a & b == a {
                            v += (j + size[a] + size[b]).pow(k);
                        }
                    }
                }
            }
        }
        sum += w * i128::from(v);
    }
    Ok(sum)
}
fn maxima(p: &Order, n: usize) -> usize {
    n - p.iter().fold(0, |s, r| s | r).count_ones() as usize
}

// Each extension marks one maximal vertex. Divide by the number
// of possible marks after adding all labelings. Representatives are
// needed only for extension, so stream the last level by mark count.
fn count(n: usize, left: &mut usize, usage: &mut ResourceUsage) -> Result<i128> {
    let cap = n - 3;
    let mut all = Terms::new();
    expand(n, Empty, 1, cap, &mut all);
    let at = |q| {
        all.iter()
            .filter(|((d, _, _), _)| *d == q)
            .map(|(&(_, t, k), &s)| (t, k, s))
            .collect::<Vec<_>>()
    };
    let last = at(cap);
    let entry = size_of::<(Order, i128)>();
    let scratch = 512 * size_of::<u64>()
        + (1 << cap) * 2 * size_of::<usize>()
        + all.len() * (size_of::<(usize, Top, u32, i128)>() + size_of::<(Top, u32, i128)>());
    usage.table(scratch + entry)?;
    if cap == 0 {
        return value(&[0], &last, left);
    }
    let mut total = 0;
    let mut level = BTreeMap::from([([0; 9], 1i128)]);
    let mut marked = [0i128; 10];
    // Even before cancellation there are at most 9! * 2^36 base
    // labelings, 2^48 placements per term and at most 12^2 * 4 * 2^12
    // choices of the signed selections. The products fit i128.
    for q in 0..cap {
        let terms = at(q);
        let mut next = BTreeMap::new();
        let live = level.len();
        for (p, w) in level {
            let sets = ideals(&p, q, left)?;
            total += w * value(&sets, &terms, left)?;
            let extensions = w * (q + 1) as i128;
            for x in sets {
                let mut r = p;
                r[q] = x as u16;
                if q + 1 == cap {
                    marked[maxima(&r, cap)] +=
                        extensions * value(&ideals(&r, cap, left)?, &last, left)?;
                } else {
                    *next.entry(canon(&r, q + 1, left)?).or_default() += extensions;
                    usage.table(scratch + (live + next.len()) * entry)?;
                }
            }
        }
        for (p, w) in &mut next {
            *w = unmark(*w, maxima(p, q + 1))?;
        }
        level = next;
    }
    for (i, &x) in marked.iter().enumerate().skip(1) {
        total += unmark(x, i)?;
    }
    Ok(total)
}

fn unmark(x: i128, marks: usize) -> Result<i128> {
    let m = marks as i128;
    if m == 0 || x % m != 0 {
        return Err("nonintegral orbit".into());
    }
    Ok(x / m)
}
