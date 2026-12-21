//! Exact enumerative invariants. Each named space specifies its
//! dimension, incidence data and equivalence relation explicitly.
use super::{cycles::choose, mobius, Answer, Int, Meter, Result, INVALID};
use crate::Rational;
use num_traits::{One, Zero};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[path = "goal_curves.rs"]
mod curves;
#[path = "goal_maps.rs"]
mod maps;
#[path = "goal_mirror.rs"]
mod mirror;
pub(super) const PREFIX: &str = "Enumerative measure ";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Enumeration {
    Incidence {
        domain: Space,
        constraints: Vec<Incidence>,
    },
    Surface {
        domain: Surface,
        constraints: [Connected; 1],
        quotient: [Equivalence; 1],
    },
    Dimension {
        dimension: Dimension,
    },
    Coefficients {
        coefficients: Coefficients,
    },
    Ideals {
        domain: Order,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        constraints: Vec<Symmetry>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Space {
    pub curves: Curves,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Curves {
    pub projective_space: u8,
    pub genus: u8,
    pub degree: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Incidence {
    Irreducible,
    GeneralPoints(u16),
    GeneralLinearSpaces { codimension: u8, count: u16 },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub cellular_maps: Maps,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Maps {
    pub edges: u16,
    pub orientable: bool,
    pub genus: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Connected {
    Connected,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Equivalence {
    OrientationPreserving,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub cohomology: Cohomology,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cohomology {
    pub space: Moduli,
    pub field: Field,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub enum Field {
    Q,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moduli {
    pub stable_curves: Stable,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stable {
    pub genus: u8,
    pub marked: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Coefficients {
    pub given: Series,
    pub divisor_convolution: Convolution,
    pub index: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Convolution {
    pub power: i8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub gromov_witten: Intersection,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Intersection {
    pub projective_space: u8,
    pub hypersurfaces: Vec<u8>,
    pub genus: u8,
    pub marks: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub ideals: BoxOrder,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoxOrder {
    pub product: Vec<u16>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Symmetry {
    Symmetric,
}

impl Enumeration {
    fn validate(&self) -> Result<()> {
        match self {
            Self::Incidence {
                domain,
                constraints,
            } => {
                curves::marks(&domain.curves, constraints)?;
            }
            Self::Surface { domain, .. } => {
                let d = &domain.cellular_maps;
                if !d.orientable || d.edges == 0 {
                    return Err(INVALID.into());
                }
            }
            Self::Dimension { dimension } => {
                let s = &dimension.cohomology.space.stable_curves;
                if s.genus != 0 || s.marked < 3 {
                    return Err(INVALID.into());
                }
            }
            Self::Coefficients { coefficients: c } => {
                let x = &c.given.gromov_witten;
                let n = x.projective_space as usize;
                if c.index == 0
                    || x.genus != 0
                    || x.marks != 0
                    || n != 3 + x.hypersurfaces.len()
                    || x.hypersurfaces.contains(&0)
                    || x.hypersurfaces.iter().map(|&i| i as usize).sum::<usize>() != n + 1
                {
                    return Err("expected a complete intersection Calabi-Yau threefold".into());
                }
            }
            Self::Ideals {
                domain,
                constraints,
            } => {
                let axes = &domain.ideals.product;
                if axes.is_empty()
                    || axes.len() > 3
                    || (!constraints.is_empty() && axes.iter().any(|&a| a != axes[0]))
                {
                    return Err(INVALID.into());
                }
            }
        }
        Ok(())
    }
    pub(super) fn compile(&self) -> Result<String> {
        self.validate()?;
        Ok(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Answer> {
        self.validate()?;
        m.spend(1)?;
        let value = match self {
            Self::Incidence {
                domain,
                constraints,
            } => curves::number(&domain.curves, constraints, m)?,
            Self::Surface { domain, .. } => maps::unrooted(&domain.cellular_maps, m)?,
            Self::Dimension { dimension } => {
                stable(dimension.cohomology.space.stable_curves.marked as usize, m)?
            }
            Self::Coefficients { coefficients } => {
                return Ok(Answer::Value {
                    value: mirror::coefficient(coefficients, m)?.to_string(),
                })
            }
            Self::Ideals {
                domain,
                constraints,
            } => ideals(&domain.ideals.product, !constraints.is_empty(), m)?,
        };
        Ok(Answer::Count {
            count: value.to_string(),
        })
    }
}

// MacMahon's box product and Stembridge's totally symmetric product.
// Telescoping the third axis also covers empty sides.
fn ideals(axes: &[u16], symmetric: bool, m: &mut Meter) -> Result<Int> {
    if symmetric && axes.len() == 2 {
        m.spend(axes[0] as usize)?;
        return Ok(Int::one() << (axes[0] as usize));
    }
    let mut xyz = [1; 3];
    for (a, &v) in xyz.iter_mut().zip(axes) {
        *a = v as usize;
    }
    xyz.sort_unstable();
    let [a, b, c] = xyz;
    let mut top = Int::one();
    let mut bottom = Int::one();
    m.spend(a * b)?;
    for i in 1..=a {
        for j in (if symmetric { i } else { 1 })..=b {
            top *= i + j + c - 1;
            bottom *= i + j + (if symmetric { j } else { 1 }) - 2;
        }
    }
    Ok(top / bottom)
}

// Root a stable tree at one marked leaf. An internal vertex with
// j children contributes chi(M_0,j+1)=(-1)^(j-2)(j-2)!.
// The compactification has only even cohomology. The recurrence for
// the partial Bell polynomials marks one of the remaining leaves.
fn stable(marked: usize, m: &mut Meter) -> Result<Int> {
    let n = marked - 1;
    m.reserve((n + 1) * (n + 1) * size_of::<Int>())?;
    m.spend(n * n)?;
    let mut b = vec![vec![Int::zero(); n + 1]; n + 1];
    b[1][1] = Int::one();
    for a in 2..=n {
        let mut sign = Int::one();
        for j in 2..=a {
            m.spend(a - j + 1)?;
            let mut multiplicity = Int::one();
            let mut v = Int::zero();
            for s in 1..=a - j + 1 {
                v += &multiplicity * &b[s][1] * &b[a - s][j - 1];
                multiplicity = multiplicity * (a - s) / s;
            }
            b[a][1] += &sign * &v;
            b[a][j] = v;
            sign = -sign * (j - 1);
        }
    }
    Ok(b[n][1].clone())
}
