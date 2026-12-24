//! Lossless JSON boundary. Keep JSON containers out of the solvers.
use crate::{
    finite, grid, linear,
    polynomial::{rational, PolynomialTest},
    relation,
    relation::{Conflict, Decoder, Key, Row, Tables},
    Int, Nat, Rational as Q, Result, Session,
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
pub(crate) fn number(x: impl Display) -> V {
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
fn decode(session: &mut Session, args: &V) -> Result<V> {
    let current = args["model"] == "current";
    let laws = args.get("relations").filter(|v| !v.is_null());
    let sites = optional(args, "sites", size)?;
    if !args["model"].is_null() && (laws.is_some() || sites.is_some()) {
        return Err("a resumed model already specifies its sites and relations".into());
    }
    let samples = args
        .get("observations")
        .map(|v| list(v, rationals))
        .transpose()?
        .unwrap_or_default();
    let live = optional(args, "live", rationals)?;
    // Validate the whole batch before changing a live stream. Only a
    // simultaneous update and read can fail after new ports are discovered.
    let mut fresh = if current {
        let d = session.decoder.as_ref().ok_or("no current decoder")?;
        if live.is_some() && !samples.is_empty() {
            Some(d.clone())
        } else {
            None
        }
    } else if !args["model"].is_null() {
        Some(restore(&args["model"])?)
    } else {
        let n = sites
            .or_else(|| samples.first().map(Vec::len))
            .ok_or("expected sites, a model or at least one observation")?;
        Some(Decoder::new(
            n,
            laws.map(tables).transpose()?.unwrap_or_default(),
        )?)
    };
    let d = fresh
        .as_mut()
        .or(session.decoder.as_mut())
        .ok_or("no decoder")?;
    if samples.iter().any(|r| r.len() != d.weights().len()) {
        return Err("expected one value per site".into());
    }
    let mut rejected = Vec::new();
    for (i, values) in samples.iter().enumerate() {
        if let Some(j) = d.observe(values)? {
            rejected.push((i, j));
        }
    }
    let mut result = model(d);
    if !d.relations().is_empty() {
        result["rejected"] = json!(rejected);
        result["conflicts"] = V::Array(d.conflicts().iter().map(conflict).collect());
    }
    if let Some(live) = live {
        let values = d.read(&live)?;
        result["values"] = if live.is_empty() {
            json!(vec![0; values.len()])
        } else {
            strings(&values)
        };
    }
    if fresh.is_some() {
        session.decoder = fresh;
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
fn index(session: &mut Session, args: &V) -> Result<V> {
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
    session.graph = search.graph;
    Ok(V::Object(out))
}
fn optional<T>(v: &V, k: &str, f: impl FnOnce(&V) -> Result<T>) -> Result<Option<T>> {
    v.get(k).filter(|x| !x.is_null()).map(f).transpose()
}

/// Evidence to check, if the caller supplied any. A search without a result
/// returns null, so a null here is an error and never starts a new search.
fn evidence<'a>(args: &'a V, key: &str) -> Result<Option<&'a V>> {
    match args.get(key) {
        Some(V::Null) => Err(format!("cannot check a null {key}, omit it to search")),
        found => Ok(found),
    }
}

fn parse<T: serde::de::DeserializeOwned>(v: &V) -> Result<T> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

fn updates<T>(v: &V, value: fn(&V) -> Result<T>) -> Result<Vec<(T, T)>> {
    list(v, |pair| {
        let [a, b] = array(pair)? else {
            return Err("expected an [a,b] update".into());
        };
        Ok((value(a)?, value(b)?))
    })
}

fn induce(args: &V) -> Result<V> {
    use crate::induction::{extremes, forks, Model, Space};
    let readings = array(&args["readings"])?;
    if evidence(args, "model")?.is_some() {
        if !args["budget"].is_null() || !args["queries"].is_null() {
            return Err("model checking takes only readings and model".into());
        }
        let model: Model = parse(&args["model"])?;
        return Ok(match model.check(readings)? {
            Ok(rules) => json!({"valid":true,"rules":rules}),
            Err(conflict) => json!({"valid":false,"conflict":conflict}),
        });
    }
    let queries = optional(args, "queries", |qs| {
        list(qs, |q| {
            let [s, k, i] = array(q)? else {
                return Err("expected [states, actions, address]".into());
            };
            Ok((size(s)?, size(k)?, natural(i)?))
        })
    })?
    .unwrap_or_default();
    let budget = optional(args, "budget", size)?.unwrap_or(262144);
    let Some(space) = Space::discover(readings, budget)? else {
        return Ok(
            json!({"finished":false,"forks":forks(readings),"extremes":extremes(readings)?}),
        );
    };
    let counts: Vec<_> = space.counts().map(|((states, actions), count)| {
        json!({"states":states,"actions":actions,"count":number(count)})
    }).collect();
    let models: Vec<_> = queries
        .iter()
        .map(|(s, k, i)| space.model(*s, *k, i))
        .collect();
    Ok(json!({
        "finished":true,"forks":forks(readings),"counts":counts,
        "frontier":space.frontier(),"models":models
    }))
}

fn exclusion(args: &V) -> Result<V> {
    use crate::exclusion::{Proof, System};
    let seeds = rationals(&args["seeds"])?;
    let actions = updates(&args["updates"], rational)?;
    let system = System::new(&seeds, &actions)?;
    let budget = optional(args, "budget", size)?;
    let p = evidence(args, "proof")?.unwrap_or(&V::Null);
    if !p.is_null() && budget.is_some() {
        return Err("verification takes no search budget".into());
    }
    let budget = budget.unwrap_or(4096);
    let fields = p.as_object().map_or(0, Map::len);
    if args["target"].is_null() {
        if !p.is_null() {
            if fields != 2 || p["status"] != "residues" {
                return Err("expected a residue proof".into());
            }
            let classes: Vec<crate::exclusion::Residues> = parse(&p["classes"])?;
            return Ok(
                json!({"valid":!classes.is_empty() && classes.iter().all(|c| system.verify_residues(c))}),
            );
        }
        let classes = system.exclusions(budget)?;
        return Ok(if classes.is_empty() {
            json!({"status":"unknown"})
        } else {
            json!({"status":"residues","classes":classes})
        });
    }
    let target = rational(&args["target"])?;
    if !p.is_null() {
        let proof = match p["status"].as_str() {
            Some("hit") if fields == 3 => Proof::Hit {
                seed: size(&p["seed"])?,
                word: list(&p["word"], size)?,
            },
            Some("separated") if fields == 3 => Proof::Separated {
                points: rationals(&p["points"])?,
                bounds: rationals(&p["bounds"])?,
            },
            Some("limit") if fields == 3 => Proof::Dense {
                points: rationals(&p["points"])?,
                divisor: integer(&p["divisor"])?,
            },
            Some("limit") if fields == 4 => Proof::Limit {
                points: rationals(&p["points"])?,
                cycle: list(&p["cycle"], size)?,
                suffix: list(&p["suffix"], size)?,
            },
            _ => return Err("expected a hit, separated or limit proof".into()),
        };
        return Ok(json!({"valid":system.verify(&target,&proof)}));
    }
    Ok(match system.discover(&target, budget)? {
        Some(Proof::Hit { seed, word }) => json!({"status":"hit","seed":seed,"word":word}),
        Some(Proof::Separated { points, bounds }) => {
            json!({"status":"separated","points":strings(&points),"bounds":strings(&bounds)})
        }
        Some(Proof::Dense { points, divisor }) => {
            json!({"status":"limit","points":strings(&points),"divisor":number(divisor)})
        }
        Some(Proof::Limit {
            points,
            cycle,
            suffix,
        }) => json!({"status":"limit","points":strings(&points),"cycle":cycle,"suffix":suffix}),
        None => json!({"status":"unknown"}),
    })
}

/// Versioned, exact and independent of the checker used for replay.
pub fn certificate(c: &crate::exclusion::Certificate) -> V {
    let actions: Vec<_> = c
        .updates
        .iter()
        .map(|(a, b)| [a.to_string(), b.to_string()])
        .collect();
    json!({"schema":"nietslov/affine-limit/v1",
        "problem":{"seeds":strings(&c.seeds),"updates":actions,"target":c.target.to_string()},
        "witness":{"interval":strings(&c.interval),"points":strings(&c.points),
                   "cycle":c.cycle,"suffix":c.suffix}})
}

pub fn parse_certificate(v: &V) -> Result<crate::exclusion::Certificate> {
    fn exact(v: &V) -> Result<Q> {
        v.as_str()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| "expected a rational string".into())
    }
    let p = &v["problem"];
    let w = &v["witness"];
    let [lo, hi] = array(&w["interval"])? else {
        return Err("expected two interval endpoints".into());
    };
    let c = crate::exclusion::Certificate {
        seeds: list(&p["seeds"], exact)?,
        updates: updates(&p["updates"], exact)?,
        target: exact(&p["target"])?,
        interval: [exact(lo)?, exact(hi)?],
        points: list(&w["points"], exact)?,
        cycle: list(&w["cycle"], size)?,
        suffix: list(&w["suffix"], size)?,
    };
    // Reject unsupported versions, extra fields and noncanonical rationals.
    if &certificate(&c) != v {
        return Err("expected a canonical nietslov/affine-limit/v1 certificate".into());
    }
    Ok(c)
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

fn access(graph: &grid::Graph, args: &V) -> Result<V> {
    if let Some(q) = args.get("project") {
        if args.get("point").is_some()
            || args.get("address").is_some()
            || !q.as_object().is_some_and(|o| o.len() == 2)
        {
            return Err("supply project with fixed and weights alone".into());
        }
        let fixed = list(&q["fixed"], |x| {
            if x.is_null() {
                Ok(None)
            } else {
                natural(x).map(Some)
            }
        })?;
        let fibre = graph.project(&fixed, &list(&q["weights"], integer)?)?;
        let endpoint =
            |e: grid::Endpoint| json!({"value":number(e.value),"point":numbers(&e.point)});
        return Ok(
            json!({"count":number(fibre.count),"minimum":fibre.minimum.map(endpoint),"maximum":fibre.maximum.map(endpoint)}),
        );
    }
    Ok(match (args["point"].is_null(), args["address"].is_null()) {
        (true, false) => numbers(&graph.point(&natural(&args["address"])?)?),
        (false, true) => {
            let p = list(&args["point"], integer)?;
            if p.len() != graph.dimensions() {
                return Err("expected one integer per coordinate".into());
            }
            let Some(coords) = p.iter().map(Int::to_biguint).collect::<Option<Vec<_>>>() else {
                return Ok(V::Null);
            };
            graph.address(&coords)?.map(number).unwrap_or(V::Null)
        }
        _ => return Err("supply exactly one address or point".into()),
    })
}

fn matches(terms: &V, values: &V) -> Result<V> {
    let terms = list(terms, |v| match array(v)? {
        [i, x] => Ok((size(i)?, rational(x)?)),
        _ => Err("expected [site,value]".into()),
    })?;
    let row = rationals(values)?;
    if terms.iter().any(|(i, _)| *i >= row.len()) {
        return Err("site outside observation".into());
    }
    let c = Conflict {
        terms,
        witnesses: vec![],
    };
    Ok(json!(c.matches(&row)))
}

fn mask(x: &V) -> Result<u64> {
    array(x)?.iter().try_fold(0, |bits, site| {
        let i = size(site)?;
        if i >= 64 {
            return Err("site outside closure domain".into());
        }
        Ok(bits | (1u64 << i))
    })
}

fn site_mask(x: &V) -> Result<usize> {
    usize::try_from(mask(x)?).map_err(|_| "site outside successor domain".into())
}

fn indices(set: u64) -> V {
    json!((0..64)
        .filter(|i| set & (1u64 << i) != 0)
        .collect::<Vec<_>>())
}

fn sweep(session: &mut Session, args: &V, successors: bool) -> Result<V> {
    use crate::sweep::{successor_sweep, Objective, Sweep};
    let objective = match &args["objective"] {
        V::Null => Objective::Worst,
        x if x == "worst" => Objective::Worst,
        x if x == "mean" => Objective::Mean,
        _ => return Err("expected objective worst or mean".into()),
    };
    let pairs = if args["observations"].is_null() {
        &[][..]
    } else {
        array(&args["observations"])?
    };
    let mut resolved = V::Null;
    let (remaining, behaviors, split) = if successors {
        let observations = pairs
            .iter()
            .map(|p| {
                let [a, b] = array(p)? else {
                    return Err("expected [seed, response]".into());
                };
                Ok((site_mask(a)?, site_mask(b)?))
            })
            .collect::<Result<Vec<_>>>()?;
        let probes = optional(args, "probes", |v| list(v, site_mask))?;
        let outcome = successor_sweep(
            size(&args["sites"])?,
            &observations,
            probes.as_deref(),
            objective,
        )?;
        if let Some(rows) = outcome.resolved {
            resolved = V::Array(rows.into_iter().map(|r| indices(r as u64)).collect());
        }
        (
            Nat::from(outcome.remaining),
            Nat::from(outcome.remaining),
            outcome.split,
        )
    } else {
        let mut sweep = match (&args["model"], &args["factors"]) {
            (V::Null, tables) if !tables.is_null() => Sweep::new(parse(tables)?)?,
            (V::String(s), V::Null) if s == "current" => {
                session.sweep.clone().ok_or("no current sweep")?
            }
            _ => return Err("supply factors or model=current".into()),
        };
        for pair in pairs {
            let [q, a] = array(pair)? else {
                return Err("expected [probe, answers]".into());
            };
            sweep.observe(size(q)?, &list(a, size)?)?;
        }
        resolved = json!(sweep.resolved());
        let split = match optional(args, "column", size)? {
            Some(p) => {
                let selected = sweep.split(p)?;
                resolved.is_null().then_some(selected)
            }
            None => sweep.next_probe(objective),
        };
        let result = (sweep.remaining(), sweep.behaviors(), split);
        session.sweep = Some(sweep);
        result
    };
    let probe = match split {
        None => json!({"status":"complete"}),
        Some(s) => {
            let mut answer = json!({"status":if s.worst == remaining {"unresolved"} else {"ask"},
                "worst":number(s.worst), "sum_squares":number(s.sum_squares)});
            if successors {
                answer["seed"] = indices(s.probe as u64);
            } else {
                answer["column"] = json!(s.probe);
            }
            answer
        }
    };
    let mut result =
        json!({"remaining":number(remaining),"behaviors":number(behaviors),"probe":probe});
    if !resolved.is_null() {
        result["resolved"] = resolved;
    }
    Ok(result)
}

fn closure(session: &mut Session, args: &V) -> Result<V> {
    use crate::closure::{Explorer, Probe, Reading};

    let mut model = match (&args["model"], &args["sites"]) {
        (V::Null, n) => Explorer::new(size(n)?)?,
        (V::String(s), V::Null) if s == "current" => {
            session.explorer.clone().ok_or("no current closure model")?
        }
        _ => return Err("supply sites or model=current".into()),
    };
    if !args["observations"].is_null() {
        let batch = array(&args["observations"])?;
        for (i, pair) in batch.iter().enumerate() {
            let [seed, response] = array(pair)? else {
                return Err(format!("expected [seed, response] at observation {i}"));
            };
            model
                .observe(mask(seed)?, mask(response)?)
                .map_err(|e| format!("observation {i}: {e}"))?;
        }
    }
    let answer = |query: &V| {
        let bounds = model.bounds(mask(query)?)?;
        let reading = match bounds.reading {
            Reading::Forced => "forced",
            Reading::Excluded => "excluded",
            Reading::Undetermined => "undetermined",
        };
        Ok(json!({"lower":indices(bounds.lower),"upper":indices(bounds.upper),"reading":reading}))
    };
    let answers = optional(args, "queries", |q| list(q, answer))?.unwrap_or_default();
    let budget = optional(args, "budget", size)?.unwrap_or(4096);
    let probe = match model.next_probe(budget) {
        Probe::Ask(seed) => json!({"status":"ask","seed":indices(seed)}),
        Probe::Complete => json!({"status":"complete"}),
        Probe::Exhausted => json!({"status":"exhausted"}),
    };
    session.explorer = Some(model);
    Ok(json!({"answers":answers,"probe":probe}))
}

pub fn family_certificate(c: &crate::construction::Certificate) -> V {
    json!({"schema":"nietslov/family/v1","problem":c.problem,
        "witness":{"rows":c.rows,"step":c.step,"modulus":c.modulus,"measure":c.measure}})
}

pub fn parse_family(v: &V) -> Result<crate::construction::Certificate> {
    let w = &v["witness"];
    let c = crate::construction::Certificate {
        problem: parse(&v["problem"])?,
        rows: parse(&w["rows"])?,
        step: parse(&w["step"])?,
        modulus: size(&w["modulus"])?,
        measure: parse(&w["measure"])?,
    };
    if &family_certificate(&c) != v {
        return Err("invalid family certificate".into());
    }
    Ok(c)
}

const QUESTIONS: &str = "nietslov/questions/v1";

pub fn question_certificate(c: &crate::questions::Certificate) -> V {
    json!({"schema":QUESTIONS,"problem":{"polynomials":matrix(&c.polynomials,numbers)},
           "witness":{"factors":matrix(&c.factors,numbers),"rules":c.rules,"basis":c.basis,"decoders":c.decoders}})
}

fn polynomials(x: &V) -> Result<Vec<crate::questions::Poly>> {
    list(x, |p| list(p, integer))
}

pub fn parse_questions(v: &V) -> Result<crate::questions::Certificate> {
    let c = crate::questions::Certificate {
        polynomials: polynomials(&v["problem"]["polynomials"])?,
        factors: polynomials(&v["witness"]["factors"])?,
        rules: parse(&v["witness"]["rules"])?,
        basis: parse(&v["witness"]["basis"])?,
        decoders: parse(&v["witness"]["decoders"])?,
    };
    if &question_certificate(&c) != v {
        return Err("invalid question certificate".into());
    }
    Ok(c)
}

fn questions(args: &V) -> Result<V> {
    if args.get("certificate").is_some() || args.get("answers").is_some() {
        if args.get("polynomials").is_some() || args.get("budget").is_some() {
            return Err("supply certificate and answers separately from discovery inputs".into());
        }
        let c = parse_questions(&args["certificate"])?;
        let answers = parse::<Vec<_>>(&args["answers"])?;
        return Ok(json!(c.apply(&answers)?));
    }
    let input = polynomials(&args["polynomials"])?;
    let budget = optional(args, "budget", size)?.unwrap_or(crate::questions::DEFAULT_BUDGET);
    Ok(match crate::questions::discover(&input, budget)? {
        Some(d) => json!({"finished":true,"certificate":question_certificate(&d.certificate),
                        "profiles":d.profiles,"parts":d.parts}),
        None => json!({"finished":false,"certificate":null}),
    })
}

const REDUCTION: &str = "nietslov/reduction/v1";

pub fn reduction_certificate(c: &crate::reduction::Certificate) -> V {
    let rules: Vec<_> = c
        .rules
        .iter()
        .map(|r| json!({"steps":r.steps,"bases":r.bases,"strides":numbers(&r.strides)}))
        .collect();
    json!({"schema":REDUCTION,"problem":{"branches":c.branches},"witness":{"rules":rules}})
}

pub fn parse_reduction(v: &V) -> Result<crate::reduction::Certificate> {
    let branches = parse(&v["problem"]["branches"])?;
    let rules = list(&v["witness"]["rules"], |row| {
        let strides = naturals(&row["strides"])?
            .try_into()
            .map_err(|_| "expected two strides")?;
        Ok(crate::reduction::Rule {
            steps: parse(&row["steps"])?,
            bases: parse(&row["bases"])?,
            strides,
        })
    })?;
    let c = crate::reduction::Certificate { branches, rules };
    if &reduction_certificate(&c) != v {
        return Err("invalid reduction certificate".into());
    }
    Ok(c)
}

fn goal_resources(value: &V) -> Result<crate::goal::Resources> {
    if value.is_object() {
        parse(value)
    } else {
        Ok(crate::goal::Resources::with_work(size(value)?))
    }
}

pub(crate) fn solve(session: &mut Session, op: &str, args: &V) -> Result<V> {
    if matches!(op, "verify" | "lean_source")
        && args.get("manifest").is_some()
        && args["certificate"]["schema"] != crate::manifest::SCHEMA
    {
        return Err("expected a manifest certificate".into());
    }
    if matches!(op, "verify" | "lean_source")
        && args.get("budget").is_some()
        && args["certificate"]["schema"] != crate::goal::SCHEMA
        && args["certificate"]["schema"] != crate::manifest::SCHEMA
        && args["certificate"]["schema"] != crate::goal::BOUND_SCHEMA
    {
        return Err("replay budgets require a goal certificate".into());
    }
    let rows = &args["rows"];
    Ok(match op {
        "questions" => questions(args)?,
        "verify" | "lean_source" if args["certificate"]["schema"] == QUESTIONS => {
            let c = parse_questions(&args["certificate"])?;
            if op == "lean_source" {
                return Ok(V::String(c.lean_source()?));
            }
            let verifier = args.get("verifier").map_or(Some("native"), V::as_str);
            let valid = match verifier {
                Some("native") => c.verify(),
                Some("lean") => crate::lean::verify_questions(&c)?,
                _ => return Err("expected verifier native or lean".into()),
            };
            json!({"problem":args["certificate"]["problem"],"verifier":verifier,"valid":valid})
        }
        "reduce" if args.get("certificate").is_some() || args.get("starts").is_some() => {
            if ["branches", "through", "depth", "extra", "budget"]
                .iter()
                .any(|key| args.get(key).is_some())
            {
                return Err(
                    "supply certificate and starts separately from discovery inputs".into(),
                );
            }
            let cert = parse_reduction(&args["certificate"])?;
            json!(cert.apply(&parse::<Vec<u64>>(&args["starts"])?)?)
        }
        "reduce" => {
            let branches: Vec<[u64; 2]> = parse(&args["branches"])?;
            let through = parse(&args["through"])?;
            let d = crate::reduction::discover(
                &branches,
                through,
                size(&args["depth"])?,
                optional(args, "extra", size)?.unwrap_or(0),
                optional(args, "budget", size)?.unwrap_or(crate::reduction::DEFAULT_BUDGET),
            )?;
            let certificate = d.certificate.as_ref().map(reduction_certificate);
            json!({"status":if certificate.is_some() {"found"}else{"unknown"},
                "certificate":certificate, "finished":d.through==through, "through":d.through,
                "work":d.work, "drops":d.drops, "reduced":d.reduced, "unresolved":d.unresolved})
        }
        "verify" | "lean_source" if args["certificate"]["schema"] == REDUCTION => {
            let c = parse_reduction(&args["certificate"])?;
            if op == "lean_source" {
                return Ok(V::String(c.lean_source()?));
            }
            let verifier = args.get("verifier").map_or(Some("native"), V::as_str);
            let valid = match verifier {
                Some("native") => c.verify(),
                Some("lean") => crate::lean::verify_reduction(&c)?,
                _ => return Err("expected verifier native or lean".into()),
            };
            json!({"problem":args["certificate"]["problem"],"verifier":verifier,"valid":valid})
        }
        "partition_proof" => {
            let problem = args["problem"].as_str().ok_or("expected a text problem")?;
            let scope =
                optional(args, "scope", parse)?.unwrap_or(crate::goal::PartitionScope::Algorithm);
            let budget = optional(args, "budget", goal_resources)?.unwrap_or_default();
            let check: bool = optional(args, "check", parse)?.unwrap_or(false);
            let proof = crate::goal::partition_proof_with_resources(problem, scope, budget)?;
            let mut out = json!(proof);
            if check {
                let key = match scope {
                    crate::goal::PartitionScope::Algorithm => "algorithm_verified",
                    crate::goal::PartitionScope::FirstPair => "subtotal_verified",
                    crate::goal::PartitionScope::Count => "count_verified",
                };
                out[key] = json!(proof.verify_with_resources(budget)?);
            }
            out
        }
        "draw_reduction" => {
            let problem = args["problem"].as_str().ok_or("expected a text problem")?;
            let reduction = crate::goal::draw_reduction(problem)?;
            let check: bool = optional(args, "check", parse)?.unwrap_or(false);
            let mut out = json!(reduction);
            if check {
                out["reduction_verified"] = json!(reduction.verify()?);
            }
            out
        }
        "compile_manifest" => {
            let manifest = crate::manifest::Manifest::from_value(&args["manifest"])?;
            let report = manifest.inspect()?;
            json!({"compiled":report.compiled,"coordinates":report.coordinates,"manifest":manifest})
        }
        "manifest" => {
            let m = crate::manifest::Manifest::from_value(&args["manifest"])?;
            let limits = optional(args, "budget", goal_resources)?.unwrap_or_default();
            let d = if args["budget"].is_object() {
                m.discover_with_resources(limits)?
            } else {
                m.discover(limits.work)?
            };
            let mut answer = json!(d.result);
            if matches!(m.goal, crate::manifest::Goal::Impossible(true)) {
                answer["impossible"] = json!(d.impossible());
            }
            answer["compiled"] = V::String(d.compiled);
            answer["answer"] = answer["certificate"]["answer"].clone();
            answer["status"] = json!(if d.result.certificate.is_some() {
                "found"
            } else {
                "unknown"
            });
            if d.result.certificate.is_some() {
                let proof = answer["certificate"].take();
                answer["certificate"] =
                    json!({"schema":crate::manifest::SCHEMA,"manifest":m,"proof":proof});
            }
            answer
        }
        "construct" if args["problem"].is_string() => {
            let limits = optional(args, "budget", goal_resources)?.unwrap_or_default();
            let problem = args["problem"].as_str().unwrap();
            let d = match (args.get("strategy"), args["budget"].is_object()) {
                (None, false) => crate::goal::discover(problem, limits.work),
                (None, true) => crate::goal::discover_with_resources(problem, limits),
                (Some(s), false) if s == "direct" => {
                    crate::goal::discover_direct(problem, limits.work)
                }
                (Some(s), true) if s == "direct" => {
                    crate::goal::discover_direct_with_resources(problem, limits)
                }
                _ => return Err("only the direct control is available for text requests".into()),
            };
            let mut answer = json!(d);
            answer["status"] = json!(if d.certificate.is_some() {
                "found"
            } else {
                "unknown"
            });
            answer["answer"] = answer["certificate"]["answer"].clone();
            answer
        }
        "construct" if args["problem"].get("operator").is_some() => {
            if args.get("strategy").is_some() {
                return Err("operator problems do not take a strategy".into());
            }
            let problem = parse(&args["problem"])?;
            let budget = optional(args, "budget", size)?.unwrap_or(crate::goal::DEFAULT_BUDGET);
            let d = crate::operator::discover(&problem, budget)?;
            let mut answer = json!(d);
            answer["status"] = json!(if d.certificate.is_some() {
                "found"
            } else {
                "unknown"
            });
            answer["answer"] = answer["certificate"]["answer"].clone();
            answer
        }
        "verify" | "lean_source" if args["certificate"]["schema"] == crate::operator::SCHEMA => {
            let c: crate::operator::Certificate = parse(&args["certificate"])?;
            if op == "lean_source" {
                return Ok(V::String(c.lean_source()?));
            }
            let verifier = args.get("verifier").map_or(Some("native"), V::as_str);
            let valid = match verifier {
                Some("native") => c.verify(),
                Some("lean") => crate::lean::verify_operator(&c)?,
                _ => return Err("expected verifier native or lean".into()),
            };
            json!({"problem":c.problem,"answer":c.answer,"verifier":verifier,"valid":valid})
        }
        "construct" => {
            let problem = parse(&args["problem"])?;
            let budget =
                optional(args, "budget", size)?.unwrap_or(crate::construction::DEFAULT_BUDGET);
            let strategy = optional(args, "strategy", parse)?.unwrap_or_default();
            let d = crate::construction::discover_with(&problem, budget, strategy)?;
            let certificate = d.certificate.as_ref().map(family_certificate);
            let mut answer = json!({"status":if certificate.is_some() {"found"}else{"unknown"},"certificate":certificate,
                "work":d.work,"rounds":d.rounds,"anchors":d.anchors});
            if let Some(trace) = d.auxiliary {
                answer["auxiliary"] = json!(trace);
            }
            answer
        }
        "certify" => {
            let seeds = rationals(&args["seeds"])?;
            let actions = updates(&args["updates"], rational)?;
            let sys = crate::exclusion::System::new(&seeds, &actions)?;
            let budget = optional(args, "budget", size)?.unwrap_or(4096);
            certificate(&sys.certify(&rational(&args["target"])?, budget)?)
        }
        "verify" | "lean_source" if args["certificate"]["schema"] == crate::goal::BOUND_SCHEMA => {
            if op == "lean_source" || args.get("verifier").is_some_and(|v| v != "native") {
                return Err("only native replay is available for partial bounds".into());
            }
            let b: crate::goal::PartialBound = parse(&args["certificate"])?;
            let limits = optional(args, "budget", goal_resources)?.unwrap_or_default();
            json!({"valid":b.verify(limits.work)?,"verifier":"native","direction":b.direction,"value":b.value,"scope":"bound"})
        }
        "verify" | "lean_source"
            if args["certificate"]["schema"] == crate::goal::SCHEMA
                || args["certificate"]["schema"] == crate::manifest::SCHEMA =>
        {
            let wrapped = args["certificate"]["schema"] == crate::manifest::SCHEMA;
            let raw = if wrapped {
                &args["certificate"]["proof"]
            } else {
                &args["certificate"]
            };
            let composed = raw.get("composition").is_some();
            if composed || raw.get("projection").is_some() {
                // Bound the tree before allocating a typed copy. Even a
                // maximal 9 x 512 multipliers with nine exponents per
                // term fits in this envelope, including all witnesses.
                fn admit(v: &V, left: &mut usize, depth: usize, problem: bool) -> Result<()> {
                    if depth > 12 {
                        return Err("projection depth limit".into());
                    }
                    *left = left.checked_sub(1).ok_or("projection size limit")?;
                    match v {
                        V::Object(map) => {
                            for (k, val) in map {
                                if k.len() > 64 {
                                    return Err("projection key limit".into());
                                }
                                admit(val, left, depth + 1, depth == 0 && k == "problem")?;
                            }
                        }
                        V::Array(xs) => {
                            for val in xs {
                                admit(val, left, depth + 1, false)?;
                            }
                        }
                        V::String(s)
                            if s.len() > 1024 && !(problem && crate::goal::image_input(s)) =>
                        {
                            return Err("projection string limit".into())
                        }
                        _ => {}
                    }
                    Ok(())
                }
                // Compositions contain several bounded identities. Replay also
                // charges all multiplier terms to one shared work budget.
                let mut left = if composed { 262144 } else { 65536 };
                admit(raw, &mut left, 0, false)?;
            }
            let (c, bound) = if wrapped {
                let outer: crate::manifest::Certificate =
                    serde::Deserialize::deserialize(&args["certificate"])
                        .map_err(|e: serde_json::Error| e.to_string())?;
                let expected = args
                    .get("manifest")
                    .map(crate::manifest::Manifest::from_value)
                    .transpose()?;
                let bound = outer.bound(expected.as_ref())?;
                if !bound && op == "lean_source" {
                    return Err("manifest proof mismatch".into());
                }
                (outer.proof, bound)
            } else {
                (
                    serde::Deserialize::deserialize(raw)
                        .map_err(|e: serde_json::Error| e.to_string())?,
                    true,
                )
            };
            let limits = optional(args, "budget", goal_resources)?;
            if op == "lean_source" {
                return Ok(V::String(match limits {
                    Some(limits) => c.lean_source_with_resources(limits)?,
                    None => c.lean_source()?,
                }));
            }
            let verifier = args.get("verifier").map_or(Some("native"), V::as_str);
            let valid = bound
                && match (verifier, limits) {
                    (Some("native"), limits) => c.verify_native(limits)?,
                    (Some("lean"), None) => crate::lean::verify_goal(&c)?,
                    (Some("lean"), Some(limits)) => {
                        crate::lean::verify_goal_with_resources(&c, limits)?
                    }
                    _ => return Err("expected verifier native or lean".into()),
                };
            let mut verdict =
                json!({"problem":c.problem,"answer":c.answer,"verifier":verifier,"valid":valid});
            if wrapped {
                verdict["manifest"] = args["certificate"]["manifest"].clone();
                verdict["binding"] = json!(if args.get("manifest").is_some() {
                    "against_input"
                } else {
                    "enclosed_only"
                });
            }
            verdict
        }
        "verify" | "lean_source" if args["certificate"]["schema"] == "nietslov/family/v1" => {
            let c = parse_family(&args["certificate"])?;
            if op == "lean_source" {
                return Ok(V::String(c.lean_source()?));
            }
            let verifier = args.get("verifier").map_or(Some("native"), V::as_str);
            let valid = match verifier {
                Some("native") => c.verify(),
                Some("lean") => crate::lean::verify_family(&c)?,
                _ => return Err("expected verifier native or lean".into()),
            };
            json!({"problem":c.problem,"verifier":verifier,"valid":valid})
        }
        "verify" => {
            let c = parse_certificate(&args["certificate"])?;
            let (verifier, valid) = match args.get("verifier") {
                None => ("native", c.verify()),
                Some(v) if v == "native" => ("native", c.verify()),
                Some(v) if v == "lean" => ("lean", crate::lean::verify(&c)?),
                _ => return Err("expected verifier native or lean".into()),
            };
            json!({"problem":args["certificate"]["problem"],"verifier":verifier,"valid":valid})
        }
        "lean_source" => V::String(crate::lean::source(&parse_certificate(
            &args["certificate"],
        )?)),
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
        "spectrum" => {
            use crate::transfer::spectrum::{discover, DEFAULT_BUDGET};
            let system = parse::<crate::transfer::System>(&args["system"])?;
            let budget = optional(args, "budget", size)?.unwrap_or(DEFAULT_BUDGET);
            let answers = optional(args, "answers", parse::<Vec<Vec<Option<bool>>>>)?;
            if let Some(q) = &answers {
                if q.iter()
                    .any(|r| r.len() != system.first().map_or(0, Vec::len))
                {
                    return Err("expected one answer or null per question".into());
                }
            }
            let report = discover(&system, budget)?;
            let completed = match (&report, answers) {
                (Some(d), Some(q)) if d.questions.is_some() => Some(d.apply(&q)?),
                _ => None,
            };
            json!({"finished":report.is_some(),"spectrum":report,"answers":completed})
        }
        "necessity" => {
            let table = parse::<crate::transfer::System>(&args["system"])?;
            let budget = optional(args, "budget", size)?.unwrap_or(1_048_576);
            if evidence(args, "proof")?.is_none() {
                let proof = crate::transfer::necessity(&table, budget)?;
                json!({"finished":proof.is_some(),"proof":proof})
            } else {
                json!({"valid":parse::<crate::transfer::Necessity>(&args["proof"])?.check(&table,budget)?})
            }
        }
        "blindspots" => {
            let systems = parse::<Vec<crate::transfer::System>>(&args["systems"])?;
            let budget = optional(args, "budget", size)?.unwrap_or(1_048_576);
            if evidence(args, "audit")?.is_none() {
                json!(crate::transfer::audit(&systems, budget)?)
            } else {
                json!({"valid":parse::<crate::transfer::Audit>(&args["audit"])?.check(&systems,budget)?})
            }
        }
        "transfer" => {
            let systems = parse::<Vec<crate::transfer::System>>(&args["systems"])?;
            if evidence(args, "link")?.is_none() {
                let budget = optional(args, "budget", size)?.unwrap_or(1_048_576);
                json!(crate::transfer::discover(&systems, budget)?)
            } else {
                if !args["budget"].is_null() {
                    return Err("link checking takes only systems and link".into());
                }
                match parse::<crate::transfer::Link>(&args["link"])?.check(&systems)? {
                    Ok(()) => json!({"valid":true}),
                    Err(conflict) => json!({"valid":false,"conflict":conflict}),
                }
            }
        }
        "renewal" => json!(crate::renewal::discover(
            array(&args["readings"])?,
            optional(args, "attempts", |a| list(a, size))?.as_deref(),
            optional(args, "budget", size)?.unwrap_or(262144)
        )?),
        "interactions" => json!(crate::interactions::discover(&parse::<
            Vec<crate::interactions::Trial<V>>,
        >(&args["trials"])?)?),
        "induce" => induce(args)?,
        "exclusion" => exclusion(args)?,
        "affine" => {
            let updates = updates(&args["updates"], natural)?;
            let result = crate::affine::discover(
                &naturals(&args["seeds"])?,
                &updates,
                &naturals(&args["below"])?,
                optional(args, "budget", size)?.unwrap_or(65536),
            )?;
            match result {
                Some(model) => {
                    let intervals: Vec<_> = model
                        .intervals
                        .iter()
                        .map(|(l, r)| json!([number(l), r.as_ref().map(number)]))
                        .collect();
                    json!({"finished":true,"machine":model.machine,"starts":model.starts,"intervals":intervals})
                }
                None => json!({"finished":false,"machine":null}),
            }
        }
        "history" => {
            let machine = parse::<finite::Machine<V>>(&args["machine"])?;
            let history = crate::history::History::new(&machine)?;
            let records = optional(args, "words", |words| {
                list(words, |word| history.record(&list(word, size)?))
            })?
            .unwrap_or_default();
            json!({
                "set_actions":history.set_actions(),"classes":history.classes(),
                "witnesses":history.witnesses(),"records":records
            })
        }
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
        "decode" => decode(session, args)?,
        "closure" => closure(session, args)?,
        "sweep" | "successor_sweep" => sweep(session, args, op == "successor_sweep")?,
        "normalize" => {
            let test = PolynomialTest::new(&naturals(&args["bounds"])?, &args["expr"])?;
            let terms: Vec<_> = test
                .terms()
                .iter()
                .map(|(powers, c)| json!([powers, number(c)]))
                .collect();
            json!({"expression":test.expression(),"terms":terms})
        }
        "index" => index(session, args)?,
        "prepare" => {
            let g = graph(&args["graph"])?;
            let info = json!({"dimensions":g.dimensions(),"count":number(g.count())});
            session.graph = Some(g);
            info
        }
        "access" => {
            let input;
            let g = if args["graph"] == "current" {
                session.graph.as_ref().ok_or("no current graph")?
            } else {
                input = graph(&args["graph"])?;
                &input
            };
            if let Some(batch) = args.get("queries") {
                if !args["point"].is_null()
                    || !args["address"].is_null()
                    || args.get("project").is_some()
                {
                    return Err("use queries alone".into());
                }
                V::Array(list(batch, |query| {
                    if !query.as_object().is_some_and(|o| o.len() == 1) {
                        return Err("expected one point, address or project per query".into());
                    }
                    access(g, query)
                })?)
            } else {
                access(g, args)?
            }
        }
        "matches" => matches(&args["terms"], &args["values"])?,
        _ => return Err(format!("unknown operation {op}")),
    })
}
