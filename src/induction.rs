//! Infer states and interaction types jointly from one unlabelled record.
//! Two occurrences may share a state only if their readings agree. Two
//! steps sharing both source state and action must share their successor.
//! Nothing is assumed about pairs that never occur.
use crate::{Nat, Result};
use indexmap::IndexMap;
use num_traits::One;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// Labels refer to occurrences in time order. Their names are immaterial.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub states: Vec<usize>,
    pub actions: Vec<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Conflict {
    /// Positions assigned the same state have different readings.
    Reading(usize, usize),
    /// Steps with the same source and action have different successors.
    Successor(usize, usize),
}

impl Model {
    /// Check a proposed identification independently of the search.
    /// On success return the observed (state, action, successor) triples.
    pub fn check<T: Eq>(
        &self,
        readings: &[T],
    ) -> Result<std::result::Result<Vec<[usize; 3]>, Conflict>> {
        if readings.is_empty()
            || self.states.len() != readings.len()
            || self.actions.len() != readings.len() - 1
        {
            return Err("expected one state per reading and one action per gap".into());
        }
        let mut first = HashMap::new();
        let mut rules = IndexMap::new();
        for (i, &s) in self.states.iter().enumerate() {
            let j = *first.entry(s).or_insert(i);
            if readings[i] != readings[j] {
                return Ok(Err(Conflict::Reading(j, i)));
            }
            if let Some(&a) = self.actions.get(i) {
                let j = *rules.entry((s, a)).or_insert(i);
                if self.states[i + 1] != self.states[j + 1] {
                    return Ok(Err(Conflict::Successor(j, i)));
                }
            }
        }
        Ok(Ok(rules
            .into_iter()
            .map(|((s, a), i)| [s, a, self.states[i + 1]])
            .collect()))
    }
}

pub(crate) fn encode<T: Eq + Hash>(readings: &[T]) -> (Vec<usize>, usize) {
    let mut ids = HashMap::new();
    let states = readings
        .iter()
        .map(|r| {
            let next = ids.len();
            *ids.entry(r).or_insert(next)
        })
        .collect();
    (states, ids.len())
}

/// Each row witnesses a repeated reading with different next readings.
/// Every explanation must separate its positions by state, action or both.
/// Keep one occurrence per distinct successor reading.
pub fn forks<T: Eq + Hash>(readings: &[T]) -> Vec<Vec<usize>> {
    let mut groups = IndexMap::<&T, IndexMap<&T, usize>>::new();
    for (i, pair) in readings.windows(2).enumerate() {
        groups
            .entry(&pair[0])
            .or_default()
            .entry(&pair[1])
            .or_insert(i);
    }
    groups
        .into_values()
        .filter(|row| row.len() > 1)
        .map(|row| row.into_values().collect())
        .collect()
}

/// The two ends of the state/action trade-off, in linear expected time.
/// They coincide when the readings already have a unique successor.
pub fn extremes<T: Eq + Hash>(readings: &[T]) -> Result<Vec<Model>> {
    let n = readings.len();
    if n == 0 {
        return Err("expected a nonempty record".into());
    }
    // At the minimum state count each reading is a state. At a given
    // source distinct destinations need distinct names, reusable elsewhere.
    let (states, unique) = encode(readings);
    let mut degrees = vec![0; unique];
    let mut edges = HashMap::new();
    let actions = states
        .windows(2)
        .map(|p| {
            *edges.entry((p[0], p[1])).or_insert_with(|| {
                let degree = &mut degrees[p[0]];
                *degree += 1;
                *degree - 1
            })
        })
        .collect();
    let mut ends = vec![Model { states, actions }];
    if degrees.iter().all(|&d| d <= 1) {
        return Ok(ends);
    }

    // With just one action a first repeated state forces the entire
    // remaining suffix to match its earlier occurrence. The Z array
    // of the reversed readings finds the longest such suffix, allowing
    // overlap. Repeating at that shift realizes the lower bound.
    let z = suffix_matches(readings);
    let shift = (1..n).rev().max_by_key(|&d| z[d]).unwrap();
    let states = orbit(n, n - z[shift], shift);
    ends.push(Model {
        states,
        actions: vec![0; n - 1],
    });
    Ok(ends)
}

/// z[d] counts trailing readings matching those d positions earlier.
pub(crate) fn suffix_matches<T: Eq>(readings: &[T]) -> Vec<usize> {
    let n = readings.len();
    let mut z = vec![0; n];
    let (mut left, mut right) = (0, 0);
    for d in 1..n {
        if d < right {
            z[d] = z[d - left].min(right - d);
        }
        while d + z[d] < n && readings[n - 1 - z[d]] == readings[n - 1 - d - z[d]] {
            z[d] += 1;
        }
        if d + z[d] > right {
            (left, right) = (d, d + z[d]);
        }
    }
    z
}

