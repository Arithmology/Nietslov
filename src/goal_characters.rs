//! Measures on partitions, representations and flag conditions.
use super::{Answer, Int, Meter, Result, INVALID};
use crate::Rational;
use num_traits::{One, Zero};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[path = "goal_invariants.rs"]
mod invariants;
pub(super) use invariants::cartan;
#[path = "goal_specht.rs"]
mod specht;
#[path = "goal_tableaux.rs"]
mod tableaux;
#[path = "goal_transpositions.rs"]
mod transpositions;

pub(super) const PREFIX: &str = "Character measure ";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Character {
    Dimension {
        dimension: Fixed,
    },
    Multiplicity {
        multiplicity: Tensor,
    },
    Flags {
        domain: Planes,
        constraints: Vec<Incidence>,
    },
    Words {
        domain: Letters,
        constraints: Vec<Condition>,
    },
    Shapes {
        domain: Symmetric,
        probability: BoxEvent,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fixed {
    pub invariants: Module,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Module {
    Standard { sl: u8 },
    Irreducible { group: String, dimension: u16 },
    TensorPower { degree: u16, of: Box<Module> },
    FreeLie { degree: u16, of: Box<Module> },
    HomogeneousFunctions { degree: u16, of: Box<Module> },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tensor {
    pub of: Specht,
    pub in_tensor: Vec<Specht>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Specht {
    pub specht: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Planes {
    pub grassmannian: [u8; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Incidence {
    pub general_flag: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Letters {
    pub words: Words,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub alphabet: Alphabet,
    pub length: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Alphabet {
    pub transpositions: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    Product { cycles: Vec<Vec<u8>> },
    Transitive,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Symmetric {
    pub permutations: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoxEvent {
    pub all: Vec<Restriction>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Restriction {
    LongestIncreasingAtMost(u16),
    LongestDecreasingAtMost(u16),
}

fn size(p: &[u8]) -> usize {
    p.iter().map(|&x| x as usize).sum()
}
fn partition(p: &[u8]) -> bool {
    p.windows(2).all(|s| s[0] >= s[1])
}
fn fact(n: usize) -> Int {
    (2..=n).fold(Int::one(), |v, k| v * k)
}
fn target(n: u8, cs: &[Condition]) -> Result<(Vec<u8>, bool)> {
    let mut t = None;
    let mut connected = false;
    for c in cs {
        match c {
            Condition::Transitive => connected = true,
            Condition::Product { cycles } => {
                if t.is_some() {
                    return Err(INVALID.into());
                }
                let mut used = BTreeSet::new();
                for a in cycles {
                    if a.is_empty() || a.iter().any(|&v| v == 0 || v > n || !used.insert(v)) {
                        return Err("invalid disjoint cycles".into());
                    }
                }
                let mut p = cycles.iter().map(|a| a.len() as u8).collect::<Vec<_>>();
                p.extend(std::iter::repeat_n(1, n as usize - used.len()));
                p.sort_unstable_by(|a, b| b.cmp(a));
                t = Some(p);
            }
        }
    }
    Ok((t.ok_or(INVALID)?, connected))
}

impl Character {
    fn validate(&self) -> Result<()> {
        match self {
            Self::Dimension { dimension } => return invariants::validate(&dimension.invariants),
            Self::Multiplicity { multiplicity: t } => {
                let n = size(&t.of.specht);
                if t.in_tensor.is_empty()
                    || n == 0
                    || n > u8::MAX as usize
                    || t.in_tensor.iter().chain([&t.of]).any(|p| {
                        !partition(&p.specht) || p.specht.last() == Some(&0) || size(&p.specht) != n
                    })
                {
                    return Err("expected partitions of equal positive size".into());
                }
            }
            Self::Flags {
                domain,
                constraints,
            } => {
                let [r, n] = domain.grassmannian;
                if r == 0
                    || n < r
                    || constraints.iter().any(|a| {
                        let v = &a.general_flag;
                        v.len() > r as usize
                            || !partition(v)
                            || v.first().is_some_and(|&x| x > n - r)
                    })
                {
                    return Err("invalid flag shape".into());
                }
                if constraints
                    .iter()
                    .map(|a| size(&a.general_flag))
                    .sum::<usize>()
                    < r as usize * (n - r) as usize
                {
                    return Err("intersection may have positive dimension".into());
                }
            }
            Self::Words {
                domain,
                constraints,
            } => {
                let n = domain.words.alphabet.transpositions;
                if n == 0 {
                    return Err(INVALID.into());
                }
                target(n, constraints)?;
            }
            Self::Shapes { probability, .. } => {
                if probability.all.is_empty() {
                    return Err(INVALID.into());
                }
            }
        }
        Ok(())
    }
    pub(crate) fn compile(&self) -> Result<String> {
        self.validate()?;
        Ok(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Answer> {
        self.validate()?;
        m.spend(1)?;
        let count = match self {
            Self::Dimension { dimension } => invariants::fixed(&dimension.invariants, m)?,
            Self::Multiplicity { multiplicity } => specht::tensor(multiplicity, m)?,
            Self::Flags {
                domain,
                constraints,
            } => tableaux::intersection(domain.grassmannian, constraints, m)?,
            Self::Words {
                domain,
                constraints,
            } => {
                let (p, connected) = target(domain.words.alphabet.transpositions, constraints)?;
                transpositions::factor(p, domain.words.length as usize, connected, m)?
            }
            Self::Shapes {
                domain,
                probability,
            } => {
                let value = tableaux::shapes(domain.permutations, &probability.all, m)?;
                return Ok(Answer::Value {
                    value: value.to_string(),
                });
            }
        };
        Ok(Answer::Count {
            count: count.to_string(),
        })
    }
}

pub(super) fn bounded_orders(n: u16, limits: &[Restriction], m: &mut Meter) -> Result<Int> {
    m.spend(n as usize + 1)?;
    let population = fact(n.into());
    let mass = tableaux::shapes(n, limits, m)?;
    Ok(mass.numer() * population / mass.denom())
}
