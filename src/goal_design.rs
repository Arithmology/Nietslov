//! Optimization on the quotient by common rotations. A Gram matrix
//! certifies attainment, and a separate bound certifies optimality.
use super::{Answer, Goal, Int, Meter, Result, INVALID};
use crate::Rational as Q;
use num_traits::{One, Signed, Zero};
use serde::{Deserialize, Serialize};
#[path = "goal_design_bounds.rs"]
mod bounds;
#[path = "goal_design_orbits.rs"]
mod orbits;

pub(super) const MIN: &str = "Sphere minimum ";
pub(super) const MAX: &str = "Sphere maximum ";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sphere {
    pub count: usize,
    pub dimension: usize,
    pub norm2: String,
    pub upper: String,
    pub strict: bool,
    pub projective: bool,
    pub stat: Statistic,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Statistic {
    Energy(u8),
    DistanceProduct,
    Coherence,
    Frequency(String),
}
fn q(x: impl Into<Int>) -> Q {
    Q::from_integer(x.into())
}
fn rational(s: &str) -> Result<Q> {
    s.parse().map_err(|_| INVALID.into())
}

// Real embedding a+b*phi with phi=(1+sqrt(5))/2.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Field(Q, Q);
impl Field {
    fn number(a: Q) -> Self {
        Self(a, Q::zero())
    }
    fn constant(x: i64) -> Self {
        Self::number(q(x))
    }
    fn sub(&self, r: &Self) -> Self {
        Self(&self.0 - &r.0, &self.1 - &r.1)
    }
    fn add(&self, r: &Self) -> Self {
        Self(&self.0 + &r.0, &self.1 + &r.1)
    }
    fn scale(&self, x: &Q) -> Self {
        Self(&self.0 * x, &self.1 * x)
    }
    fn mul(&self, r: &Self) -> Self {
        let product = &self.1 * &r.1;
        Self(
            &self.0 * &r.0 + &product,
            &self.0 * &r.1 + &self.1 * &r.0 + product,
        )
    }
    fn inverse(&self) -> Result<Self> {
        let conjugate = Self(&self.0 + &self.1, -&self.1);
        let norm = self.mul(&conjugate).0;
        if norm.is_zero() {
            return Err(INVALID.into());
        }
        Ok(conjugate.scale(&norm.recip()))
    }
    fn pow(&self, mut e: usize) -> Self {
        let mut a = self.clone();
        let mut out = Self::constant(1);
        while e > 0 {
            if e % 2 == 1 {
                out = out.mul(&a);
            }
            e /= 2;
            if e != 0 {
                a = a.mul(&a);
            }
        }
        out
    }
    fn real(&self) -> Option<Q> {
        self.1.is_zero().then(|| self.0.clone())
    }
    fn positive(&self) -> bool {
        let a = &self.0 * q(2) + &self.1;
        let b = &self.1;
        if a.is_zero() {
            return b.is_positive();
        }
        if a.is_positive() == b.is_positive() || b.is_zero() {
            return a.is_positive();
        }
        let delta = &a * &a - q(5) * b * b;
        a.is_positive() == delta.is_positive()
    }
    fn exact(&self) -> String {
        if self.1.is_zero() {
            return self.0.to_string();
        }
        let b = &self.1 / q(2);
        format!("({}+({b})*sqrt(5))", &self.0 + &b)
    }
}

struct Design {
    levels: Vec<Field>,
    gram: Vec<Vec<usize>>,
}
impl Design {
    fn distribution(&self) -> Vec<(Field, usize)> {
        let mut counts = vec![0; self.levels.len()];
        for (i, row) in self.gram.iter().enumerate() {
            for &id in &row[..i] {
                counts[id] += 1;
            }
        }
        self.levels
            .iter()
            .cloned()
            .zip(counts)
            .filter(|(_, count)| *count != 0)
            .collect()
    }
    fn answer(&self, value: Q) -> Answer {
        let names = self.levels.iter().map(Field::exact).collect::<Vec<_>>();
        let gram = self
            .gram
            .iter()
            .map(|row| row.iter().map(|&id| names[id].clone()).collect())
            .collect();
        Answer::GramExtremum {
            value: value.to_string(),
            gram,
        }
    }
}
impl Sphere {
    fn sense(&self) -> Goal {
        match self.stat {
            Statistic::Energy(_) | Statistic::Coherence => Goal::Minimum,
            _ => Goal::Maximum,
        }
    }
    pub(crate) fn compile(&self) -> Result<String> {
        let prefix = if self.sense() == Goal::Minimum {
            MIN
        } else {
            MAX
        };
        Ok(format!(
            "{prefix}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ))
    }
    pub(super) fn evaluate(&self, task: Goal, m: &mut Meter) -> Result<Answer> {
        let (n, d) = (self.count, self.dimension);
        let scale = rational(&self.norm2)?;
        let upper = Field::number(rational(&self.upper)?);
        if task != self.sense()
            || !(2..=u16::MAX as usize).contains(&n)
            || !(2..=u8::MAX as usize).contains(&d)
            || !scale.is_positive()
            || matches!(self.stat, Statistic::Energy(0))
        {
            return Err(INVALID.into());
        }
        m.spend(n * n)?;
        m.reserve(n * n * size_of::<usize>())?;
        let mut prove = |candidate: Design, m: &mut Meter| -> Result<Option<Answer>> {
            let dist = candidate.distribution();
            for (x, _) in &dist {
                if x.sub(&upper).positive()
                    || self.strict && x == &upper
                    || self.projective && x.mul(x) == Field::constant(1)
                {
                    return Ok(None);
                }
            }
            Ok(bounds::certify(self, &dist, &scale, m)?.map(|v| candidate.answer(v)))
        };
        if matches!(self.stat, Statistic::Coherence) {
            if let Some(design) = orbits::lines(n, d, m)? {
                if let Some(v) = prove(design, m)? {
                    return Ok(v);
                }
            }
        }
        if let Some(v) = orbits::search(n, d, m, &mut prove)? {
            return Ok(v);
        }
        Err("no matching spherical bound and witness".into())
    }
}