pub(crate) fn orbit(n: usize, split: usize, shift: usize) -> Vec<usize> {
    let mut states: Vec<_> = (0..split).collect();
    for i in split..n {
        states.push(states[i - shift]);
    }
    states
}

// Sort steps by (source, destination). For the next step only three
// counts matter: all named actions, those already used at this source,
// and those used on this exact edge. Different state assignments can
// share the entire counting graph when their edge boundaries agree.
#[derive(Clone, Copy, Hash, Eq, PartialEq)]
enum Boundary {
    Same,
    Destination,
    Source,
}

struct Node {
    ways: Nat,
    incoming: Vec<(usize, usize, usize)>, // previous node, choice kind, multiplicity
}

struct Plan {
    nodes: Vec<Node>,
    ends: Vec<(usize, usize)>, // number of actions, terminal node
}

impl Plan {
    fn new(boundaries: &[Boundary], budget: &mut usize) -> Option<Self> {
        let mut nodes = vec![Node {
            ways: Nat::one(),
            incoming: vec![],
        }];
        let mut layer = BTreeMap::from([((0usize, 0usize, 0usize), 0usize)]);
        for boundary in boundaries {
            let mut next = BTreeMap::new();
            for ((all, source, edge), id) in layer {
                // Reuse a name on this edge, use an existing name from
                // another source, or introduce the single next fresh name.
                for (kind, mult) in [edge, all - source, 1].into_iter().enumerate() {
                    if mult == 0 {
                        continue;
                    }
                    let k = all + usize::from(kind == 2);
                    let added = usize::from(kind != 0);
                    let key = match boundary {
                        Boundary::Same => (k, source + added, edge + added),
                        Boundary::Destination => (k, source + added, 0),
                        Boundary::Source => (k, 0, 0),
                    };
                    let j = *next.entry(key).or_insert(nodes.len());
                    if j == nodes.len() {
                        *budget = budget.checked_sub(1)?;
                        nodes.push(Node {
                            ways: Nat::default(),
                            incoming: vec![],
                        });
                    }
                    let paths = &nodes[id].ways * mult;
                    nodes[j].ways += paths;
                    nodes[j].incoming.push((id, kind, mult));
                }
            }
            layer = next;
        }
        let ends = layer.into_iter().map(|((k, _, _), id)| (k, id)).collect();
        Some(Self { nodes, ends })
    }

    // Decode an address into choices backwards, then assign actual
    // names forwards. This visits one path through the counting graph.
    fn actions(&self, block: &Block, mut id: usize, mut address: Nat) -> Vec<usize> {
        let mut choices = Vec::with_capacity(block.order.len());
        while id != 0 {
            for &(parent, kind, mult) in &self.nodes[id].incoming {
                let ways = &self.nodes[parent].ways;
                let width = ways * mult;
                if address < width {
                    let which = usize::try_from(&address / ways).unwrap();
                    address %= ways;
                    choices.push((kind, which));
                    id = parent;
                    break;
                }
                address -= width;
            }
        }
        let mut last: Vec<(usize, usize)> = vec![];
        let mut actions = vec![0; block.order.len()];
        for (&i, (kind, which)) in block.order.iter().zip(choices.into_iter().rev()) {
            let edge = (block.states[i], block.states[i + 1]);
            let a = if kind == 2 {
                last.push(edge);
                last.len() - 1
            } else {
                let (a, used) = last
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, pair)| {
                        if kind == 0 {
                            **pair == edge
                        } else {
                            pair.0 != edge.0
                        }
                    })
                    .nth(which)
                    .unwrap();
                *used = edge;
                a
            };
            actions[i] = a;
        }
        actions
    }
}

struct Block {
    states: Vec<usize>,
    order: Vec<usize>,
    plan: usize,
}

struct Segment {
    end: Nat,
    block: usize,
    node: usize,
}

/// All deterministic explanations on observed occurrences, modulo
/// independent renaming of states and actions. No unused names are counted.
pub struct Space {
    blocks: Vec<Block>,
    plans: Vec<Plan>,
    index: BTreeMap<(usize, usize), Vec<Segment>>,
}

