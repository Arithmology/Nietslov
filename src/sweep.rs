//! Choose observations by their exact partitions of a finite hypothesis space.
//! Each factor is a table of deterministic responses (hypotheses by probes).
//! A joint probe returns one answer per independent factor.
use crate::{Nat, Result};
use indexmap::IndexMap;
use num_traits::One;
use std::sync::Arc;

#[path = "successors.rs"]
mod successors;
pub use successors::{successor_sweep, SuccessorSweep};

#[derive(Clone, Copy, Debug, Default)]
pub enum Objective {
    #[default]
    Worst,
    Mean,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Split {
    pub probe: usize,
    /// Largest number of surviving hypotheses for a single response.
    pub worst: Nat,
    /// Divide by the remaining mass to get the expected surviving mass.
    pub sum_squares: Nat,
}

impl Split {
    fn score(&self, objective: Objective) -> &Nat {
        match objective {
            Objective::Worst => &self.worst,
            Objective::Mean => &self.sum_squares,
        }
    }

    fn consider(self, best: &mut Option<Self>, objective: Objective) {
        if best.as_ref().is_none_or(|old| {
            (self.score(objective), self.probe) < (old.score(objective), old.probe)
        }) {
            *best = Some(self);
        }
    }
}

// Intern each column's answer labels once. Bin storage then depends only on
// distinct answers, even for sparse or very large labels.
struct Table {
    rows: IndexMap<Vec<usize>, usize>,
    columns: Vec<(Vec<usize>, usize)>,
}

#[derive(Clone)]
struct Factor {
    table: Arc<Table>,
    live: Vec<usize>,
}

#[derive(Clone)]
pub struct Sweep {
    factors: Vec<Factor>,
    active: Vec<usize>,
    fixed_mass: Nat,
    width: usize,
}

impl Sweep {
    pub fn new(tables: Vec<Vec<Vec<usize>>>) -> Result<Self> {
        let width = tables.first().and_then(|t| t.first()).map_or(0, Vec::len);
        if width == 0 {
            return Err("expected nonempty response tables".into());
        }
        let mut factors = Vec::new();
        for table in tables {
            if table.is_empty() || table.iter().any(|row| row.len() != width) {
                return Err("every factor needs rows of the same positive width".into());
            }
            let mut rows = IndexMap::new();
            for row in table {
                *rows.entry(row).or_default() += 1;
            }
            let columns = (0..width)
                .map(|p| {
                    let mut ids = indexmap::IndexSet::new();
                    let codes = rows.keys().map(|row| ids.insert_full(row[p]).0).collect();
                    (codes, ids.len())
                })
                .collect();
            factors.push(Factor {
                live: (0..rows.len()).collect(),
                table: Arc::new(Table { rows, columns }),
            });
        }
        let mut sweep = Self {
            active: (0..factors.len()).collect(),
            fixed_mass: Nat::one(),
            factors,
            width,
        };
        sweep.retire_resolved();
        Ok(sweep)
    }

    // A fixed response multiplies every partition by the same mass.
    // Keep the original factor for observations and reconstruction.
    fn retire_resolved(&mut self) {
        self.active.retain(|&i| {
            let f = &self.factors[i];
            if let [j] = f.live.as_slice() {
                self.fixed_mass *= f.table.rows[*j];
                false
            } else {
                true
            }
        });
    }

    fn weighted(&self, mut split: Split) -> Split {
        if !self.fixed_mass.is_one() {
            split.worst *= &self.fixed_mass;
            split.sum_squares *= &self.fixed_mass * &self.fixed_mass;
        }
        split
    }

    pub fn remaining(&self) -> Nat {
        self.factors
            .iter()
            .map(|f| Nat::from(f.live.iter().map(|&i| f.table.rows[i]).sum::<usize>()))
            .product()
    }

    pub fn behaviors(&self) -> Nat {
        self.factors
            .iter()
            .map(|f| Nat::from(f.live.len()))
            .product()
    }

    /// Reject contradictions without partially conditioning other factors.
    pub fn observe(&mut self, probe: usize, answers: &[usize]) -> Result<()> {
        if probe >= self.width || answers.len() != self.factors.len() {
            return Err("expected a valid probe and one answer per factor".into());
        }
        let matches = |f: &Factor, i, answer| f.table.rows.get_index(i).unwrap().0[probe] == answer;
        if self
            .factors
            .iter()
            .zip(answers)
            .any(|(f, &a)| !f.live.iter().any(|&i| matches(f, i, a)))
        {
            return Err("no hypothesis fits this observation".into());
        }
        for (f, &a) in self.factors.iter_mut().zip(answers) {
            f.live
                .retain(|&i| f.table.rows.get_index(i).unwrap().0[probe] == a);
        }
        self.retire_resolved();
        Ok(())
    }

    /// The largest joint bucket and sum of squared joint bucket sizes
    /// both factor. No tuple of hypotheses or responses is materialized.
    fn partition(&self, probe: usize, bins: &mut Vec<usize>) -> Split {
        let mut worst = Nat::one();
        let mut sum_squares = Nat::one();
        for &i in &self.active {
            let f = &self.factors[i];
            let (codes, n) = &f.table.columns[probe];
            bins.clear();
            bins.resize(*n, 0);
            for &i in &f.live {
                bins[codes[i]] += f.table.rows[i];
            }
            worst *= *bins.iter().max().unwrap();
            sum_squares *= bins.iter().map(|&v| (v as u128).pow(2)).sum::<u128>();
        }
        Split {
            probe,
            worst,
            sum_squares,
        }
    }

    pub fn split(&self, probe: usize) -> Result<Split> {
        if probe >= self.width {
            return Err("probe outside response table".into());
        }
        Ok(self.weighted(self.partition(probe, &mut Vec::new())))
    }

    /// Predict every column of each factor once the behavior is identified.
    pub fn resolved(&self) -> Option<Vec<&[usize]>> {
        self.factors
            .iter()
            .map(|f| {
                (f.live.len() == 1).then(|| f.table.rows.get_index(f.live[0]).unwrap().0.as_slice())
            })
            .collect()
    }

    /// None means every remaining row agrees on every possible probe.
    pub fn next_probe(&self, objective: Objective) -> Option<Split> {
        if self.active.is_empty() {
            return None;
        }
        let mut best = None;
        let mut bins = Vec::new();
        for probe in 0..self.width {
            self.partition(probe, &mut bins)
                .consider(&mut best, objective);
        }
        best.map(|s| self.weighted(s))
    }
}
