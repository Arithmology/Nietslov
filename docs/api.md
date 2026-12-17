# API reference

The [Rust library](../src/lib.rs) exposes typed operations for embedding.
Use `relation::Decoder` for streams and `grid::Graph` for repeated address
queries. Both keep prepared state in memory. Use `nietslov::execute(&request)`
for a single JSON value or `Session::default().execute(&request)` for a
stateful caller. Each returns `Result<serde_json::Value, String>`.

## Calling conventions

- `nietslov describe` and `{"operation":"describe"}` return the installed
  catalog, including required arguments, optional arguments and examples.
  Use `nietslov NAME --help` for one operation.
- Pass a JSON argument object to `nietslov NAME` or use `-` for stdin.
  The human shortcuts are `list`, `run NAME [--output DIR]`, and
  `decode [ROWS] [--model MODEL] [--relations TABLES] [--live VALUES]`.
- `nietslov agent` reads one JSON object with an `operation` field and the
  named arguments. It writes one JSON object with `ok` and `result`, or
  `ok: false` and a string `error` with a nonzero exit status.
- `nietslov agent --jsonl` reads and flushes one JSON object per line.
  Errors are reported per request. A malformed line leaves the session
  available for the next request. Close stdin to end the session.
- Use zero-based indices, exact integer literals and strings such as
  `"1/3"`. Preserve arbitrary-precision integers when parsing JSON.
  Rational weights are returned as strings. Unknown arguments are errors.

## Operations

| Operation | Arguments | Result |
| --- | --- | --- |
| `describe` | Optional `name` | Complete operation catalog or one specification. |
| `list` | None | Experiment names, questions and requirements. |
| `run` | `name`, optional `output` | Recomputed report and optional evidence in a new directory. |
| `decode` | `observations`, `sites` or `model`, optional `relations`, `live` | Model, optional live reconstruction, rejected readings and explanations. |
| `matches` | `terms`, `values` | Whether a reading contains all the supplied conflict terms. |
| `factor` | `rows`, optional `queries`, `modulus` | Independent row indices, reconstruction weights and coordinates for each query. A query outside the span gives `null`. Supply a prime modulus for integer rows over a finite field. |
| `nullspace` | `rows` | Pivot and free columns, with one rational solution to the homogeneous system per free column. |
| `binary_span` | `rows` of nonnegative integers | Echelon basis over GF(2), keyed by leading bit. Each integer encodes one row. |
| `join` | `sites`, `tables` as for `decode` | All distinct compatible assignments including hidden variables. |
| `supports` | `rows`, `lower`, optional `upper` | All sets of selected columns whose row sums meet the inclusive bounds. Nonnegative integers only. Omitting `upper` asks for equality. |
| `reachable` | adjacency lists `graph`, `starts`, optional `allowed` | Reachable states and corresponding minimum edge distances within the allowed states. |
| `cycles` | `successor`, one destination per state | Each recurrent cycle of the finite function once. |
| `distinguish` | `left`, `right`, each with `start`, transition rows `next` and state labels `out` | A shortest sequence of input indices separating the machines. An empty sequence separates their initial states. Equivalent machines give `null`. |
| `normalize` | `bounds`, `expr` | Lowered expression and primitive polynomial as exponent and coefficient pairs. |
| `index` | `bounds`, `expr`, optional `order`, `budget`, `trace` | A counted decision graph for `expr >= 0`, statistics and optional interval trace. Budget exhaustion returns a null graph with `finished=false`. |
| `prepare` | `graph` | Validate a serialized graph and retain it. Return dimensions and count. |
| `access` | `graph` and one of `point`, `address` or `queries` | Address of a member, `null` for a nonmember, or the point at a valid address. A batch of point or address objects returns answers in order. |

## Retaining work

```sh
nietslov agent --jsonl <<'EOF'
{"operation":"decode","observations":[[2,1,0]]}
{"operation":"decode","model":"current","observations":[[0,1,1]]}
{"operation":"decode","model":"current","live":[3,5]}
EOF
```

The last result contains `"values":["3","5","7/2"]`. A session retains
one decoder and one graph. The last successful `decode` supplies
`"model":"current"`. To resume in another process, pass the previous
result object as `model`. Its ports, weights and relations suffice.
A new model does not inherit the previous conflict cache.

A relation is a list of alternative assignment objects. Decimal keys name
sites and other keys name hidden variables. Omitted keys are unconstrained.
Every relation must allow an observation. Rejected readings leave the
projection intact. Each `rejected` pair indexes an observation in this batch
and a returned conflict. Each conflict contains an inclusion-minimal set
of terms and a completion for each omitted term. A live reconstruction
uses the linear projection alone. See the [joint observations study](../experiments/README.md).

```sh
nietslov agent --jsonl <<'EOF'
{"operation":"decode","sites":2,"relations":[[{"0":0,"1":0},{"0":1,"1":1}]]}
{"operation":"decode","model":"current","observations":[[1,0]]}
{"operation":"matches","terms":[[0,"1"],[1,"0"]],"values":[1,0]}
EOF
```

A completed `index` or successful `prepare` supplies `"graph":"current"`.
Exhausting the budget clears the previous graph. An `access` request with
an explicit graph is independent and can contain many queries.

## Bounds and expressions

Bounds are inclusive integer maxima from zero. Build expressions from
rational constants, names `x0`, `x1`, … and binary arrays such as
`["+", "x0", 1]` with `+`, `-` or `*`. A positive constant divided by a
square root minus a positive threshold can be lowered when the radicand
is provably positive. An explicit order lists every coordinate bit once
as `[coordinate, power_of_two]`. The budget stops new expansions once
that many states have finished. In-flight states can finish as the stack
unwinds. Enumeration and graph construction can require exponential space.

```sh
nietslov factor '{"rows":[[1,2],[3,6]],"queries":[[0,1]]}'
echo '{"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]}' | nietslov agent
```

## Reproducing studies

```sh
echo '{"operation":"list"}' | nietslov agent
echo '{"operation":"run","name":"observations","output":"readings"}' | nietslov agent
```

Native studies run in-process. For the archived research, install the
[research package](../README.md#reproduce-an-experiment). The native CLI
looks for the Python interpreter next to it, then `python3` on PATH.
Set `NIETSLOV_PYTHON` to the research environment's interpreter to select
it explicitly. The research protocols invoke Rust through the bindings.
