//! Finite joins and learnable exclusions. Rows may omit unconstrained variables.
use crate::{linear, Rational, Result};
use indexmap::IndexMap;
use num_traits::{One, Zero};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key {
    Site(usize),
    Hidden(String),
}
pub type Row = IndexMap<Key, Rational>;
pub type Tables = Vec<Vec<Row>>;

#[derive(Clone, Debug)]
pub struct Conflict {
    pub terms: Vec<(usize, Rational)>,
    pub witnesses: Vec<Row>,
}
impl Conflict {
    pub fn matches(&self, values: &[Rational]) -> bool {
        self.terms.iter().all(|(i, x)| values.get(*i) == Some(x))
    }
}

#[derive(Clone)]
struct Laws {
    tables: Tables,
    components: Vec<Vec<usize>>,
    last: HashMap<Key, usize>,
}
impl Laws {
    fn new(sites: usize, tables: Tables) -> Result<Self> {
        let mut last = HashMap::new();
        let mut links = vec![Vec::<usize>::new(); tables.len()];
        for (i, t) in tables.iter().enumerate() {
            for row in t {
                for k in row.keys() {
                    match k {
                        Key::Site(n) if *n >= sites => {
                            return Err("site outside observation".into())
                        }
                        Key::Hidden(name)
                            if !name.is_empty() && name.bytes().all(|x| x.is_ascii_digit()) =>
                        {
                            return Err("site indices must be numbers".into())
                        }
                        _ => {}
                    }
                    if let Some(previous) = last.insert(k.clone(), i) {
                        if previous != i {
                            links[i].push(previous);
                            links[previous].push(i);
                        }
                    }
                }
            }
        }
        let mut components = Vec::new();
        let mut seen = vec![false; tables.len()];
        for i in 0..tables.len() {
            if seen[i] {
                continue;
            }
            let mut group = vec![];
            let mut todo = vec![i];
            while let Some(j) = todo.pop() {
                if !seen[j] {
                    seen[j] = true;
                    group.push(j);
                    todo.extend(&links[j]);
                }
            }
            group.sort_unstable();
            components.push(group);
        }
        Ok(Self {
            tables,
            components,
            last,
        })
    }

    // One mutable binding prefix. Backtracking removes only keys introduced
    // at this depth. A visitor can stop at the first successful completion.
    fn walk(
        &self,
        order: &[usize],
        known: &mut Row,
        first: bool,
        mut visit: impl FnMut(&Row, &[usize]),
    ) -> bool {
        let mut cursor = vec![0; order.len()];
        let mut lengths = vec![known.len(); order.len()];
        let mut chosen = vec![0; order.len()];
        let mut depth = 0;
        loop {
            if depth == order.len() {
                visit(known, &chosen);
                if first || depth == 0 {
                    if depth > 0 {
                        known.truncate(lengths[0]);
                    }
                    return true;
                }
                depth -= 1;
                continue;
            }
            known.truncate(lengths[depth]);
            let i = order[depth];
            let table = &self.tables[i];
            let Some(row) = table.get(cursor[depth]) else {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
                continue;
            };
            cursor[depth] += 1;
            if row
                .iter()
                .any(|(k, x)| known.get(k).is_some_and(|y| y != x))
            {
                continue;
            }
            chosen[depth] = cursor[depth] - 1;
            // When the suffix cannot see any new key it cannot depend on
            // this choice. Preserve the selected row for the witness.
            if first
                && row
                    .keys()
                    .all(|k| known.contains_key(k) || self.last[k] == i)
            {
                cursor[depth] = table.len();
            }
            for (k, x) in row {
                if !known.contains_key(k) {
                    known.insert(k.clone(), x.clone());
                }
            }
            depth += 1;
            if depth < order.len() {
                cursor[depth] = 0;
                lengths[depth] = known.len();
            }
        }
    }

