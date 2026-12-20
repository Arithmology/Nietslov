//! When every condition asks for exactly one selection, the uncovered
//! conditions determine the entire remaining problem.
use super::{Answer, ResourceUsage, Result};
use crate::{goal::bits as members, Nat};
use std::collections::{BTreeMap, HashMap};

type Set = u128;
const EXHAUSTED: &str = "budget exhausted";

pub(in crate::goal) struct Cover {
    choices: Vec<Set>,
    rows: usize,
}

impl Cover {
    pub(super) fn compile(
        domains: &[Vec<i32>],
        bounds: &BTreeMap<Vec<usize>, (i64, i64)>,
    ) -> Option<Self> {
        if !(1..=Set::BITS as usize).contains(&bounds.len())
            || !domains
                .iter()
                .all(|xs| matches!(xs.as_slice(), [0, 1] | [1, 0]))
        {
            return None;
        }
        let mut choices = vec![0; domains.len()];
        for (i, (indices, &range)) in bounds.iter().enumerate() {
            if range != (1, 1) {
                return None;
            }
            for &j in indices {
                choices[j] |= 1 << i;
            }
        }
        Some(Self {
            choices,
            rows: bounds.len(),
        })
    }

    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        let mut freq = BTreeMap::<Set, usize>::new();
        for &s in &self.choices {
            *freq.entry(s).or_default() += 1;
        }
        let free = freq.remove(&0).unwrap_or_default();
        let mut lists = vec![vec![]; self.rows];
        let mut adj = vec![0; self.rows];
        let size =
            freq.keys().map(|s| s.count_ones() as usize).sum::<usize>() * size_of::<(Set, usize)>();
        usage.table(size)?;
        for (s, m) in freq {
            for i in members(s) {
                lists[i].push((s, m));
                adj[i] |= s;
            }
        }
        // Each stored count is bounded by the number of binary subsets.
        let bytes = size_of::<(Set, Nat)>() + (self.choices.len() + 1).div_ceil(8);
        let mut search = Search {
            lists,
            cache: HashMap::new(),
            limit: ((usage.limits.table_bytes - size) / bytes).min(262144),
        };
        let mut pending = Set::MAX >> (Set::BITS as usize - self.rows);
        let mut count = Nat::from(1u8) << free;
        // Multiplication is valid only between disjoint components of
        // the original incidence graph. Unconstrained axes are free.
        while pending != 0 {
            let mut unseen = pending & pending.wrapping_neg();
            let mut part = 0;
            while unseen != 0 {
                let i = unseen.trailing_zeros() as usize;
                part |= 1 << i;
                unseen = (unseen | adj[i]) & !part;
            }
            let ways = search.visit(part, left);
            usage.table(size + bytes * search.cache.len())?;
            count *= ways?;
            pending &= !part;
            if count == Nat::ZERO {
                break;
            }
        }
        Ok(Answer::Count {
            count: count.to_string(),
        })
    }
}

struct Search {
    lists: Vec<Vec<(Set, usize)>>,
    cache: HashMap<Set, Nat>,
    limit: usize,
}
impl Search {
    fn visit(&mut self, remaining: Set, left: &mut usize) -> Result<Nat> {
        *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
        if remaining == 0 {
            return Ok(Nat::from(1u8));
        }
        if let Some(c) = self.cache.get(&remaining) {
            return Ok(c.clone());
        }
        // Every completion selects exactly one compatible choice at
        // the pivot. Use the tightest remaining requirement.
        let mut pivot = 0;
        let mut best = usize::MAX;
        for i in members(remaining) {
            let mut n = 0;
            let mut scanned = 0;
            for &(s, _) in &self.lists[i] {
                scanned += 1;
                if s & remaining == s {
                    n += 1;
                    if n >= best {
                        break;
                    }
                }
            }
            *left = left.checked_sub(scanned).ok_or(EXHAUSTED)?;
            if n == 0 {
                return Ok(Nat::ZERO);
            }
            if n < best {
                best = n;
                pivot = i;
            }
        }
        let mut count = Nat::ZERO;
        for j in 0..self.lists[pivot].len() {
            let (s, m) = self.lists[pivot][j];
            if s & remaining == s {
                let v = self.visit(remaining ^ s, left)?;
                if m == 1 {
                    count += v;
                } else {
                    count += v * m;
                }
            }
        }
        if self.cache.len() < self.limit {
            self.cache.insert(remaining, count.clone());
        }
        Ok(count)
    }
}
