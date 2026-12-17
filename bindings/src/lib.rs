//! CPython bridge. Keep prepared graphs and streaming decoders in Rust.
use nietslov::{finite, grid, linear, relation::Decoder, wire, Int, Nat};
use pyo3::{exceptions::PyValueError, prelude::*, types::PyDict};
use serde_json::Value;

fn error(e: impl ToString) -> PyErr {
    PyValueError::new_err(e.to_string())
}
fn parse(raw: &str) -> PyResult<Value> {
    serde_json::from_str(raw).map_err(error)
}

#[pyfunction]
fn invoke(op: &str, request: &str) -> PyResult<String> {
    wire::solve(op, &parse(request)?)
        .map(|v| v.to_string())
        .map_err(error)
}

#[pyfunction]
fn binary_span(py: Python<'_>, rows: Vec<Nat>) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    for (i, v) in linear::binary_span(rows) {
        out.set_item(i, v)?;
    }
    Ok(out)
}

#[pyfunction]
fn modular(
    py: Python<'_>,
    rows: Vec<Vec<Int>>,
    queries: Vec<Vec<Int>>,
    modulus: Int,
) -> PyResult<Bound<'_, PyDict>> {
    let model = linear::factor_mod(&rows, &queries, &modulus).map_err(error)?;
    let result = PyDict::new(py);
    result.set_item("ports", model.ports)?;
    result.set_item("weights", model.weights)?;
    result.set_item("queries", model.queries)?;
    Ok(result)
}

#[pyfunction]
fn reachable(
    graph: Vec<Vec<usize>>,
    starts: Vec<usize>,
    allowed: Option<Vec<usize>>,
) -> PyResult<(Vec<usize>, Vec<usize>)> {
    let result = finite::reachable(&graph, &starts, allowed.as_deref()).map_err(error)?;
    Ok((result.states, result.distances))
}
#[pyfunction]
fn cycles(successor: Vec<usize>) -> PyResult<Vec<Vec<usize>>> {
    finite::cycles(&successor).map_err(error)
}

#[pyclass(frozen, module = "nietslov._native")]
struct Graph(grid::Graph);
#[pymethods]
impl Graph {
    #[new]
    fn new(raw: &str) -> PyResult<Self> {
        Ok(Self(wire::graph(&parse(raw)?).map_err(error)?))
    }
    fn point(&self, address: Nat) -> PyResult<Vec<Nat>> {
        self.0.point(&address).map_err(error)
    }
    fn address(&self, point: Vec<Int>) -> PyResult<Option<Nat>> {
        if point.len() != self.0.dimensions() {
            return Err(error("expected one integer per coordinate"));
        }
        let Some(p) = point
            .iter()
            .map(Int::to_biguint)
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        self.0.address(&p).map_err(error)
    }
}

#[pyclass(module = "nietslov._native")]
struct Stream(Decoder);
#[pymethods]
impl Stream {
    #[new]
    fn new(sites: usize, relations: &str) -> PyResult<Self> {
        let tables = wire::tables(&parse(relations)?).map_err(error)?;
        Decoder::new(sites, tables).map(Self).map_err(error)
    }
    #[staticmethod]
    fn resume(raw: &str) -> PyResult<Self> {
        wire::restore(&parse(raw)?).map(Self).map_err(error)
    }
    fn model(&self) -> String {
        wire::model(&self.0).to_string()
    }
    fn ports(&self) -> Vec<usize> {
        self.0.ports().to_vec()
    }
    fn observe(&mut self, values: &str) -> PyResult<Option<usize>> {
        let row = wire::rationals(&parse(values)?).map_err(error)?;
        self.0.observe(&row).map_err(error)
    }
    fn conflict(&self, i: usize) -> PyResult<String> {
        self.0
            .conflicts()
            .get(i)
            .map(|c| wire::conflict(c).to_string())
            .ok_or_else(|| error("unknown conflict"))
    }
    fn read(&self, values: &str) -> PyResult<Vec<String>> {
        let live = wire::rationals(&parse(values)?).map_err(error)?;
        Ok(self
            .0
            .read(&live)
            .map_err(error)?
            .iter()
            .map(ToString::to_string)
            .collect())
    }
}
#[pyfunction]
fn matches(terms: &str, values: &str) -> PyResult<bool> {
    let row = wire::rationals(&parse(values)?).map_err(error)?;
    let terms: Vec<(usize, Value)> = serde_json::from_str(terms).map_err(error)?;
    let c = nietslov::relation::Conflict {
        terms: terms
            .into_iter()
            .map(|(i, v)| Ok((i, nietslov::polynomial::rational(&v).map_err(error)?)))
            .collect::<PyResult<_>>()?,
        witnesses: vec![],
    };
    Ok(c.matches(&row))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Stream>()?;
    m.add_class::<Graph>()?;
    m.add_function(wrap_pyfunction!(invoke, m)?)?;
    m.add_function(wrap_pyfunction!(binary_span, m)?)?;
    m.add_function(wrap_pyfunction!(modular, m)?)?;
    m.add_function(wrap_pyfunction!(reachable, m)?)?;
    m.add_function(wrap_pyfunction!(cycles, m)?)?;
    m.add_function(wrap_pyfunction!(matches, m)?)?;
    Ok(())
}
