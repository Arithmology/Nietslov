//! A versioned problem statement. Only the engine introduces coordinates,
//! expands binders and chooses a search. Both transports use this compiler.
use crate::{goal, Result};
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[path = "manifest_compile.rs"]
mod compile;
pub const SCHEMA: &str = "nietslov/manifest/v1";
const MAX_BYTES: usize = 2_097_152;
type Names<T> = IndexMap<String, T>;

// Enumerate permutations of a small number of columns or vertices.
fn permutations(n: usize, mut visit: impl FnMut(&[usize])) {
    fn walk(p: &mut [usize], i: usize, visit: &mut impl FnMut(&[usize])) {
        if i == p.len() {
            visit(p);
            return;
        }
        for j in i..p.len() {
            p.swap(i, j);
            walk(p, i + 1, visit);
            p.swap(i, j);
        }
    }
    walk(&mut (0..n).collect::<Vec<_>>(), 0, &mut visit);
}

// Iterate increasing k-tuples without expanding any powerset.
fn subsets(n: usize, k: usize, mut visit: impl FnMut(&[usize]) -> Option<()>) -> Option<()> {
    if k == 0 || k > n {
        return None;
    }
    let mut set = (0..k).collect::<Vec<_>>();
    loop {
        visit(&set)?;
        let Some(i) = (0..k).rev().find(|&i| set[i] < n - k + i) else {
            return Some(());
        };
        set[i] += 1;
        for j in i + 1..k {
            set[j] = set[j - 1] + 1;
        }
    }
}

/// A complete formal problem supplied by the caller.
pub type Manifest = Declaration;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    #[schemars(range(min = 1, max = 1))]
    pub version: u8,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub given: Names<Given>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub unknowns: Names<Unknown>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub definitions: Names<Definition>,
    pub goal: Goal,
}

/// A named expression, possibly indexed over a finite domain. It
/// introduces no unknowns, equations or independent choices.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub indices: Names<String>,
    #[serde(default, rename = "where", skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Entry {
    Integer(i64),
    Symbol(String),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Given {
    Matrix { entries: Vec<Vec<Entry>> },
    Map { parameter: String, formula: String },
    Integer(i64),
    Exact(String),
    Values(Vec<i64>),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged)]
pub enum Domain {
    Named(String),
    Values(Vec<i64>),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged)]
