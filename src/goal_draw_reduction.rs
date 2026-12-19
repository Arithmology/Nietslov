//! A block bijection preserves the incidence pattern exactly when every
//! intersection of its membership classes has the same size on both sides.
//! The kernel checks the resulting group. Discovery is outside the proof.
use super::{points, Draw, Set};
use crate::Result;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct DrawReduction {
    pub problem: String,
    pub total: i64,
    pub multiplicity: usize,
    pub candidates: usize,
    pub source: String,
}
impl DrawReduction {
    pub fn verify(&self) -> Result<bool> {
        let expected = crate::goal::draw_reduction(&self.problem)?;
        if *self != expected {
            return Ok(false);
        }
        crate::lean::verify_draw_reduction(&expected.source)
    }
}

/// Certify a reduction of a full draw. The theorem leaves the number of
/// compatible representatives as an explicit mathematical subproblem.
pub fn draw_reduction(problem: &str) -> Result<DrawReduction> {
    parse_draw(problem)?.reduction(problem)
}

pub(super) fn parse_draw(problem: &str) -> Result<Draw> {
    if problem.len() > 16_384 {
        return Err(super::LIMIT.into());
    }
    let body = problem.trim().strip_prefix("Space ").ok_or(super::BAD)?;
    let Some(super::super::Plan::Draw(draw)) = super::read(body)?.space else {
        return Err(super::BAD.into());
    };
    Ok(draw)
}

type Class = (Set, Set);
fn refine(classes: &[Class], a: Set, b: Set) -> Option<Vec<Class>> {
    let mut next = Vec::with_capacity(classes.len() * 2);
    for &(x, y) in classes {
        let (u, v) = (x & a, y & b);
        if u.count_ones() != v.count_ones() {
            return None;
        }
        if u != 0 {
            next.push((u, v))
        }
        if u != x {
            next.push((x ^ u, y ^ v))
        }
    }
    Some(next)
}

struct Search<'a> {
    blocks: &'a [Set],
    degree: Vec<usize>,
    size: usize,
    permutations: Vec<Vec<usize>>,
    room: usize,
}

impl Search<'_> {
    fn visit(&mut self, classes: &[Class], used: Set) -> Result<bool> {
        self.room = self.room.checked_sub(1).ok_or("incidence search limit")?;
        let i = used.count_ones() as usize;
        if i == self.blocks.len() {
            if self.permutations.len() >= 32 {
                return Ok(false);
            }
            let mut permutation = vec![0; self.size];
            // Ties in an incidence class use the same increasing order
            // on both sides. Composition therefore respects ties as well.
            for &(a, b) in classes {
                for (u, v) in points(a).zip(points(b)) {
                    permutation[u] = v;
                }
            }
            self.permutations.push(permutation);
        } else {
            for j in 0..self.blocks.len() {
                if used & (1 << j) != 0 || self.degree[i] != self.degree[j] {
                    continue;
                }
                if let Some(next) = refine(classes, self.blocks[i], self.blocks[j]) {
                    if !self.visit(&next, used | 1 << j)? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }

    // The proof requires a group, never a partial list of symmetries.
    // If too large, fix another block and enumerate its stabilizer afresh.
    fn bounded_group(mut self, all: Set) -> Result<Vec<Vec<usize>>> {
        let mut classes = vec![(all, all)];
        for i in 0..=self.blocks.len() {
            self.permutations.clear();
            if self.visit(&classes, (1 << i) - 1)? {
                return Ok(self.permutations);
            }
            let &b = self.blocks.get(i).ok_or("incidence search limit")?;
            classes = refine(&classes, b, b).ok_or("invalid incidence partition")?;
        }
        Err("incidence search limit".into())
    }
}

pub(super) fn rows(sets: &[Set]) -> Vec<Vec<usize>> {
    sets.iter().map(|&b| points(b).collect()).collect()
}

impl Draw {
    pub(super) fn cover(&self, blocks: &[Set]) -> Result<Vec<Set>> {
        let size = self.xs.len();
        let all = (1u32 << size) - 1;
        blocks
            .iter()
            .find_map(|&seed| {
                let part = super::group(blocks, seed);
                (part.len() * self.width == size && part.iter().fold(0, |t, s| t | s) == all)
                    .then_some(part)
            })
            .ok_or_else(|| "missing partition".into())
    }

    fn reduction(&self, problem: &str) -> Result<DrawReduction> {
        let size = self.xs.len();
        let all = (1u32 << size) - 1;
        let cover = self.cover(&self.blocks)?;
        let total = self.target().ok_or("nonintegral common sum")?;
        let width = self.width;
        // The reduction enumerates each subset once and builds no pair index.
        let mut usage = crate::goal::ResourceUsage::new(Default::default());
        let mut room = usize::MAX;
        let candidates = self.groups(&mut room, &mut usage)?.len();
        let mut blocks = self.blocks.clone();
        let degree = |a: &Set| self.blocks.iter().filter(|&b| a & b == 0).count();
        blocks.sort_by_key(degree);
        let search = Search {
            degree: blocks.iter().map(degree).collect(),
            blocks: &blocks,
            size,
            permutations: vec![],
            room: 65_536,
        };
        let gs = search.bounded_group(all)?;
        let multiplicity = gs.len();
        let w = &self.xs;
        let bs = rows(&self.blocks);
        let cs = rows(&cover);
        let source = format!(
            "{}
open Nietslov.Draw
def weights : List Int := {w:?}
def blocks : Rows := {bs:?}
def cover : Rows := {cs:?}
def symmetries : Rows := {gs:?}
theorem fixed : Cover weights blocks cover ({total}) := by decide +kernel
theorem action : Group weights.length blocks symmetries := by decide +kernel
theorem uniform : ∀ b ∈ blocks, b.length={width} ∧ b.Nodup := by decide +kernel
abbrev eligible := Catalog weights {width} ({total})
theorem certified :
    eligible.Nodup ∧ eligible.length = {candidates} ∧
    Exactly (Solution weights blocks) (residual weights blocks symmetries ({total}) * symmetries.length) ∧
    ∀ k, Exactly (Solution weights blocks) (k * {multiplicity}) ↔
      Exactly (Join weights blocks symmetries eligible) k := by
  refine ⟨choices_nodup _ List.nodup_range _ _,?_,cardinality fixed action,reduce_to_join fixed action uniform⟩
  unfold eligible Catalog
  rw [ways_eq]
  decide +kernel
#print axioms certified
",
            include_str!("../lean/DrawReduction.lean")
        );
        Ok(DrawReduction {
            problem: problem.into(),
            total,
            multiplicity,
            candidates,
            source,
        })
    }
}
