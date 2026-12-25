//! Closed measures on finite domains. The domain, constraints and group
//! action are independent data. No domain is enumerated by the compiler.
use super::{Answer, Certificate, Discovery, Goal, ResourceUsage, Resources, SCHEMA};
use crate::{Int, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[path = "goal_characters.rs"]
pub mod characters;
#[path = "goal_circulant.rs"]
pub mod circulant;
#[path = "goal_cycles.rs"]
mod cycles;
#[path = "goal_design.rs"]
pub(crate) mod design;
#[path = "goal_enumeration.rs"]
pub mod enumeration;
#[path = "goal_graph_fields.rs"]
pub mod fields;
#[path = "goal_integrals.rs"]
pub mod integrals;
#[path = "goal_transfers.rs"]
pub mod transfers;
#[path = "goal_margin_volume.rs"]
pub(crate) mod volume;

/// Additional closed measures whose domain isn't a finite relation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Observable {
    Selection { measure: circulant::Objective },
    Transfer { measure: transfers::Transfer },
    Character { measure: characters::Character },
    Enumeration { measure: enumeration::Enumeration },
}
impl Observable {
    pub(crate) fn compile(&self) -> Result<String> {
        match self {
            Self::Selection { measure } => measure.compile(),
            Self::Transfer { measure } => measure.compile(),
            Self::Character { measure } => measure.compile(),
            Self::Enumeration { measure } => measure.compile(),
        }
    }
}

const PREFIX: &str = "Cardinality ";
const INVALID: &str = "unsupported domain, predicate or action";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub domain: Domain,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Predicate>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quotient: Vec<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probability: Option<fields::Event>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Domain {
    EdgeSets(fields::Graph),
    VertexSets(fields::Graph),
    Paths(fields::Graph),
    Colorings {
        graph: fields::Graph,
        colors: u16,
    },
    Tilings {
        r#box: [u16; 2],
        tiles: Vec<[u16; 2]>,
        permutations: bool,
    },
    Families(Base),
    Orientations(Base),
    Functions {
        domain: Base,
        codomain: u8,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Base {
    Subsets {
        of: u8,
        size: u8,
    },
    Injections {
        length: u8,
        into: u8,
    },
    Product(Vec<u8>),
    #[serde(untagged)]
    Graph(fields::Graph),
}

#[derive(
    Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    Connected,
    StronglyConnected,
    Spanning,
    EvenDegree,
    Degree(u8),
    Outdegree(u8),
    Acyclic,
    Proper,
    Simple,
    Endpoints([[u16; 2]; 2]),
}

#[derive(
    Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Vertices,
    Factors,
    Exchange,
    Axes,
    Values,
}

impl Measure {
    fn normalized(&self) -> Self {
        let mut m = self.clone();
        m.constraints.sort_unstable();
        m.constraints.dedup();
        m.quotient.sort_unstable();
        m.quotient.dedup();
        m
    }
    pub fn compile(&self) -> Result<String> {
        let m = self.normalized();
        let prefix = if let Some(plan) = fields::Plan::new(&m)? {
            if plan.probability() {
                fields::EVENT
            } else {
                PREFIX
            }
        } else {
            cycles::Plan::new(&m)?;
            PREFIX
        };
        Ok(format!(
            "{prefix}{}",
            serde_json::to_string(&m).map_err(|e| e.to_string())?
        ))
    }
}

fn mobius(mut n: usize) -> i32 {
    let mut sign = 1;
    let mut p = 2;
    while p * p <= n {
        if n % p == 0 {
            n /= p;
            if n % p == 0 {
                return 0;
            }
            sign = -sign;
        }
        p += 1;
    }
    if n == 1 {
        sign
    } else {
        -sign
    }
}

struct Meter<'a> {
    usage: &'a mut ResourceUsage,
    work: usize,
    live: usize,
}
impl Meter<'_> {
    fn spend(&mut self, n: usize) -> Result<()> {
        if n > self.usage.limits.work - self.work {
            return Err("budget exhausted".into());
        }
        self.work += n;
        Ok(())
    }
    fn reserve(&mut self, n: usize) -> Result<()> {
        self.live = self.live.checked_add(n).ok_or("table size overflow")?;
        self.usage.table(self.live)
    }
}