pub enum Axes {
    One(String),
    Several(Vec<String>),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Sampling {
    Draw,
    Pick,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    Real,
    Rational,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    pub domain: String,
    pub initial: Vec<i64>,
    pub index: String,
    pub rule: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Object {
    Sequence(Sequence),
    Series {
        variable: String,
    },
    Matrix {
        rows: usize,
        columns: usize,
        domain: Domain,
        #[serde(default)]
        symmetric: bool,
    },
    Vectors {
        count: usize,
        dimension: usize,
    },
    Polynomial {
        field: Field,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_degree: Option<u8>,
    },
    Function {
        from: Axes,
        to: Domain,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sampling: Option<Sampling>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged)]
pub enum Unknown {
    Scalar(Domain),
    Object(Object),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Constraint {
    Formula(String),
    Each {
        forall: Names<String>,
        #[serde(default, rename = "where", skip_serializing_if = "Option::is_none")]
        filter: Option<String>,
        require: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Goal {
    Measure(Box<goal::measure::Measure>),
    Integral(Box<goal::measure::integrals::Integral>),
    Evaluate(String),
    Find(String),
    /// All attained values, or a cofinite image with sorted exclusions
    /// for independent linear auxiliary equations over a coordinate.
    /// Rational witness width depends on degree. Image equations can reuse closed exact
    /// expressions, including named definitions with no unknowns.
    /// With one rational coordinate, include an equation and optional
    /// polynomial comparisons (<, <=, >, >=, !=) before mapping its finite roots.
    Image(String),
    Solve(String),
    /// Ask whether the constraints have no satisfying assignment.
    Impossible(#[schemars(extend("const" = true))] bool),
    Minimum(String),
    /// An attaining assignment, or empty for a proved infeasible finite space.
    Minimizer(String),
    /// An attaining assignment, or empty for a proved infeasible finite space.
    Maximizer(String),
    Maximum(String),
    Count(String),
    Volume(Volume),
    Sum(String),
    Expectation(String),
    Probability(String),
    #[serde(untagged)]
    Observable(Box<goal::measure::Observable>),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Volume {
    NormalizedLattice,
}

/// One original coordinate and the symbol used for it by the compiler.
#[derive(Clone, Debug, Serialize)]
pub struct Coordinate {
    pub object: String,
    pub indices: Vec<i64>,
    pub symbol: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Compilation {
    pub compiled: String,
    pub coordinates: Vec<Coordinate>,
}

/// The compiled problem remains visible even when discovery stops early.
pub struct Discovery {
    pub compiled: String,
    pub result: goal::Discovery,
    manifest: Manifest,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub schema: String,
    pub manifest: Manifest,
    pub proof: goal::Certificate,
}

pub fn schema() -> Value {
    serde_json::json!(schemars::schema_for!(Manifest))
}

impl Manifest {
    /// Accept a single data document. Resolve no files, tags or includes.
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err("manifest input limit".into());
        }
        let value: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
        if !value.is_mapping() {
            return Err("expected a manifest mapping".into());
        }
        fn keys(data: &serde_yaml_ng::Value) -> bool {
            use serde_yaml_ng::Value::*;
            match data {
                Tagged(_) => false,
                Mapping(m) => m.iter().all(|(k, v)| k.is_string() && keys(v)),
                Sequence(s) => s.iter().all(keys),
                _ => true,
            }
        }
        if !keys(&value) {
            return Err("expected plain data with string keys".into());
        }
        Self::from_value(&serde_json::to_value(value).map_err(|e| e.to_string())?)
    }

    pub fn from_value(value: &Value) -> Result<Self> {
        if let Some(text) = value.as_str() {
            return Self::parse(text);
        }
        fn plain(v: &Value, depth: usize) -> bool {
            depth < 32
                && match v {
                    Value::Null => false,
                    Value::Object(o) => o.values().all(|v| plain(v, depth + 1)),
                    Value::Array(a) => a.iter().all(|v| plain(v, depth + 1)),
                    _ => true,
                }
        }
        if !plain(value, 0)
            || serde_json::to_vec(value).map_err(|e| e.to_string())?.len() > MAX_BYTES
        {
            return Err("expected bounded manifest data without nulls".into());
        }
        if value["version"] != 1 {
            return Err("expected manifest version 1".into());
        }
        Self::deserialize(value).map_err(|e| e.to_string())
    }

    /// Validate and lower the declaration without running search.
    pub fn compile(&self) -> Result<String> {
        if self.version != 1 {
            return Err("expected manifest version 1".into());
        }
        compile::declaration(self, None)
    }

    /// Collect coordinate provenance only when requested by the caller.
    pub fn inspect(&self) -> Result<Compilation> {
        if self.version != 1 {
            return Err("expected manifest version 1".into());
        }
        let mut coordinates = vec![];
        let compiled = compile::declaration(self, Some(&mut coordinates))?;
        Ok(Compilation {
            compiled,
            coordinates,
        })
    }

    pub fn discover(&self, budget: usize) -> Result<Discovery> {
        self.run(|s| goal::discover(s, budget))
    }

    pub fn discover_with_resources(&self, limits: goal::Resources) -> Result<Discovery> {
        self.run(|s| goal::discover_with_resources(s, limits))
    }

    fn run(&self, solve: impl FnOnce(&str) -> goal::Discovery) -> Result<Discovery> {
        let compiled = self.compile()?;
        Ok(Discovery {
            result: solve(&compiled),
            compiled,
            manifest: self.clone(),
        })
    }
}

impl Discovery {
    /// Only a certified empty set or a checked counterexample decides the question.
    pub fn impossible(&self) -> Option<bool> {
        if self.manifest.goal != Goal::Impossible(true) {
            return None;
        }
        match &self.result.certificate.as_ref()?.answer {
            goal::Answer::Empty => Some(true),
            goal::Answer::Witness { .. } => Some(false),
            goal::Answer::Count { count } => Some(count == "0"),
            _ => None,
        }
    }

    pub fn certificate(&self) -> Option<Certificate> {
        Some(Certificate {
            schema: SCHEMA.into(),
            manifest: self.manifest.clone(),
            proof: self.result.certificate.clone()?,
        })
    }
}

impl Certificate {
    pub(crate) fn bound(&self, expected: Option<&Manifest>) -> Result<bool> {
        if self.schema != SCHEMA
            || self.proof.schema != goal::SCHEMA
            || expected.is_some_and(|m| m != &self.manifest)
            || self.manifest.compile()? != self.proof.problem
        {
            return Ok(false);
        }
        // Map equality ignores order. Recheck the supplied declaration when
        // present, since variable order can affect the compiled coordinates.
        match expected {
            Some(m) => Ok(m.compile()? == self.proof.problem),
            None => Ok(true),
        }
    }

    /// Check the submitted input as well as the compiled mathematical proof.
    pub fn verify_against(
        &self,
        expected: &Manifest,
        limits: Option<goal::Resources>,
    ) -> Result<bool> {
        Ok(self.bound(Some(expected))? && self.proof.verify_native(limits)?)
    }
}
