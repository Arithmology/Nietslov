//! Reduced, counted decision graphs on bounded nonnegative integer domains.
use crate::{
    polynomial::{translate, Interval, PolynomialTest, Terms},
    Int, Nat, Result,
};
use indexmap::IndexMap;
use num_traits::{One, Signed, Zero};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

pub type Bit = (usize, Nat);
pub type Node = (usize, usize, usize, Nat);
#[derive(Debug)]
pub struct Graph {
    dimensions: usize,
    order: Vec<Bit>,
    nodes: Vec<Node>,
    root: usize,
    count: Nat,
    splits: Vec<Nat>,
}
pub struct Check {
    pub lo: Vec<Nat>,
    pub hi: Vec<Nat>,
    pub interval: Interval,
}
pub struct Search {
    pub graph: Option<Graph>,
    pub stats: IndexMap<&'static str, usize>,
    pub trace: Vec<Check>,
}

fn ways(nodes: &[Node], id: usize, level: usize) -> Nat {
    &nodes[id].3 << (nodes[id].0 - level)
}
impl Graph {
    pub fn dimensions(&self) -> usize {
        self.dimensions
    }
    pub fn order(&self) -> &[Bit] {
        &self.order
    }
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn root(&self) -> usize {
        self.root
    }
    pub fn count(&self) -> &Nat {
        &self.count
    }
    /// Require forward bit order and exact child counts on imported graphs.
    pub fn restore(
        dimensions: usize,
        order: Vec<Bit>,
        nodes: Vec<Node>,
        root: usize,
        count: Nat,
    ) -> Result<Self> {
        let n = order.len();
        let mut bits = HashSet::new();
        for (i, h) in &order {
            if *i >= dimensions
                || h.is_zero()
                || h.count_ones() != 1
                || !bits.insert((*i, h.bits()))
            {
                return Err("invalid bit order".into());
            }
        }
        if nodes.len() < 2
            || nodes[0] != (n, 0, 0, Nat::zero())
            || nodes[1] != (n, 1, 1, Nat::one())
            || root >= nodes.len()
        {
            return Err("invalid terminals or root".into());
        }
        for (i, (d, l, r, total)) in nodes.iter().enumerate().skip(2) {
            if *d >= n
                || *l >= i
                || *r >= i
                || nodes[*l].0 <= *d
                || nodes[*r].0 <= *d
                || ways(&nodes, *l, d + 1) + ways(&nodes, *r, d + 1) != *total
            {
                return Err("invalid decision node".into());
            }
        }
        if ways(&nodes, root, 0) != count {
            return Err("invalid graph count".into());
        }
        Ok(Self::prepare(dimensions, order, nodes, root, count))
    }

    fn prepare(
        dimensions: usize,
        order: Vec<Bit>,
        nodes: Vec<Node>,
        root: usize,
        count: Nat,
    ) -> Self {
        // Store each left subtree's cardinality once. Skipped levels are
        // implicit, so no additional graph nodes are needed for free bits.
        let mut splits = vec![Nat::zero(), Nat::zero()];
        splits.extend(
            nodes
                .iter()
                .skip(2)
                .map(|(d, l, _, _)| ways(&nodes, *l, d + 1)),
        );
        Self {
            dimensions,
            order,
            nodes,
            root,
            count,
            splits,
        }
    }
    fn branch(&self, id: usize, level: usize) -> (usize, usize, Cow<'_, Nat>) {
        let (d, l, r, _) = self.nodes[id];
        if d == level {
            (l, r, Cow::Borrowed(&self.splits[id]))
        } else {
            (id, id, Cow::Owned(ways(&self.nodes, id, level + 1)))
        }
    }

    /// Unrank one address. Only the residual address and result change.
    pub fn point(&self, address: &Nat) -> Result<Vec<Nat>> {
        if address >= &self.count {
            return Err("address outside the relation".into());
        }
        let mut out = Vec::new();
        out.try_reserve_exact(self.dimensions)
            .map_err(|_| "invalid graph dimensions")?;
        out.resize(self.dimensions, Nat::zero());
        let mut residual = address.clone();
        let mut id = self.root;
        for (level, (j, h)) in self.order.iter().enumerate() {
            let (left, right, split) = self.branch(id, level);
            if residual >= *split {
                out[*j] += h;
                residual -= split.as_ref();
                id = right;
            } else {
                id = left;
            }
        }
        Ok(out)
    }

    /// Rank a member. Every set bit must be present in the decision order.
    pub fn address(&self, point: &[Nat]) -> Result<Option<Nat>> {
        if point.len() != self.dimensions {
            return Err("expected one integer per coordinate".into());
        }
        let mut remaining: u64 = point.iter().map(Nat::count_ones).sum();
        let mut rank = Nat::zero();
        let mut id = self.root;
        for (level, (j, h)) in self.order.iter().enumerate() {
            if id == 0 {
                return Ok(None);
            }
            let (d, l, _, _) = self.nodes[id];
            if point[*j].bit(h.bits() - 1) {
                let (_, right, split) = self.branch(id, level);
                rank += split.as_ref();
                remaining -= 1;
                id = right;
            } else if d == level {
                id = l;
            }
        }
        Ok((id == 1 && remaining == 0).then_some(rank))
    }
}