impl Space {
    /// Budget counts stored state positions and new action-count nodes.
    /// An incomplete search returns None, never a partial minimum.
    pub fn discover<T: Eq + Hash>(readings: &[T], mut budget: usize) -> Result<Option<Self>> {
        if readings.is_empty() {
            return Err("expected a nonempty record".into());
        }
        if readings.len() > budget {
            return Ok(None);
        }
        let n = readings.len();
        // The all-distinct state partition alone needs one node for
        // every attainable action count at every step. Each repeated
        // reading can independently join its first occurrence or split.
        let mut capacity = budget.saturating_sub(n.saturating_mul(n - 1) / 2) / n;
        let (colors, unique) = encode(readings);
        for _ in unique..n {
            capacity /= 2;
        }
        if capacity == 0 {
            return Ok(None);
        }
        let mut space = Self {
            blocks: vec![],
            plans: vec![],
            index: BTreeMap::new(),
        };
        let mut cache = HashMap::new();
        let mut names = vec![vec![]; unique];
        let mut states = Vec::new();
        let mut choices = vec![0; readings.len()];
        let mut created = Vec::new();
        // Restricted growth within each reading. Number states on first
        // use, visiting each compatible partition exactly once.
        loop {
            let i = states.len();
            if i == readings.len() {
                if !space.add(&states, created.len(), &mut cache, &mut budget) {
                    return Ok(None);
                }
            } else {
                let labels = &mut names[colors[i]];
                let j = choices[i];
                if j <= labels.len() {
                    choices[i] += 1;
                    if j == labels.len() {
                        labels.push(created.len());
                        created.push(i);
                    }
                    states.push(labels[j]);
                    continue;
                }
                choices[i] = 0;
            }
            if states.pop().is_none() {
                break;
            }
            let i = states.len();
            if created.last() == Some(&i) {
                names[colors[i]].pop();
                created.pop();
            }
        }
        Ok(Some(space))
    }

    fn add(
        &mut self,
        states: &[usize],
        count: usize,
        cache: &mut HashMap<Vec<Boundary>, usize>,
        budget: &mut usize,
    ) -> bool {
        if states.len() > *budget {
            return false;
        }
        *budget -= states.len();
        let mut order: Vec<_> = (0..states.len() - 1).collect();
        order.sort_unstable_by_key(|&i| (states[i], states[i + 1], i));
        let boundaries: Vec<_> = order
            .iter()
            .enumerate()
            .map(|(pos, &i)| match order.get(pos + 1) {
                Some(&j) if states[i] == states[j] && states[i + 1] == states[j + 1] => {
                    Boundary::Same
                }
                Some(&j) if states[i] == states[j] => Boundary::Destination,
                _ => Boundary::Source,
            })
            .collect();
        let plan = if let Some(&id) = cache.get(&boundaries) {
            id
        } else {
            let Some(compiled) = Plan::new(&boundaries, budget) else {
                return false;
            };
            let id = self.plans.len();
            self.plans.push(compiled);
            cache.insert(boundaries, id);
            id
        };
        let block = self.blocks.len();
        self.blocks.push(Block {
            states: states.to_vec(),
            order,
            plan,
        });
        for &(k, node) in &self.plans[plan].ends {
            let parts = self.index.entry((count, k)).or_default();
            let ways = &self.plans[plan].nodes[node].ways;
            let end = parts
                .last()
                .map_or_else(|| ways.clone(), |prev| &prev.end + ways);
            parts.push(Segment { end, block, node });
        }
        true
    }

    /// ((states, actions), number of explanations) in lexicographic order.
    pub fn counts(&self) -> impl Iterator<Item = ((usize, usize), &Nat)> {
        self.index
            .iter()
            .map(|(&sizes, parts)| (sizes, &parts.last().unwrap().end))
    }

    /// One representative for every size pair where neither count can
    /// be reduced without increasing the other.
    pub fn frontier(&self) -> Vec<Model> {
        let mut best = usize::MAX;
        self.counts()
            .filter_map(|((s, k), _)| {
                if k >= best {
                    return None;
                }
                best = k;
                self.model(s, k, &Nat::default())
            })
            .collect()
    }

    /// Read any explanation by its zero-based address within a size pair.
    pub fn model(&self, states: usize, actions: usize, address: &Nat) -> Option<Model> {
        let parts = self.index.get(&(states, actions))?;
        let i = parts.partition_point(|part| &part.end <= address);
        let part = parts.get(i)?;
        let offset = if i == 0 {
            address.clone()
        } else {
            address - &parts[i - 1].end
        };
        let block = &self.blocks[part.block];
        Some(Model {
            states: block.states.clone(),
            actions: self.plans[block.plan].actions(block, part.node, offset),
        })
    }
}
