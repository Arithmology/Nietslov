//! A versioned problem statement. Only the engine introduces coordinates,
//! expands binders and chooses a search. Both transports use this compiler.
use crate::{goal, Result};
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[path = "manifest_compile.rs"]
mod compile;
#[path = "manifest_read.rs"]
mod read;
#[path = "manifest_sampling.rs"]
mod sampling;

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

/// One of two disjoint inputs. Prose is the entire problem in the first
/// form and retained solely for comparison in the second.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Manifest {
    Statement {
        #[schemars(range(min = 1, max = 1))]
        version: u8,
        #[schemars(length(min = 1))]
        statement: String,
    },
    Declared(Box<Declaration>),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    #[schemars(range(min = 1, max = 1))]
    pub version: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub given: Names<Given>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub unknowns: Names<Unknown>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    pub goal: Goal,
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
    Evaluate(String),
    Find(String),
    Image(String),
    Solve(String),
    Minimum(String),
    Minimizer(String),
    Maximizer(String),
    Maximum(String),
    Count(String),
    Sum(String),
    Expectation(String),
    Probability(String),
}

/// The compiled problem remains visible even when discovery stops early.
pub struct Discovery {
    pub compiled: String,
    pub inferred: Option<Declaration>,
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
        fn plain(v: &serde_yaml_ng::Value, depth: usize) -> bool {
            use serde_yaml_ng::Value::*;
            depth < 32
                && match v {
                    Tagged(_) | Null => false,
                    Mapping(m) => m.iter().all(|(k, v)| k.is_string() && plain(v, depth + 1)),
                    Sequence(s) => s.iter().all(|v| plain(v, depth + 1)),
                    _ => true,
                }
        }
        if !value.is_mapping() || !plain(&value, 0) {
            return Err("expected plain manifest data with string keys".into());
        }
        Self::from_value(&serde_json::to_value(value).map_err(|e| e.to_string())?)
    }

    pub fn from_value(value: &Value) -> Result<Self> {
        if let Some(text) = value.as_str() {
            return Self::parse(text);
        }
        if value["version"] != 1 {
            return Err("expected manifest version 1".into());
        }
        if value.get("goal").is_some() {
            Declaration::deserialize(value)
                .map(Box::new)
                .map(Self::Declared)
                .map_err(|e| e.to_string())
        } else {
            Self::deserialize(value).map_err(|_| {
                "expected only version and statement, or a declaration with goal".into()
            })
        }
    }

    pub fn compile(&self) -> Result<String> {
        self.prepare().map(|(compiled, _)| compiled)
    }

    fn prepare(&self) -> Result<(String, Option<Declaration>)> {
        let (version, statement) = match self {
            Self::Statement { version, statement } => (*version, Some(statement)),
            Self::Declared(d) => (d.version, d.statement.as_ref()),
        };
        if version != 1 || statement.is_some_and(|s| s.trim().is_empty() || s.len() > MAX_BYTES) {
            return Err("expected manifest version 1 and nonempty statement when present".into());
        }
        match self {
            Self::Statement { statement, .. } => {
                if let Some(d) = read::infer(statement).or_else(|| sampling::infer(statement)) {
                    if let Ok(problem) = compile::declaration(&d) {
                        return Ok((problem, Some(d)));
                    }
                }
                Ok((statement.clone(), None))
            }
            Self::Declared(d) => Ok((compile::declaration(d)?, None)),
        }
    }

    pub fn discover(&self, budget: usize) -> Result<Discovery> {
        self.run(|s| goal::discover(s, budget))
    }

    pub fn discover_with_resources(&self, limits: goal::Resources) -> Result<Discovery> {
        self.run(|s| goal::discover_with_resources(s, limits))
    }

    fn run(&self, solve: impl FnOnce(&str) -> goal::Discovery) -> Result<Discovery> {
        let (compiled, inferred) = self.prepare()?;
        Ok(Discovery {
            result: solve(&compiled),
            inferred,
            compiled,
            manifest: self.clone(),
        })
    }
}

impl Discovery {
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
        // An older verbatim certificate is still a proof of the complete
        // original question. Never permit a provenance-only statement here.
        let matches = |m: &Manifest| -> Result<bool> {
            Ok(
                matches!(m,Manifest::Statement{version:1,statement} if !statement.trim().is_empty() && statement.len()<=MAX_BYTES && *statement==self.proof.problem)
                    || m.compile()? == self.proof.problem,
            )
        };
        Ok(self.schema == SCHEMA
            && self.proof.schema == goal::SCHEMA
            && expected.is_none_or(|m| m == &self.manifest)
            && matches(&self.manifest)?
            && match expected {
                Some(m) => matches(m)?,
                None => true,
            })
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