/// An attained endpoint of a linear observation on a counted family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub value: Int,
    pub point: Vec<Nat>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fibre {
    pub count: Nat,
    pub minimum: Option<Endpoint>,
    pub maximum: Option<Endpoint>,
}

#[derive(Clone, Default)]
struct Summary {
    count: Nat,
    // Loss relative to choosing every free bit optimally, for min and max.
    // Skipped bits then have zero loss in either direction.
    loss: [Nat; 2],
    right: [bool; 2],
}

impl Graph {
    /// Count completions and optimize a signed integer linear observation
    /// on the same graph. No point enumeration or new index is required.
    pub fn project(&self, fixed: &[Option<Nat>], weights: &[Int]) -> Result<Fibre> {
        if fixed.len() != self.dimensions || weights.len() != self.dimensions {
            return Err("expected one restriction and weight per coordinate".into());
        }
        let mut remaining: u64 = fixed.iter().flatten().map(Nat::count_ones).sum();
        let mut free = vec![0usize];
        let mut bits = Vec::with_capacity(self.order.len());
        for (i, h) in &self.order {
            let forced = fixed[*i].as_ref().map(|x| x.bit(h.bits() - 1));
            remaining -= u64::from(forced == Some(true));
            free.push(free.last().unwrap() + usize::from(forced.is_none()));
            let preferred =
                [weights[*i].is_negative(), weights[*i].is_positive()].map(|b| forced.unwrap_or(b));
            bits.push((forced, preferred));
        }
        // A set bit absent from an imported order cannot be attained.
        if remaining != 0 {
            return Ok(Fibre::default());
        }
        let mut table = vec![
            Summary::default(),
            Summary {
                count: Nat::one(),
                ..Default::default()
            },
        ];
        for &(d, l, r, _) in self.nodes.iter().skip(2) {
            let (forced, preferred) = bits[d];
            let (i, h) = &self.order[d];
            let mut row = Summary::default();
            for (right, id) in [(false, l), (true, r)] {
                let child = &table[id];
                if forced.is_some_and(|b| b != right) || child.count.is_zero() {
                    continue;
                }
                for side in 0..2 {
                    let mut loss = child.loss[side].clone();
                    if right != preferred[side] {
                        loss += weights[*i].magnitude() * h;
                    }
                    if row.count.is_zero() || loss < row.loss[side] {
                        row.loss[side] = loss;
                        row.right[side] = right;
                    }
                }
                row.count += &child.count << (free[self.nodes[id].0] - free[d + 1]);
            }
            table.push(row);
        }
        let count = &table[self.root].count << free[self.nodes[self.root].0];
        if count.is_zero() {
            return Ok(Fibre::default());
        }
        let endpoint = |side: usize| {
            let mut point = vec![Nat::zero(); self.dimensions];
            let mut id = self.root;
            for (level, (i, h)) in self.order.iter().enumerate() {
                let (d, l, r, _) = self.nodes[id];
                let right = if d == level {
                    let b = table[id].right[side];
                    id = if b { r } else { l };
                    b
                } else {
                    bits[level].1[side]
                };
                if right {
                    point[*i] += h;
                }
            }
            let value = weights
                .iter()
                .zip(&point)
                .map(|(w, x)| w * Int::from(x.clone()))
                .sum();
            Some(Endpoint { value, point })
        };
        Ok(Fibre {
            count,
            minimum: endpoint(0),
            maximum: endpoint(1),
        })
    }
}

#[derive(Hash, PartialEq, Eq)]
struct Key {
    level: usize,
    cap: Vec<Nat>,
    poly: Terms,
}
enum Task {
    Visit(Key, Vec<Nat>, usize),
    Reject,
    Reduce(Key),
}

fn bit_order(bounds: &[Nat], order: Option<Vec<Bit>>) -> Result<Vec<Bit>> {
    let mut bits: Vec<_> = bounds
        .iter()
        .enumerate()
        .flat_map(|(j, b)| (0..b.bits()).map(move |k| (j, Nat::one() << k)))
        .collect();
    if let Some(order) = order {
        let mut sorted = order.clone();
        sorted.sort_unstable();
        if sorted != bits {
            return Err("expected each coordinate bit exactly once".into());
        }
        return Ok(order);
    }
    bits.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(bits)
}

