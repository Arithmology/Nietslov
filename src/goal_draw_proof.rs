//! Translate a classified draw into a kernel-checkable partition search.
use super::{
    reduction::{parse_draw, rows},
    Answer, Catalog, Set, Shape, BAD,
};
use crate::{
    goal::{ResourceUsage, Resources},
    Result,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PartitionScope {
    Algorithm,
    FirstPair,
    Count,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PartitionProof {
    pub problem: String,
    pub scope: PartitionScope,
    pub budget: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<String>,
    /// Zero-based index sets in their two cover roles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partitions: Option<[Vec<Vec<usize>>; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transversals: Option<Vec<Vec<usize>>>,
    pub source: String,
}

impl PartitionProof {
    /// Regenerate the theorem before checking it. A proof only covers its scope.
    pub fn verify(&self) -> Result<bool> {
        self.verify_with_resources(Resources::with_work(self.budget))
    }

    pub fn verify_with_resources(&self, limits: Resources) -> Result<bool> {
        let mut expected = partition_proof_with_resources(&self.problem, self.scope, limits)?;
        // The recorded construction budget is metadata, not replay authority.
        expected.budget = self.budget;
        if *self != expected {
            return Ok(false);
        }
        crate::lean::verify_draw_reduction(&expected.source)
    }
}

/// Generate a partition theorem, optionally with a numerical claim. Native
/// counts serve as proof goals. The kernel recomputes them independently.
pub fn partition_proof(
    problem: &str,
    scope: PartitionScope,
    budget: usize,
) -> Result<PartitionProof> {
    partition_proof_with_resources(problem, scope, Resources::with_work(budget))
}

pub fn partition_proof_with_resources(
    problem: &str,
    scope: PartitionScope,
    limits: Resources,
) -> Result<PartitionProof> {
    let budget = limits.work;
    let mut usage = ResourceUsage::new(limits);
    let draw = parse_draw(problem)?;
    let total = draw.target().ok_or("nonintegral common sum")?;
    let width = draw.width;
    let mut left = budget;
    let first = draw.cover(&draw.blocks)?;
    let mut rest: Vec<_> = draw
        .blocks
        .iter()
        .copied()
        .filter(|x| !first.contains(x))
        .collect();
    let second = if rest.is_empty() {
        vec![]
    } else {
        draw.cover(&rest)?
    };
    rest.retain(|x| !second.contains(x));
    let weights = &draw.xs;
    let blocks = rows(&draw.blocks);
    let cs = rows(&first);
    let ds = rows(&second);
    let es = rows(&rest);
    let mut source = format!(
        "{}{}
open Nietslov.Draw
def weights : List Int := {weights:?}
def blocks : Rows := {blocks:?}
def cover : Rows := {cs:?}
def other : Rows := {ds:?}
def extra : Rows := {es:?}
abbrev catalog := Catalog weights {width} ({total})
abbrev result := partitionCount weights.length cover other extra catalog
theorem exact_result : Exactly (Solution weights blocks) result :=
  count_by_partitions (k:={width}) (t:=({total})) (by decide +kernel) (by decide +kernel)
    (by decide +kernel) (by decide +kernel) (by decide +kernel)
",
        include_str!("../lean/DrawReduction.lean"),
        include_str!("../lean/DrawPartitions.lean")
    );
    let mut count = None;
    let mut subtotal = None;
    let mut partitions = None;
    let mut candidates = None;
    match scope {
        PartitionScope::Algorithm => {
            source +=
                "theorem certified : Exactly (Solution weights blocks) result := exact_result\n"
        }
        PartitionScope::Count => {
            let Answer::Count { count: n } = draw.solve(&mut left, &mut vec![], &mut usage)? else {
                return Err(BAD.into());
            };
            source += &format!(
                "theorem certified : Exactly (Solution weights blocks) {n} := by
  have E : result = {n} := by decide +kernel
  rw [← E]
  exact exact_result
"
            );
            count = Some(n);
        }
        PartitionScope::FirstPair => {
            if matches!(draw.shape, Shape::OneCover) {
                return Err("two partitions required".into());
            }
            let sets = draw.groups(&mut left, &mut usage)?;
            let pair = Catalog::new(&draw, &sets, &mut left, &mut usage)?.first_pair(left)?;
            let rs = rows(&pair.rows);
            let cols = rows(&pair.cols);
            let hits = transversals(&sets, &pair.rows, &pair.cols);
            let n = pair.count;
            source += &format!(
                "def rows : Rows := {rs:?}
def cols : Rows := {cols:?}
def hits : Rows := {hits:?}
set_option Elab.async false
theorem list_exact : transverse rows cols catalog = hits := by decide +kernel
theorem assignments : labelCount weights.length cover other extra rows cols hits = {n} := by decide +kernel
theorem certified : Exactly (Paired weights blocks cover other rows cols) {n} := by
  have E := pair_count (w:=weights) (bs:=blocks) (cs:=cover) (ds:=other) (es:=extra)
    (rows:=rows) (cols:=cols) (k:={width}) (t:=({total})) (by decide +kernel) (by decide +kernel)
    (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel)
  rw [show transverse rows cols (Catalog weights {width} ({total})) = hits from list_exact,assignments] at E
  exact E
");
            subtotal = Some(n.to_string());
            partitions = Some([rs, cols]);
            candidates = Some(hits);
        }
    }
    source += "#print axioms certified\n";
    Ok(PartitionProof {
        problem: problem.into(),
        scope,
        budget,
        count,
        subtotal,
        partitions,
        transversals: candidates,
        source,
    })
}

// The catalog skips a position before taking it. This is reverse
// lexicographic order on increasing lists of fixed length.
fn transversals(sets: &[Set], rs: &[Set], cs: &[Set]) -> Vec<Vec<usize>> {
    let transversal: Vec<_> = sets
        .iter()
        .copied()
        .filter(|&x| rs.iter().chain(cs).all(|s| (s & x).is_power_of_two()))
        .collect();
    let mut hits = rows(&transversal);
    hits.sort_unstable_by(|x, y| y.cmp(x));
    hits
}
