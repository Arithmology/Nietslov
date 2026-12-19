//! Caller-owned limits for one goal search or certificate replay.
use super::DEFAULT_BUDGET;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::num::NonZeroUsize;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Resources {
    /// Total search units across attempts and workers.
    pub work: usize,
    /// Retained entries in sum, join, finite-space and draw indexes, excluding allocator
    /// overhead, spare capacity, worker scratch space and other process memory.
    pub table_bytes: usize,
    /// Upper bound for parallel partition counting. None selects automatically.
    pub workers: Option<NonZeroUsize>,
}

impl Default for Resources {
    fn default() -> Self {
        Self {
            work: DEFAULT_BUDGET,
            table_bytes: 32 * 1024 * 1024,
            workers: None,
        }
    }
}

impl Resources {
    pub fn with_work(work: usize) -> Self {
        Self {
            work,
            ..Self::default()
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ResourceUsage {
    pub limits: Resources,
    pub peak_table_bytes: usize,
    pub workers_used: usize,
    /// First allocation that would exceed the limit, including retained entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_table_bytes: Option<usize>,
    /// Exact size of a rejected Cartesian product, possibly larger than usize.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_work: Option<String>,
    /// Last target through which an entire minimum-search box was excluded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_through: Option<String>,
}

impl ResourceUsage {
    pub(super) fn new(limits: Resources) -> Self {
        Self {
            limits,
            peak_table_bytes: 0,
            workers_used: 1,
            required_table_bytes: None,
            required_work: None,
            excluded_through: None,
        }
    }

    pub(super) fn table(&mut self, bytes: usize) -> Result<()> {
        if bytes > self.limits.table_bytes {
            self.required_table_bytes = Some(bytes);
            return Err("table budget exhausted".into());
        }
        self.peak_table_bytes = self.peak_table_bytes.max(bytes);
        Ok(())
    }

    /// The indexes for successive search boxes are never live together.
    pub(super) fn tables(&mut self) -> Tables<'_> {
        Tables {
            usage: self,
            live: 0,
        }
    }
}

pub(super) struct Tables<'a> {
    usage: &'a mut ResourceUsage,
    live: usize,
}

impl Tables<'_> {
    pub(super) fn reserve(&mut self, bytes: usize) -> Result<()> {
        self.live = self.live.checked_add(bytes).ok_or("table size overflow")?;
        self.usage.table(self.live)
    }
}