/// Visit each distinct residual problem in postorder. Budget exhaustion
/// yields no graph and retains the measurements from the partial search.
pub fn index(
    bounds: &[Nat],
    expr: &serde_json::Value,
    order: Option<Vec<Bit>>,
    budget: Option<usize>,
    trace: bool,
) -> Result<Search> {
    let dimensions = bounds.len();
    let mut test = PolynomialTest::new(bounds, expr)?;
    let order = bit_order(bounds, order)?;
    let n = order.len();
    // Only the chosen axis changes at a level. Retain its remaining
    // bits, and count the axes still clipped by a non-power-of-two bound.
    let mut suffix = vec![Nat::zero(); dimensions];
    let mut rest = vec![Nat::zero(); n];
    for (i, (j, h)) in order.iter().enumerate().rev() {
        rest[i] = suffix[*j].clone();
        suffix[*j] += h;
    }
    let clipped = suffix
        .iter()
        .zip(bounds)
        .filter(|(mask, b)| mask != b)
        .count();
    let mut poly = test.terms.clone();
    for (i, b) in bounds.iter().enumerate() {
        if b.is_zero() {
            poly = translate(&poly, i, b, true);
        }
    }
    let mut nodes = vec![(n, 0, 0, Nat::zero()), (n, 1, 1, Nat::one())];
    let mut seen = HashMap::<Key, usize>::new();
    let mut edges = HashMap::new();
    let mut stats = IndexMap::new();
    let mut log = vec![];
    let mut stack = vec![Task::Visit(
        Key {
            level: 0,
            cap: bounds.to_vec(),
            poly,
        },
        vec![Nat::zero(); dimensions],
        clipped,
    )];
    let mut answers = Vec::new();
    let mut finished = true;
    while let Some(task) = stack.pop() {
        match task {
            Task::Reject => answers.push(0),
            Task::Reduce(key) => {
                let right = answers.pop().unwrap();
                let left = answers.pop().unwrap();
                let d = key.level;
                let id = if left == right {
                    left
                } else {
                    *edges.entry((d, left, right)).or_insert_with(|| {
                        let total = ways(&nodes, left, d + 1) + ways(&nodes, right, d + 1);
                        nodes.push((d, left, right, total));
                        nodes.len() - 1
                    })
                };
                seen.insert(key, id);
                answers.push(id);
            }
            Task::Visit(key, lo, clipped) => {
                if let Some(&id) = seen.get(&key) {
                    *stats.entry("reused").or_insert(0) += 1;
                    answers.push(id);
                    continue;
                }
                if budget.is_some_and(|b| seen.len() >= b) {
                    finished = false;
                    break;
                }
                let d = key.level;
                let cap = &key.cap;
                let p = &key.poly;
                let sign = if p.is_empty() {
                    Some(1)
                } else if p.len() == 1 && p[0].0.iter().all(|&x| x == 0) {
                    Some(usize::from(!p[0].1.is_negative()))
                } else {
                    let interval = test.interval(&lo, cap);
                    let (name, sign) = if !interval.0.is_negative() {
                        ("nonnegative", Some(1))
                    } else if interval.1.is_negative() {
                        ("negative", Some(0))
                    } else {
                        ("mixed", None)
                    };
                    *stats.entry(name).or_insert(0) += 1;
                    if trace {
                        log.push(Check {
                            lo: lo.clone(),
                            hi: lo.iter().zip(cap).map(|(x, c)| x + c).collect(),
                            interval: test.endpoints(),
                        });
                    }
                    sign
                };
                if sign == Some(0) || (sign == Some(1) && clipped == 0) {
                    let id = sign.unwrap();
                    seen.insert(key, id);
                    answers.push(id);
                    continue;
                }
                let (j, h) = order.get(d).ok_or("undecided point")?;
                let others = clipped - usize::from(clipped > 0 && cap[*j] != &rest[d] + h);
                let child = |add: &Nat| {
                    if add > &cap[*j] {
                        return Task::Reject;
                    }
                    let mut cc = cap.clone();
                    cc[*j] = (&cap[*j] - add).min(rest[d].clone());
                    let mut start = lo.clone();
                    start[*j] += add;
                    let poly = if sign == Some(1) {
                        vec![(vec![0; dimensions], Int::one())]
                    } else {
                        translate(p, *j, add, cc[*j].is_zero())
                    };
                    let clipped = others + usize::from(cc[*j] != rest[d]);
                    Task::Visit(
                        Key {
                            level: d + 1,
                            cap: cc,
                            poly,
                        },
                        start,
                        clipped,
                    )
                };
                let left = child(&Nat::zero());
                let right = child(h);
                stack.extend([Task::Reduce(key), right, left]);
            }
        }
    }
    stats.insert("states", seen.len());
    stats.insert("branches", nodes.len() - 2);
    let graph = if finished {
        let root = answers.pop().unwrap();
        let count = ways(&nodes, root, 0);
        Some(Graph::prepare(dimensions, order, nodes, root, count))
    } else {
        None
    };
    Ok(Search {
        graph,
        stats,
        trace: log,
    })
}