    fn complete(&self, mut known: Row) -> Option<Row> {
        if self.tables.is_empty() {
            return Some(known);
        }
        let mut selected = vec![0; self.tables.len()];
        for group in &self.components {
            if !self.walk(group, &mut known, true, |_, choices| {
                for (&i, &row) in group.iter().zip(choices) {
                    selected[i] = row;
                }
            }) {
                return None;
            }
        }
        // Reconstruct in input order even if the components interleave.
        for (table, i) in self.tables.iter().zip(selected) {
            known.extend(table[i].clone());
        }
        Some(known)
    }
    fn conflict(&self, values: &[Rational]) -> Option<Conflict> {
        let mut core: Row = values
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, v)| (Key::Site(i), v))
            .collect();
        if self.complete(core.clone()).is_some() {
            return None;
        }
        let mut witnesses = vec![];
        let mut terms = vec![];
        // Deleting another term can never invalidate an earlier witness.
        for (i, value) in values.iter().enumerate() {
            let mut trial = core.clone();
            trial.shift_remove(&Key::Site(i));
            if let Some(w) = self.complete(trial.clone()) {
                witnesses.push(w);
                terms.push((i, value.clone()));
            } else {
                core = trial;
            }
        }
        Some(Conflict { terms, witnesses })
    }
}

pub fn join(sites: usize, tables: Tables) -> Result<Vec<Row>> {
    let order: Vec<_> = (0..tables.len()).collect();
    let laws = Laws::new(sites, tables)?;
    // An impossible component rules out the entire Cartesian product.
    if laws.components.len() > 1 && laws.complete(Row::new()).is_none() {
        return Ok(vec![]);
    }
    let mut distinct = HashSet::new();
    let mut answers = vec![];
    laws.walk(&order, &mut Row::new(), false, |row, _| {
        let mut key: Vec<_> = row.clone().into_iter().collect();
        key.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        if distinct.insert(key) {
            answers.push(row.clone());
        }
    });
    Ok(answers)
}

#[derive(Clone)]
pub struct Decoder {
    ports: Vec<usize>,
    weights: Vec<Vec<Rational>>,
    laws: Laws,
    conflicts: Vec<Conflict>,
}
impl Decoder {
    pub fn new(sites: usize, tables: Tables) -> Result<Self> {
        let mut weights = Vec::new();
        weights
            .try_reserve_exact(sites)
            .map_err(|_| "site count exceeds available capacity")?;
        weights.resize_with(sites, Vec::new);
        Self::resume(vec![], weights, tables)
    }
    pub fn resume(ports: Vec<usize>, weights: Vec<Vec<Rational>>, tables: Tables) -> Result<Self> {
        if weights.is_empty() {
            return Err("a decoder needs at least one site".into());
        }
        if weights.iter().any(|r| r.len() != ports.len()) {
            return Err("expected one weight per port".into());
        }
        for (i, &site) in ports.iter().enumerate() {
            let row = weights.get(site).ok_or("port outside the model")?;
            if !row
                .iter()
                .enumerate()
                .all(|(j, x)| if i == j { x.is_one() } else { x.is_zero() })
            {
                return Err("port rows must form the identity matrix".into());
            }
        }
        let laws = Laws::new(weights.len(), tables)?;
        if laws.complete(Row::new()).is_none() {
            return Err("relations have no common completion".into());
        }
        Ok(Self {
            ports,
            weights,
            laws,
            conflicts: vec![],
        })
    }
    pub fn ports(&self) -> &[usize] {
        &self.ports
    }
    pub fn weights(&self) -> &[Vec<Rational>] {
        &self.weights
    }
    pub fn relations(&self) -> &Tables {
        &self.laws.tables
    }
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }
    pub fn read(&self, live: &[Rational]) -> Result<Vec<Rational>> {
        if live.len() != self.ports.len() {
            return Err("expected one value per port".into());
        }
        Ok(self
            .weights
            .iter()
            .map(|r| linear::project(r, live))
            .collect())
    }
    /// Return the index of the excluding conflict, or learn the observation.
    pub fn observe(&mut self, values: &[Rational]) -> Result<Option<usize>> {
        if values.len() != self.weights.len() {
            return Err("expected one value per site".into());
        }
        if !self.laws.tables.is_empty() {
            if let Some(i) = self.conflicts.iter().position(|c| c.matches(values)) {
                return Ok(Some(i));
            }
            if let Some(c) = self.laws.conflict(values) {
                self.conflicts.push(c);
                return Ok(Some(self.conflicts.len() - 1));
            }
        }
        linear::observe(&mut self.weights, &mut self.ports, values)?;
        Ok(None)
    }
}
