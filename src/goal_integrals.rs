//! Normalize a joint law by the same finite moment calculation used in
//! the numerator. The caller specifies observables, never a kernel.
use super::{Int, Meter, Result};
use crate::Rational as Q;
use num_integer::Integer;
use num_traits::{One, Zero};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[path = "goal_density.rs"]
mod density;
#[path = "goal_spectral.rs"]
mod spectral;

pub(super) const PREFIX: &str = "Joint integral ";
const INVALID: &str = "unsupported joint integral";
const WIDTH: &str = "moment index overflow";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Integral {
    Mean {
        domain: Matrix,
        expectation: Vec<Observable>,
    },
    Covariance {
        domain: Matrix,
        covariance: [Observable; 2],
    },
    Interval {
        domain: Density,
        probability: Each,
    },
    Path {
        domain: Bridges,
        probability: Throughout,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Matrix {
    Haar(Group),
    HermitianGaussian {
        order: u16,
        diagonal_variance: u32,
        off_diagonal_component_variance: Scalar,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Unitary(u16),
    UnitarySymplectic(u16),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Scalar {
    Integer(i64),
    Ratio(String),
}
impl Scalar {
    fn exact(&self) -> Result<Q> {
        match self {
            Self::Integer(n) => Ok(Q::from_integer((*n).into())),
            Self::Ratio(s) => s.parse::<Q>().map_err(|_| "invalid rational".into()),
        }
    }
}

fn one() -> u16 {
    1
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Observable {
    Trace {
        trace: String,
        #[serde(default = "one")]
        power: u16,
    },
    AbsDet {
        abs_det: String,
        #[serde(default = "one")]
        power: u16,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Density {
    pub product: Vec<Interval>,
    pub density: Weight,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Interval {
    pub interval: [Scalar; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Weight {
    pub each: Vec<Factor>,
    pub pair_difference_power: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Factor {
    pub linear: [i32; 2],
    pub power: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Each {
    pub each_in: Vec<[Scalar; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bridges {
    pub walks: Walks,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Walks {
    pub start: Vec<i32>,
    pub end: Vec<i32>,
    pub increments: [i32; 2],
    pub steps: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Throughout {
    pub every_time: Vec<Predicate>,
}
#[derive(
    Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    Positive,
    StrictlyIncreasing,
}

impl Integral {
    pub fn compile(&self) -> Result<String> {
        match self {
            Self::Mean {
                domain,
                expectation,
            } => {
                spectral::Plan::new(domain, expectation, false)?;
            }
            Self::Covariance { domain, covariance } => {
                spectral::Plan::new(domain, covariance, true)?;
            }
            Self::Interval {
                domain,
                probability,
            } => {
                density::Plan::new(domain, probability)?;
            }
            Self::Path {
                domain,
                probability,
            } => {
                bridges(&domain.walks, probability, None)?;
            }
        }
        Ok(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn evaluate(&self, m: &mut Meter) -> Result<Q> {
        m.spend(1)?;
        match self {
            Self::Mean {
                domain,
                expectation,
            } => spectral::Plan::new(domain, expectation, false)?.evaluate(m),
            Self::Covariance { domain, covariance } => {
                spectral::Plan::new(domain, covariance, true)?.evaluate(m)
            }
            Self::Interval {
                domain,
                probability,
            } => density::Plan::new(domain, probability)?.evaluate(m),
            Self::Path {
                domain,
                probability,
            } => bridges(&domain.walks, probability, Some(m)),
        }
    }
}

fn divide(x: Int, d: &Int) -> Result<Int> {
    if d.is_zero() {
        return Err(INVALID.into());
    }
    let (q, r) = x.div_rem(d);
    if !r.is_zero() {
        return Err("nonintegral elimination".into());
    }
    Ok(q)
}

fn cells(n: usize, m: &mut Meter) -> Result<usize> {
    let size = n.checked_mul(n).ok_or(WIDTH)?;
    m.reserve(size.checked_mul(std::mem::size_of::<Int>()).ok_or(WIDTH)?)?;
    m.spend(size)?;
    Ok(size)
}

// Fraction-free elimination with row interchanges. In particular a
// zero leading principal minor alone does not imply a zero measure.
fn det(mut a: Vec<Int>, n: usize, m: &mut Meter) -> Result<Int> {
    if n == 0 {
        return Ok(Int::one());
    }
    let mut d = Int::one();
    let mut sign = 1;
    for k in 0..n - 1 {
        m.spend((n - k - 1).pow(2))?;
        let Some(i) = (k..n).find(|&i| !a[i * n + k].is_zero()) else {
            return Ok(Int::zero());
        };
        if i != k {
            for j in k..n {
                a.swap(k * n + j, i * n + j);
            }
            sign = -sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                a[i * n + j] = divide(
                    &a[i * n + j] * &a[k * n + k] - &a[i * n + k] * &a[k * n + j],
                    &d,
                )?;
            }
        }
        d = std::mem::take(&mut a[k * n + k]);
    }
    Ok(sign * a.pop().unwrap())
}

// Reflection at the first contact reverses the endpoint permutation.
// Integral equal-parity starts ensure two neighbors cannot cross without
// contact. A positive wall adds the reflected one-particle kernel.
fn bridges(w: &Walks, event: &Throughout, m: Option<&mut Meter>) -> Result<Q> {
    let n = w.start.len();
    let t = usize::from(w.steps);
    let order = event.every_time.contains(&Predicate::StrictlyIncreasing);
    let wall = event.every_time.contains(&Predicate::Positive);
    if n == 0
        || w.end.len() != n
        || !matches!(w.increments, [-1, 1] | [1, -1])
        || order && w.start.iter().any(|&a| (a ^ w.start[0]) & 1 != 0)
    {
        return Err(INVALID.into());
    }
    let index = |x: i64, y: i64| -> Option<usize> {
        let d = y - x;
        (d.unsigned_abs() <= t as u64 && (d + t as i64) % 2 == 0)
            .then_some(((d + t as i64) / 2) as usize)
    };
    let aligned = w.start.iter().zip(&w.end);
    if aligned
        .clone()
        .any(|(&x, &y)| index(x.into(), y.into()).is_none())
    {
        return Err("conditioning event has zero mass".into());
    }
    let Some(m) = m else {
        return Ok(Q::zero());
    };
    for a in [&w.start, &w.end] {
        if wall && a.iter().any(|&x| x <= 0) || order && a.windows(2).any(|p| p[0] >= p[1]) {
            return Ok(Q::zero());
        }
    }
    let mut cache = std::collections::BTreeMap::new();
    let mut kernel = |x: i64, y: i64, m: &mut Meter| -> Result<Int> {
        let Some(k) = index(x, y) else {
            return Ok(Int::zero());
        };
        let k = k.min(t - k);
        if let Some(v) = cache.get(&k) {
            return Ok(Int::clone(v));
        }
        m.spend(k + 1)?;
        let v = (1..=k).fold(Int::one(), |a, i| a * (t + 1 - i) / i);
        m.reserve(40 + v.bits() as usize / 8)?;
        cache.insert(k, v.clone());
        Ok(v)
    };
    let mut denom = Int::one();
    let mut independent = Int::one();
    let mut a = if order {
        Vec::with_capacity(cells(n, m)?)
    } else {
        vec![]
    };
    for (&x, &y) in aligned {
        let x = i64::from(x);
        denom *= kernel(x, y.into(), m)?;
        let mut step = |y: i32| -> Result<Int> {
            let mut v = kernel(x, y.into(), m)?;
            if wall {
                v -= kernel(-x, y.into(), m)?;
            }
            Ok(v)
        };
        if order {
            for &z in &w.end {
                a.push(step(z)?);
            }
        } else {
            independent *= step(y)?;
        }
    }
    let num = if order { det(a, n, m)? } else { independent };
    Ok(Q::new(num, denom))
}
