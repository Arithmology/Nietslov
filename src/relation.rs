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

struct Laws {
    tables: Tables,
    last: HashMap<Key, usize>,
}
impl Laws {
    fn new(sites: usize, tables: Tables) -> Result<Self> {
        let mut last = HashMap::new();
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
                    last.insert(k.clone(), i);
                }
            }
        }
        Ok(Self { tables, last })
    }
    // A stack frame contains the prefix and the next alternative to test.
    fn search(&self, known: Row, first: bool) -> Vec<Row> {
        let mut stack = vec![(known, 0)];
        let mut answers = Vec::new();
        let mut distinct = HashSet::new();
        while !stack.is_empty() {
            let depth = stack.len() - 1;
            if depth == self.tables.len() {
                let (row, _) = stack.pop().unwrap();
                if first {
                    return vec![row];
                }
                let mut key: Vec<_> = row.clone().into_iter().collect();
                key.sort_unstable_by(|a, b| a.0.cmp(&b.0));
                if distinct.insert(key) {
                    answers.push(row);
                }
                continue;
            }
            let table = &self.tables[depth];
            let (prefix, cursor) = &mut stack[depth];
            let Some(row) = table.get(*cursor) else {
                stack.pop();
                continue;
            };
            *cursor += 1;
            if row
                .iter()
                .any(|(k, x)| prefix.get(k).is_some_and(|y| y != x))
            {
                continue;
            }
            // If no new binding can affect a later law, no other row could
            // rescue a failed suffix. Only prune when seeking one witness.
            if first
                && row
                    .keys()
                    .all(|k| prefix.contains_key(k) || self.last[k] == depth)
            {
                *cursor = table.len();
            }
            let mut next = prefix.clone();
            next.extend(row.clone());
            stack.push((next, 0));
        }
        answers
    }
    fn complete(&self, known: Row) -> Option<Row> {
        self.search(known, true).pop()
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
    Ok(Laws::new(sites, tables)?.search(Row::new(), false))
}

pub struct Decoder {
    ports: Vec<usize>,
    weights: Vec<Vec<Rational>>,
    laws: Laws,
    conflicts: Vec<Conflict>,
}
impl Decoder {
    pub fn new(sites: usize, tables: Tables) -> Result<Self> {
        if sites == 0 {
            return Err("a decoder needs at least one site".into());
        }
        let laws = Laws::new(sites, tables)?;
        if laws.complete(Row::new()).is_none() {
            return Err("relations have no common completion".into());
        }
        Ok(Self {
            ports: vec![],
            weights: vec![vec![]; sites],
            laws,
            conflicts: vec![],
        })
    }
    pub fn resume(ports: Vec<usize>, weights: Vec<Vec<Rational>>, tables: Tables) -> Result<Self> {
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
        let mut decoder = Self::new(weights.len(), tables)?;
        decoder.ports = ports;
        decoder.weights = weights;
        Ok(decoder)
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
