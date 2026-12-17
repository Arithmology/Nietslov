//! Lossless JSON boundary. Keep JSON containers out of the solvers.
use crate::{
    finite, grid, linear,
    polynomial::{rational, PolynomialTest},
    relation,
    relation::{Conflict, Decoder, Key, Row, Tables},
    Int, Nat, Rational as Q, Result,
};
use serde_json::{json, Map, Value as V};
use std::fmt::Display;
use std::str::FromStr;

pub fn integer(x: &V) -> Result<Int> {
    x.as_number()
        .ok_or("expected an integer")?
        .as_str()
        .parse()
        .map_err(|_| "expected an integer".into())
}
pub fn natural(x: &V) -> Result<Nat> {
    x.as_number()
        .ok_or("expected a nonnegative integer")?
        .as_str()
        .parse()
        .map_err(|_| "expected a nonnegative integer".into())
}
fn size(x: &V) -> Result<usize> {
    x.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| "expected a nonnegative index".into())
}
fn number(x: impl Display) -> V {
    V::Number(serde_json::Number::from_str(&x.to_string()).expect("integer"))
}
fn array(x: &V) -> Result<&[V]> {
    x.as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "expected an array".into())
}
fn list<T>(x: &V, f: impl Fn(&V) -> Result<T>) -> Result<Vec<T>> {
    array(x)?.iter().map(f).collect()
}
pub fn rationals(x: &V) -> Result<Vec<Q>> {
    list(x, rational)
}
fn naturals(x: &V) -> Result<Vec<Nat>> {
    list(x, natural)
}
fn numbers<T: Display>(row: &[T]) -> V {
    V::Array(row.iter().map(number).collect())
}
pub fn strings<T: Display>(row: &[T]) -> V {
    V::Array(row.iter().map(|x| V::String(x.to_string())).collect())
}
fn matrix<T>(rows: &[Vec<T>], f: fn(&[T]) -> V) -> V {
    V::Array(rows.iter().map(|r| f(r)).collect())
}
fn factor<T>(model: linear::Factor<T>, f: fn(&[T]) -> V) -> V {
    let queries: Vec<_> = model.queries.iter().map(|q| q.as_deref().map(f)).collect();
    json!({"ports":model.ports,"weights":matrix(&model.weights,f),"queries":queries})
}

