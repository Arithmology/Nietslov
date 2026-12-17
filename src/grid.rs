//! Reduced, counted decision graphs on bounded nonnegative integer domains.
use crate::{
    polynomial::{translate, Interval, PolynomialTest, Terms},
    Int, Nat, Result,
};
use indexmap::IndexMap;
use num_traits::{One, Signed, Zero};
use std::collections::{HashMap, HashSet};

pub type Bit = (usize, Nat);
pub type Node = (usize, usize, usize, Nat);
#[derive(Debug)]
pub struct Graph {
    dimensions: usize,
    order: Vec<Bit>,
    nodes: Vec<Node>,
    root: usize,
    count: Nat,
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
        Ok(Self {
            dimensions,
            order,
            nodes,
            root,
            count,
        })
    }
    fn walk(&self, point: Option<&[Nat]>, address: Option<&Nat>) -> (usize, Nat, Vec<Nat>) {
        let mut out = vec![Nat::zero(); self.dimensions];
        let mut rank = Nat::zero();
        let mut id = self.root;
        for (level, (j, h)) in self.order.iter().enumerate() {
            let (d, l, r, _) = self.nodes[id];
            let (left, right) = if level < d { (id, id) } else { (l, r) };
            let split = ways(&self.nodes, left, level + 1);
            let high = match point {
                Some(p) => !(&p[*j] & h).is_zero(),
                None => address.unwrap() >= &(&rank + &split),
            };
            if high {
                out[*j] += h;
                rank += split;
                id = right;
            } else {
                id = left;
            }
        }
        (id, rank, out)
    }
    pub fn point(&self, address: &Nat) -> Result<Vec<Nat>> {
        if address >= &self.count {
            return Err("address outside the relation".into());
        }
        let (id, rank, out) = self.walk(None, Some(address));
        if id != 1 || rank != *address {
            return Err("inconsistent decision graph".into());
        }
        Ok(out)
    }
    pub fn address(&self, point: &[Nat]) -> Result<Option<Nat>> {
        if point.len() != self.dimensions {
            return Err("expected one integer per coordinate".into());
        }
        let (id, rank, out) = self.walk(Some(point), None);
        Ok((id == 1 && out == point).then_some(rank))
    }
}

#[derive(Hash, PartialEq, Eq)]
struct Key {
    level: usize,
    cap: Vec<Nat>,
    poly: Terms,
}
enum Task {
    Visit(Key, Vec<Nat>),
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
    let test = PolynomialTest::new(bounds, expr)?;
    let order = bit_order(bounds, order)?;
    let n = order.len();
    let mut masks = vec![vec![Nat::zero(); dimensions]; n + 1];
    for (i, (j, h)) in order.iter().enumerate().rev() {
        masks[i] = masks[i + 1].clone();
        masks[i][*j] += h;
    }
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
            Task::Visit(key, lo) => {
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
                            interval,
                        });
                    }
                    sign
                };
                if sign == Some(0) || (sign == Some(1) && cap == &masks[d]) {
                    let id = sign.unwrap();
                    seen.insert(key, id);
                    answers.push(id);
                    continue;
                }
                let (j, h) = order.get(d).ok_or("undecided point")?;
                let child = |add: &Nat| {
                    if add > &cap[*j] {
                        return Task::Reject;
                    }
                    let mut cc = cap.clone();
                    cc[*j] = (&cap[*j] - add).min(masks[d + 1][*j].clone());
                    let mut start = lo.clone();
                    start[*j] += add;
                    let poly = if sign == Some(1) {
                        vec![(vec![0; dimensions], Int::one())]
                    } else {
                        translate(p, *j, add, cc[*j].is_zero())
                    };
                    Task::Visit(
                        Key {
                            level: d + 1,
                            cap: cc,
                            poly,
                        },
                        start,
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
        Some(Graph {
            dimensions,
            order,
            nodes,
            root,
            count,
        })
    } else {
        None
    };
    Ok(Search {
        graph,
        stats,
        trace: log,
    })
}