pub(super) fn request(problem: &str) -> Option<(Goal, &str)> {
    if let Some(p) = problem.strip_prefix(design::MIN) {
        return Some((Goal::Minimum, p));
    }
    if let Some(p) = problem.strip_prefix(design::MAX) {
        return Some((Goal::Maximum, p));
    }
    if problem.starts_with(volume::PREFIX)
        || problem.starts_with(circulant::PREFIX)
        || problem.starts_with(transfers::PREFIX)
        || problem.starts_with(characters::PREFIX)
        || problem.starts_with(enumeration::PREFIX)
    {
        return Some((Goal::Measure, problem));
    }
    problem
        .strip_prefix(PREFIX)
        .map(|s| (Goal::Count, s))
        .or_else(|| {
            problem
                .strip_prefix(fields::EVENT)
                .map(|_| (Goal::Measure, problem))
        })
        .or_else(|| {
            problem
                .strip_prefix(integrals::PREFIX)
                .map(|s| (Goal::Integral, s))
        })
}
fn evaluate((task, text): (Goal, &str), meter: &mut Meter) -> Result<Answer> {
    if text.len() > 2_097_152 {
        return Err("measure size limit".into());
    }
    if matches!(task, Goal::Minimum | Goal::Maximum) {
        let s: design::Sphere = serde_json::from_str(text).map_err(|e| e.to_string())?;
        return s.evaluate(task, meter);
    }
    let text = if task == Goal::Measure {
        if let Some(raw) = text.strip_prefix(volume::PREFIX) {
            return volume::evaluate(raw, meter);
        }
        if let Some(raw) = text.strip_prefix(circulant::PREFIX) {
            let g: circulant::Objective = serde_json::from_str(raw).map_err(|e| e.to_string())?;
            return g.evaluate(meter);
        }
        if let Some(raw) = text.strip_prefix(transfers::PREFIX) {
            let t: transfers::Transfer = serde_json::from_str(raw).map_err(|e| e.to_string())?;
            return Ok(Answer::Count {
                count: t.plan()?.count(meter)?.to_string(),
            });
        }
        if let Some(raw) = text.strip_prefix(characters::PREFIX) {
            let c: characters::Character = serde_json::from_str(raw).map_err(|e| e.to_string())?;
            return c.evaluate(meter);
        }
        if let Some(raw) = text.strip_prefix(enumeration::PREFIX) {
            let e: enumeration::Enumeration =
                serde_json::from_str(raw).map_err(|e| e.to_string())?;
            return e.evaluate(meter);
        }
        text.strip_prefix(fields::EVENT).ok_or(INVALID)?
    } else {
        text
    };
    if task == Goal::Integral {
        let i: integrals::Integral = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let value = i.evaluate(meter)?;
        return Ok(Answer::Value {
            value: value.to_string(),
        });
    }
    let m: Measure = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if (task == Goal::Measure) != m.probability.is_some() {
        return Err(INVALID.into());
    }
    if let Some(plan) = fields::Plan::new(&m)? {
        return plan.evaluate(meter);
    }
    let count = cycles::Plan::new(&m)?.count(meter)?;
    Ok(Answer::Count {
        count: count.to_string(),
    })
}

pub(super) fn discover(problem: &str, usage: &mut ResourceUsage) -> Option<Discovery> {
    let text = request(problem)?;
    let mut meter = Meter {
        usage,
        work: 0,
        live: 0,
    };
    let mut d = Discovery {
        goal: Some(text.0),
        ..Default::default()
    };
    match evaluate(text, &mut meter) {
        Ok(answer) => {
            d.certificate = Some(Certificate {
                schema: SCHEMA.into(),
                problem: problem.into(),
                answer,
                depth: 0,
                projection: None,
                composition: None,
            })
        }
        Err(e) => d.reason = Some(e),
    }
    d.work = meter.work;
    Some(d)
}

// Rebuild from the complete declaration. The supplied result never
// participates in generating the terms of the calculation.
pub(super) fn replay(c: &Certificate, limits: Resources) -> Option<Result<()>> {
    let text = request(&c.problem)?;
    if c.schema != SCHEMA || c.depth != 0 || c.composition.is_some() || c.projection.is_some() {
        return Some(Err("invalid measure proof".into()));
    }
    let mut usage = ResourceUsage::new(limits);
    Some(
        evaluate(
            text,
            &mut Meter {
                usage: &mut usage,
                work: 0,
                live: 0,
            },
        )
        .and_then(|a| {
            if a == c.answer {
                Ok(())
            } else {
                Err("different measure".into())
            }
        }),
    )
}