fn parse_row(x: &V) -> Result<Row> {
    let mut row = Row::new();
    for (name, value) in x
        .as_object()
        .ok_or("expected a dictionary of assignments")?
    {
        let k = if !name.is_empty() && name.bytes().all(|x| x.is_ascii_digit()) {
            Key::Site(name.parse().map_err(|_| "invalid site")?)
        } else {
            Key::Hidden(name.clone())
        };
        if row.insert(k, rational(value)?).is_some() {
            return Err("duplicate assignment".into());
        }
    }
    Ok(row)
}
pub fn tables(x: &V) -> Result<Tables> {
    list(x, |t| list(t, parse_row))
}
fn key(k: &Key) -> V {
    match k {
        Key::Site(i) => json!(i),
        Key::Hidden(s) => json!(s),
    }
}
fn row(v: &Row) -> V {
    V::Object(
        v.iter()
            .map(|(k, x)| {
                let label = match k {
                    Key::Site(i) => i.to_string(),
                    Key::Hidden(s) => s.clone(),
                };
                (label, V::String(x.to_string()))
            })
            .collect(),
    )
}
pub fn conflict(c: &Conflict) -> V {
    let terms: Vec<_> = c
        .terms
        .iter()
        .map(|(i, x)| json!([i, x.to_string()]))
        .collect();
    let witnesses: Vec<Vec<_>> = c
        .witnesses
        .iter()
        .map(|r| {
            r.iter()
                .map(|(k, x)| json!([key(k), x.to_string()]))
                .collect()
        })
        .collect();
    json!({"terms":terms,"witnesses":witnesses})
}
pub fn restore(v: &V) -> Result<Decoder> {
    let ports = list(&v["ports"], size)?;
    let weights = list(&v["weights"], rationals)?;
    let laws = v
        .get("relations")
        .map(tables)
        .transpose()?
        .unwrap_or_default();
    Decoder::resume(ports, weights, laws)
}
pub fn model(d: &Decoder) -> V {
    let mut value = json!({"ports":d.ports(),"weights":matrix(d.weights(),strings)});
    if !d.relations().is_empty() {
        value["relations"] = V::Array(
            d.relations()
                .iter()
                .map(|t| V::Array(t.iter().map(row).collect()))
                .collect(),
        );
    }
    value
}
fn decode(args: &V) -> Result<V> {
    let mut decoder = args
        .get("model")
        .filter(|m| !m.is_null())
        .map(restore)
        .transpose()?;
    let laws = args.get("relations").filter(|m| !m.is_null());
    if decoder.is_some() && laws.is_some() {
        return Err("a resumed model already specifies its relations".into());
    }
    let mut rejected = Vec::new();
    let samples = args
        .get("observations")
        .map(array)
        .transpose()?
        .unwrap_or_default();
    for (i, sample) in samples.iter().enumerate() {
        let values = rationals(sample)?;
        if decoder.is_none() {
            decoder = Some(Decoder::new(
                values.len(),
                laws.map(tables).transpose()?.unwrap_or_default(),
            )?);
        }
        if let Some(j) = decoder.as_mut().unwrap().observe(&values)? {
            rejected.push((i, j));
        }
    }
    let d = decoder.ok_or("expected a model or at least one observation")?;
    let mut result = model(&d);
    if !d.relations().is_empty() {
        result["rejected"] = json!(rejected);
        result["conflicts"] = V::Array(d.conflicts().iter().map(conflict).collect());
    }
    if !args["live"].is_null() {
        let live = rationals(&args["live"])?;
        let values = d.read(&live)?;
        result["values"] = if live.is_empty() {
            json!(vec![0; values.len()])
        } else {
            strings(&values)
        };
    }
    Ok(result)
}
fn order(x: &V) -> Result<Vec<grid::Bit>> {
    list(x, |v| match array(v)? {
        [j, h] => Ok((size(j)?, natural(h)?)),
        _ => Err("expected [coordinate, bit]".into()),
    })
}
pub fn graph(x: &V) -> Result<grid::Graph> {
    let nodes = list(&x["nodes"], |v| match array(v)? {
        [d, l, r, n] => Ok((size(d)?, size(l)?, size(r)?, natural(n)?)),
        _ => Err("invalid decision node".into()),
    })?;
    grid::Graph::restore(
        size(&x["dimensions"])?,
        order(&x["order"])?,
        nodes,
        size(&x["root"])?,
        natural(&x["count"])?,
    )
}
fn serialize_graph(g: &grid::Graph) -> V {
    let order: Vec<_> = g
        .order()
        .iter()
        .map(|(j, h)| json!([j, number(h)]))
        .collect();
    let nodes: Vec<_> = g
        .nodes()
        .iter()
        .map(|(d, l, r, n)| json!([d, l, r, number(n)]))
        .collect();
    json!({"dimensions":g.dimensions(),"order":order,"root":g.root(),"nodes":nodes,"count":number(g.count())})
}
// An integer-only expression yields integer interval endpoints. Explicit
// rational constants preserve the rational wire type even at denominator one.
fn integral_expression(expr: &V) -> bool {
    match expr {
        V::Array(items) => items.iter().skip(1).all(integral_expression),
        V::String(s) => s.starts_with('x'),
        V::Number(n) => !n.as_str().contains(['.', 'e', 'E']),
        _ => false,
    }
}
fn index(args: &V) -> Result<V> {
    let order = optional(args, "order", order)?;
    let budget = optional(args, "budget", size)?;
    let trace = args
        .get("trace")
        .map(|x| x.as_bool().ok_or("expected a boolean trace flag"))
        .transpose()?
        .unwrap_or(false);
    let search = grid::index(
        &naturals(&args["bounds"])?,
        &args["expr"],
        order,
        budget,
        trace,
    )?;
    let mut stats = Map::new();
    for (k, v) in search.stats {
        stats.insert(k.to_string(), json!(v));
    }
    stats.insert("finished".into(), json!(search.graph.is_some()));
    let integral = integral_expression(&args["expr"]);
    let endpoint = |q: &Q| {
        if integral && q.is_integer() {
            number(q.numer())
        } else {
            V::String(q.to_string())
        }
    };
    let log = search
        .trace
        .iter()
        .map(|r| {
            let bounds: Map<_, _> =
                r.lo.iter()
                    .zip(&r.hi)
                    .enumerate()
                    .map(|(i, (l, h))| (format!("x{i}"), json!([number(l), number(h)])))
                    .collect();
            json!([bounds, [endpoint(&r.interval.0), endpoint(&r.interval.1)]])
        })
        .collect();
    let mut out = Map::new();
    out.insert(
        "graph".into(),
        search
            .graph
            .as_ref()
            .map(serialize_graph)
            .unwrap_or(V::Null),
    );
    out.insert("stats".into(), V::Object(stats));
    out.insert("trace".into(), V::Array(log));
    Ok(V::Object(out))
}
fn optional<T>(v: &V, k: &str, f: impl FnOnce(&V) -> Result<T>) -> Result<Option<T>> {
    v.get(k).filter(|x| !x.is_null()).map(f).transpose()
}
fn parse<T: serde::de::DeserializeOwned>(v: &V) -> Result<T> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

