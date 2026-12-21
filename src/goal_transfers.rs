//! Count a finite class by forgetting every detail of a prefix that
//! cannot affect its completions. All transitions carry exact multiplicities.
use super::{characters, fields, Base, Int, Meter, Result, INVALID};
use num_traits::{One, Zero};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[path = "goal_matching_cut.rs"]
mod arcs;
#[path = "goal_rank_gaps.rs"]
mod gaps;
#[path = "goal_ideal_layers.rs"]
mod ideals;
#[path = "goal_order_filter.rs"]
mod orders;
#[path = "goal_partitions.rs"]
mod partitions;

pub(super) const PREFIX: &str = "Finite transfer ";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Transfer {
    Partition {
        domain: EdgePartition,
        constraints: [PartCondition; 1],
    },
    Uniform {
        domain: Families,
        constraints: [UniformCondition; 1],
    },
    Ideals {
        domain: IdealDomain,
        constraints: [Cardinality; 1],
    },
    Subsequences {
        domain: Orders,
        constraints: Vec<Subsequence>,
    },
    Order {
        domain: Orders,
        constraints: Vec<Triple>,
    },
    Box {
        domain: BoxTilings,
    },
    Matchings {
        domain: Pairs,
        constraints: Vec<Condition>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EdgePartition {
    pub partitions: Base,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PartCondition {
    pub every_part: Shape,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    Degree(u8),
    Clique(u8),
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Families {
    pub families: Base,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UniformCondition {
    pub codegree: Codegree,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Codegree {
    pub order: u8,
    pub value: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Orders {
    pub permutations: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Subsequence {
    pub avoids: Vec<i64>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Triple {
    pub forall: String,
    pub require: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoxTilings {
    pub tilings: Rods,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rods {
    pub r#box: [u16; 3],
    pub tiles: Vec<[u16; 3]>,
    pub permutations: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pairs {
    pub product: [Matching; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Matching {
    pub perfect_matchings: Edges,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Edges {
    pub subsets: EdgesOf,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EdgesOf {
    pub of: u16,
    pub size: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    NoncrossingEach,
    ConnectedUnion,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IdealDomain {
    pub ideals: UnboundedProduct,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UnboundedProduct {
    pub product: Vec<Chain>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cardinality {
    pub size: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Chain {
    Natural,
}
pub(super) enum Plan {
    Subsequences(gaps::Plan),
    Partition(partitions::Plan),
    Ideals(usize, usize),
    Order(usize, Vec<orders::Rule>),
    Layers {
        length: usize,
        width: usize,
        height: usize,
    },
    Arcs(usize, bool),
}
impl Transfer {
    pub(super) fn compile(&self) -> Result<String> {
        self.plan()?;
        Ok(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn plan(&self) -> Result<Plan> {
        match self {
            Self::Partition {
                domain,
                constraints,
            } => {
                let part = match constraints[0].every_part {
                    Shape::Degree(1) => partitions::Part::Matching,
                    Shape::Clique(3) => partitions::Part::Triangle,
                    _ => return Err(INVALID.into()),
                };
                Ok(Plan::Partition(partitions::Plan::new(
                    &domain.partitions,
                    part,
                )?))
            }
            Self::Uniform {
                domain:
                    Families {
                        families: Base::Subsets { of, size: 3 },
                    },
                constraints:
                    [UniformCondition {
                        codegree: Codegree { order: 2, value: 1 },
                    }],
            } => {
                let pairs = Base::Subsets { of: *of, size: 2 };
                Ok(Plan::Partition(partitions::Plan::new(
                    &pairs,
                    partitions::Part::Triangle,
                )?))
            }
            Self::Ideals {
                domain,
                constraints,
            } if (1..=4).contains(&domain.ideals.product.len()) => Ok(Plan::Ideals(
                domain.ideals.product.len(),
                constraints[0].size.into(),
            )),
            Self::Subsequences {
                domain,
                constraints,
            } => Ok(Plan::Subsequences(gaps::Plan::new(
                domain.permutations,
                constraints,
            )?)),
            Self::Order {
                domain,
                constraints,
            } if domain.permutations <= 128 && !constraints.is_empty() => {
                let rules = constraints
                    .iter()
                    .map(orders::Rule::parse)
                    .collect::<Result<Vec<_>>>()?;
                Ok(Plan::Order(domain.permutations as usize, rules))
            }
            Self::Box {
                domain: BoxTilings { tilings: t },
            } if t.permutations && !t.r#box.contains(&0) => {
                let mut dims = t.r#box;
                let [mut rod] = *t.tiles.as_slice() else {
                    return Err(INVALID.into());
                };
                dims.sort_unstable();
                rod.sort_unstable();
                let [1, 1, length] = rod else {
                    return Err(INVALID.into());
                };
                let [width, side, height] = dims;
                if length == 0 || (length != 1 && side != length) {
                    return Err(INVALID.into());
                }
                Ok(Plan::Layers {
                    length: length.into(),
                    width: width.into(),
                    height: height.into(),
                })
            }
            Self::Matchings {
                domain,
                constraints,
            } if domain.product[0] == domain.product[1]
                && constraints.contains(&Condition::NoncrossingEach) =>
            {
                let edges = &domain.product[0].perfect_matchings.subsets;
                if edges.size != 2 || edges.of == 0 || edges.of > 62 {
                    return Err(INVALID.into());
                }
                Ok(Plan::Arcs(
                    edges.of.into(),
                    constraints.contains(&Condition::ConnectedUnion),
                ))
            }
            _ => Err(INVALID.into()),
        }
    }
}
impl Plan {
    pub(super) fn count(&self, m: &mut Meter) -> Result<Int> {
        match *self {
            Self::Subsequences(ref p) => p.count(m),
            Self::Partition(ref p) => Ok(Int::from(p.count(m)?)),
            Self::Ideals(d, n) => Ok(Int::from(ideals::count(d, n, m)?)),
            Self::Order(n, ref rules) => orders::count(n, rules, m),
            Self::Layers {
                length,
                width,
                height,
            } => layers(length, width, height, m),
            Self::Arcs(n, connected) => arcs::count(n, connected, m),
        }
    }
}

// Rows occupied by a vertical rod have a common residual length along
// their entire row. The crossing orientation becomes possible again only
// when all residuals vanish. Exchange equal rows via binomial weights.
fn layers(length: usize, width: usize, height: usize, m: &mut Meter) -> Result<Int> {
    if length == 1 {
        m.spend(1)?;
        return Ok(Int::one());
    }
    let base = m.live;
    // A row supports at most two choices per layer plus orientation.
    let bytes = 128 + 2 * length + ((width + 1) * height).div_ceil(8);
    m.reserve(bytes + length * 2)?;
    let mut start = vec![0u16; length];
    start[0] = width as u16;
    let mut d = HashMap::from([(start.clone(), Int::one())]);
    for left in (0..height).rev() {
        let mut next = HashMap::new();
        for (profile, v) in &d {
            let free = profile[0] as usize;
            m.spend(length + free + 1)?;
            let mut multiplicity = Int::one();
            for horizontal in 0..=free {
                if horizontal < free && left < length - 1 {
                    continue;
                }
                let mut p = profile.clone();
                p.rotate_left(1);
                p[0] += horizontal as u16;
                p[length - 1] = (free - horizontal) as u16;
                let orientations = if width == length && free == width && horizontal != 0 {
                    2
                } else {
                    1
                };
                let w = if left < length - 1 {
                    Int::one()
                } else {
                    multiplicity.clone()
                };
                use std::collections::hash_map::Entry;
                let value = match next.entry(p) {
                    Entry::Vacant(e) => {
                        m.reserve(bytes)?;
                        e.insert(Int::zero())
                    }
                    Entry::Occupied(e) => e.into_mut(),
                };
                *value += v * w * orientations;
                multiplicity = multiplicity * (free - horizontal) / (horizontal + 1);
            }
        }
        m.live -= bytes * d.len();
        d = next;
    }
    m.live = base;
    Ok(d.remove(&start).unwrap_or_default())
}
