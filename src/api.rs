//! Shared request API for any transport. Typed applications can call the
//! closure, linear, relation, finite, history, sweep, polynomial, grid and research modules directly.
use crate::{closure::Explorer, grid::Graph, relation::Decoder, wire, Result};
use serde_json::{json, Value};
use std::sync::LazyLock;

#[path = "request.rs"]
mod request;
pub use request::parse_request;

static OPERATIONS: LazyLock<Value> = LazyLock::new(|| {
    let mut catalog: Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/operations.json")))
            .expect("invalid operation catalog");
    catalog["manifest"]["schema"] = crate::manifest::schema();
    catalog["compile_manifest"]["schema"] = catalog["manifest"]["schema"].clone();
    catalog["construct"]["types"] = json!(crate::goal::THEORY_TYPES);
    catalog["construct"]["objects"] = json!(crate::goal::OBJECT_TYPES);
    catalog["construct"]["dimensions"] = json!(crate::goal::MEASURE_TYPES);
    catalog["construct"]["units"] = json!(crate::goal::MEASURE_UNITS);
    catalog
});

/// The complete, versioned interface, including runnable examples.
pub fn describe() -> Value {
    json!({
        "version":env!("CARGO_PKG_VERSION"),
        "revision":env!("NIETSLOV_REVISION"),
        "protocol":1,
        "request":"One JSON object with operation and its named arguments. Indices start at zero. Use integers or rational strings such as 1/3 for exact values.",
        "response":"On success {ok:true,result}. On failure {ok:false,error}. Finite enumeration and decision graphs may use exponential space.",
        "session":"Use nietslov agent --jsonl for one request and response per line. Use model=current for the last successful decode, closure or sweep of the same kind, and graph=current for the last completed index or prepare. An exhausted index clears the current graph. Start a new process to reset.",
        "operations":*OPERATIONS
    })
}

pub fn specification(name: &str) -> Result<&'static Value> {
    OPERATIONS
        .get(name)
        .ok_or_else(|| format!("unknown operation {name}, use describe"))
}

/// One caller owns at most one graph, one decoder, one closure explorer and one sweep.
#[derive(Default)]
pub struct Session {
    pub(crate) graph: Option<Graph>,
    pub(crate) decoder: Option<Decoder>,
    pub(crate) sweep: Option<crate::sweep::Sweep>,
    pub(crate) explorer: Option<Explorer>,
}

/// Execute a self-contained request with no shared state.
pub fn execute(request: &Value) -> Result<Value> {
    Session::default().execute(request)
}
impl Session {
    pub fn execute(&mut self, request: &Value) -> Result<Value> {
        let name = request
            .get("operation")
            .and_then(Value::as_str)
            .ok_or("expected an operation name")?;
        self.call(name, request)
    }

    /// Apply the same validation to requests from the CLI and bindings.
    pub fn call(&mut self, name: &str, args: &Value) -> Result<Value> {
        let spec = specification(name)?;
        let map = args
            .as_object()
            .ok_or("expected a JSON object of arguments")?;
        let required = spec["required"].as_array().unwrap();
        let optional = spec["optional"].as_array().unwrap();
        for key in required {
            let key = key.as_str().unwrap();
            if args[key].is_null() {
                return Err(format!("missing {name} argument {key}"));
            }
        }
        for key in map.keys() {
            if key == "operation" && args[key] == name {
                continue;
            }
            if !required.iter().chain(optional).any(|k| k == key.as_str()) {
                return Err(format!("unknown {name} argument {key}"));
            }
        }
        match name {
            "describe" if args["name"].is_null() => Ok(describe()),
            "describe" => {
                specification(args["name"].as_str().ok_or("expected an operation name")?).cloned()
            }
            #[cfg(feature = "research")]
            "list" => Ok(json!(crate::research::CATALOG)),
            #[cfg(feature = "research")]
            "run" => {
                let name = args["name"].as_str().ok_or("expected an experiment name")?;
                let output = match &args["output"] {
                    Value::Null => None,
                    Value::String(s) if !s.is_empty() => Some(std::path::Path::new(s)),
                    _ => return Err("expected a nonempty output path".into()),
                };
                crate::research::run(name, output)
            }
            _ => wire::solve(self, name, args),
        }
    }
}

#[test]
#[cfg(not(feature = "research"))]
fn standalone_keeps_the_schema_and_excludes_all_studies() {
    assert!(specification("manifest").unwrap()["schema"].is_object());
    for name in ["list", "run"] {
        assert!(execute(&json!({"operation":name})).is_err());
    }
    for spec in OPERATIONS.as_object().unwrap().values() {
        assert!(spec
            .as_object()
            .unwrap()
            .keys()
            .all(|k| !k.ends_with("example")));
    }
}