// A JSON object labels the states. Assign dense indices once, in input order.
struct Labels<'a> {
    ids: indexmap::IndexSet<&'a str>,
}
impl<'a> Labels<'a> {
    fn new(map: &'a Map<String, V>) -> Self {
        Self {
            ids: map.keys().map(String::as_str).collect(),
        }
    }
    fn id(&self, x: &V) -> Result<usize> {
        self.ids
            .get_index_of(x.as_str().ok_or("expected a state name")?)
            .ok_or_else(|| "unknown state".into())
    }
    fn names(&self, ids: &[usize]) -> Vec<&str> {
        ids.iter().map(|&i| self.ids[i]).collect()
    }
}
fn reachable(args: &V) -> Result<V> {
    let graph = &args["graph"];
    if let Some(map) = graph.as_object() {
        let labels = Labels::new(map);
        let ids = |v: &V| list(v, |x| labels.id(x));
        let graph = map.values().map(ids).collect::<Result<Vec<_>>>()?;
        let r = finite::reachable(
            &graph,
            &ids(&args["starts"])?,
            optional(args, "allowed", ids)?.as_deref(),
        )?;
        return Ok(json!({"states":labels.names(&r.states),"distances":r.distances}));
    }
    let g: Vec<Vec<usize>> = parse(graph)?;
    let r = finite::reachable(
        &g,
        &list(&args["starts"], size)?,
        optional(args, "allowed", |v| list(v, size))?.as_deref(),
    )?;
    Ok(json!({"states":r.states,"distances":r.distances}))
}
fn cycles(v: &V) -> Result<V> {
    if let Some(map) = v.as_object() {
        let labels = Labels::new(map);
        let next = map
            .values()
            .map(|x| labels.id(x))
            .collect::<Result<Vec<_>>>()?;
        return Ok(V::Array(
            finite::cycles(&next)?
                .iter()
                .map(|c| json!(labels.names(c)))
                .collect(),
        ));
    }
    Ok(json!(finite::cycles(&list(v, size)?)?))
}

pub fn solve(op: &str, args: &V) -> Result<V> {
    let rows = &args["rows"];
    Ok(match op {
        "factor" => {
            if let Some(modulus) = optional(args, "modulus", integer)? {
                let ints = |row: &V| list(row, integer);
                let queries = optional(args, "queries", |x| list(x, ints))?.unwrap_or_default();
                factor(
                    linear::factor_mod(&list(rows, ints)?, &queries, &modulus)?,
                    numbers,
                )
            } else {
                let queries =
                    optional(args, "queries", |x| list(x, rationals))?.unwrap_or_default();
                factor(linear::factor(&list(rows, rationals)?, &queries)?, strings)
            }
        }
        "nullspace" => {
            let k = linear::nullspace(&list(rows, rationals)?)?;
            json!({"pivots":k.pivots,"free":k.free,"basis":matrix(&k.basis,strings)})
        }
        "binary_span" => V::Object(
            linear::binary_span(naturals(rows)?)
                .into_iter()
                .map(|(bit, v)| (bit.to_string(), number(v)))
                .collect(),
        ),
        "supports" => json!(finite::supports(
            &list(rows, naturals)?,
            &naturals(&args["lower"])?,
            optional(args, "upper", naturals)?.as_deref()
        )?),
        "cycles" => cycles(&args["successor"])?,
        "reachable" => reachable(args)?,
        "distinguish" => json!(finite::distinguish::<V>(
            &parse(&args["left"])?,
            &parse(&args["right"])?
        )?),
        "join" => V::Array(
            relation::join(size(&args["sites"])?, tables(&args["tables"])?)?
                .iter()
                .map(row)
                .collect(),
        ),
        "decode" => decode(args)?,
        "normalize" => {
            let test = PolynomialTest::new(&naturals(&args["bounds"])?, &args["expr"])?;
            let terms: Vec<_> = test
                .terms()
                .iter()
                .map(|(powers, c)| json!([powers, number(c)]))
                .collect();
            json!({"expression":test.expression(),"terms":terms})
        }
        "index" => index(args)?,
        "access" => {
            let graph = graph(&args["graph"])?;
            match (args["point"].is_null(), args["address"].is_null()) {
                (true, false) => numbers(&graph.point(&natural(&args["address"])?)?),
                (false, true) => {
                    let p = list(&args["point"], integer)?;
                    if p.len() != graph.dimensions() {
                        return Err("expected one integer per coordinate".into());
                    }
                    let Some(coords) = p.iter().map(Int::to_biguint).collect::<Option<Vec<_>>>()
                    else {
                        return Ok(V::Null);
                    };
                    graph.address(&coords)?.map(number).unwrap_or(V::Null)
                }
                _ => return Err("supply exactly one address or point".into()),
            }
        }
        _ => return Err(format!("unknown operation {op}")),
    })
}
