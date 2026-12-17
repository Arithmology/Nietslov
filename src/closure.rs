//! Learn an unknown closure operator on up to 64 sites. A probe returns
//! the least settled superset of its seed. A passive reading X only tells
//! us that X settles to itself. Sets are bit masks, with site i at bit i.

use crate::Result;

#[derive(Clone, Debug)]
pub struct Explorer {
    full: u64,
    rules: Vec<(u64, u64)>,
    fixed: Vec<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reading {
    /// No compatible closure fixes the query.
    Excluded,
    /// Every compatible closure fixes the query.
    Forced,
    /// Some compatible closures fix the query and others change it.
    Undetermined,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bounds {
    pub lower: u64,
    pub upper: u64,
    pub reading: Reading,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Probe {
    /// Two compatible closures give different responses to this seed.
    Ask(u64),
    /// Every seed has a unique response.
    Complete,
    /// No conclusion within the search budget.
    Exhausted,
}

impl Explorer {
    pub fn new(sites: usize) -> Result<Self> {
        if !(1..=64).contains(&sites) {
            return Err("expected 1 to 64 sites".into());
        }
        Ok(Self {
            full: u64::MAX >> (64 - sites),
            rules: Vec::new(),
            fixed: Vec::new(),
        })
    }

    fn validate(&self, set: u64) -> Result<()> {
        if set & !self.full != 0 {
            return Err("site outside closure domain".into());
        }
        Ok(())
    }

    // A settled set containing the premise must contain the response.
    fn violation(&self, set: u64) -> Option<u64> {
        self.rules.iter().find_map(|&(premise, response)| {
            (premise & !set == 0 && response & !set != 0).then_some(premise)
        })
    }

    fn upper(&self, seed: u64) -> u64 {
        self.fixed
            .iter()
            .filter(|&&x| seed & !x == 0)
            .fold(self.full, |a, x| a & x)
    }

    /// Reject inconsistent evidence without changing the model. The new
    /// response must satisfy all old rules and all old responses must
    /// satisfy the new rule. These conditions also suffice by construction
    /// of the two models in bounds().
    pub fn observe(&mut self, seed: u64, response: u64) -> Result<()> {
        self.validate(seed | response)?;
        if seed & !response != 0 {
            return Err("response omits a seed site".into());
        }
        if self.violation(response).is_some() || response & !self.upper(seed) != 0 {
            return Err("response contradicts an earlier observation".into());
        }
        // A smaller seed producing the same response subsumes larger
        // premises. The fixed response remains evidence in either case.
        if seed != response && self.lower(seed) != response {
            self.rules.retain(|&(a, b)| b != response || seed & !a != 0);
            self.rules.push((seed, response));
        }
        if response != self.full && !self.fixed.contains(&response) {
            self.fixed.push(response);
        }
        Ok(())
    }

    fn lower(&self, seed: u64) -> u64 {
        let mut lower = seed;
        loop {
            let before = lower;
            for &(premise, response) in &self.rules {
                if premise & !lower == 0 {
                    lower |= response;
                }
            }
            if lower == before {
                break;
            }
        }
        lower
    }

    /// Sharp bounds over *all* closures compatible with the observations.
    /// Forward chaining gives the least model. Intersecting the observed
    /// fixed supersets gives the greatest. Each model fits every probe.
    pub fn bounds(&self, seed: u64) -> Result<Bounds> {
        self.validate(seed)?;
        let lower = self.lower(seed);
        let upper = self.upper(seed);
        let reading = if lower != seed {
            Reading::Excluded
        } else if upper == seed {
            Reading::Forced
        } else {
            Reading::Undetermined
        };
        Ok(Bounds {
            lower,
            upper,
            reading,
        })
    }

    /// Look for a lower-fixed set missing a site that the upper model adds.
    /// If there is none, upper(lower(X)) = lower(X) for every X, so the
    /// models agree everywhere. The budget counts search nodes per call.
    pub fn next_probe(&self, mut budget: usize) -> Probe {
        let bottom = self.lower(0);
        let mut sites = self.full & !bottom;
        while sites != 0 {
            let bit = sites & sites.wrapping_neg();
            sites ^= bit;
            let result = self.search(self.full ^ bit, bottom, bit, &mut budget);
            if result != Probe::Complete {
                return result;
            }
        }
        Probe::Complete
    }

    // Search the interval [keep, set] for a lower-fixed X with bit in
    // upper(X). A known fixed superset missing bit covers the interval.
    // A nonempty lower endpoint can reveal a smaller premise. Defer
    // the empty probe until the interval narrows to it.
    fn search(&self, set: u64, keep: u64, bit: u64, budget: &mut usize) -> Probe {
        if *budget == 0 {
            return Probe::Exhausted;
        }
        *budget -= 1;
        let covered = |x| self.fixed.iter().any(|&y| y & bit == 0 && x & !y == 0);
        if keep & !set != 0 || covered(set) {
            return Probe::Complete;
        }
        let Some(premise) = self.violation(set) else {
            return Probe::Ask(set);
        };
        if keep != 0 && !covered(keep) {
            return Probe::Ask(keep);
        }
        // Every settled subset must drop a premise site. Since keep is
        // lower-fixed, it cannot contain this entire premise.
        let choices = premise & !keep;
        debug_assert_ne!(choices, 0);
        let split = choices & choices.wrapping_neg();
        if choices != split {
            let result = self.search(set, self.lower(keep | split), bit, budget);
            if result != Probe::Complete {
                return result;
            }
        }
        self.search(set ^ split, keep, bit, budget)
    }
}
