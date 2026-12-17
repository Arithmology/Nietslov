# Nietslov

Nietslov is a standalone Python engine for discovering how to represent
observations with fewer independent values. The package and the experiments
run with it grow together. [Every engine change comes with an experiment.](AGENTS.md)

## Use the engine

Install with `python -m pip install .` in a Python 3.10+ virtual environment.
The engine uses only the standard library. It works outside this repository.

```python
from nietslov import decode

model = decode([[2, 1, 0]])
model = decode([[0, 1, 1]], model=model)
print(model["ports"])  # (0, 1)
print(decode(model=model, live=[3, 5])["values"])  # 3, 5, 7/2 as exact fractions
```

A port is a site whose value the decoder needs. Each row of `weights`
reconstructs one site from the ports in order. Pass the model to another
application to continue learning or reconstruct a new reading. For a live
stream, `Decoder(sites)` exposes `observe(values)` and `read(live)`.

## One engine for every experiment

Each experiment supplies its observations, rules, controls and independent
checks. The reusable mathematics lives in `nietslov`. No engine operation
takes a study name or looks up an answer in the research archive.
[The migration record](experiments/parity.md) gives the comparison for each
of the 17 original experiments and the procedure for repeating it.

For example, find the integer pairs in a box with `y >= 2*x`, then read
one by its address. No list of solutions is required.

```python
from nietslov import access, index

graph = index([3, 5], ["-", "x1", ["*", 2, "x0"]])["graph"]
assert graph["count"] == 12
point = access(graph, address=7)
assert access(graph, point=point) == 7
assert access(graph, point=[3, 0]) is None
```

A new experiment asks when a linear representation can identify every
impossible observation. In each of the 256 functions on four sites, a lit
site requires its successor to be lit. Train only on the four smallest
closed readings obtained by following each site forward. Then test every
binary reading against the original implication rule.

| Method | Systems classified exactly | Impossible readings admitted |
| --- | ---: | ---: |
| Linear reconstruction alone | 24 / 256 | 1,288 |
| Same training plus the implication tables | 256 / 256 | 0 |

Run `nietslov run implications`. The [experiment](experiments/implications.py)
also compares the complete set of admissible readings with the join of the
tables and with an independently addressed polynomial relation. The laws
are supplied. The agreement does not establish that the linear observations
alone reveal those laws.

## Reproduce the research

```sh
nietslov list
nietslov run observations
nietslov run joints
nietslov run implications
nietslov decode '[[2,1,0],[0,1,1]]' --live '[3,5]'
```

The wheel includes the study inputs, code and reference evidence. Use
`nietslov run NAME` for any name in the list. Add `--output DIR` to save
the results in a new directory. Each archived study starts from its
inputs in a fresh directory. It must regenerate every expected output.
Reference evidence stays separate for verification.

For the 15 earlier studies, install `python -m pip install '.[research]'`
with Python 3.13 and a C++ compiler. The extra pins Milfoil, SciPy and Z3.
`interaction` and `law` also compile simulations using `c++` with C++17.
The runs use frozen inputs, including any earlier conversations. They
reproduce the computations without contacting a model. Historical runtime
versions, timing measurements and receipt identifiers can differ.

## Build an interface

The CLI and `nietslov agent` use the same public functions. The agent reads
one JSON object on stdin and returns one JSON object. A successful response
has `ok` and `result`. Errors set `ok` to false, include `error` and exit
with a nonzero status. Use strings for exact fractions such as `"1/3"`.

| Python API | Agent request |
| --- | --- |
| `nietslov.decode(observations, live=None, model=None, relations=None)` | `{"operation":"decode","observations":[[2,1]],"live":[3]}` |
| `nietslov.research.list_experiments()` | `{"operation":"list"}` |
| `nietslov.research.run_experiment(name, output=None)` | `{"operation":"run","name":"observations"}` |

```sh
echo '{"operation":"decode","model":{"ports":[0],"weights":[["1"],["1/2"]]},"live":[3]}' | nietslov agent
```

For the operations below, call `nietslov.NAME(**arguments)` in Python,
`nietslov NAME 'JSON_OBJECT'` in the CLI, or add `"operation":"NAME"` to
the same JSON object for `nietslov agent`. Use `-` for a JSON object on
stdin. Each command's `--help` shows its Python signature. Use integer
indices starting at zero. Exact rational outputs become strings in JSON.

| Operation | Arguments | Result |
| --- | --- | --- |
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
| `access` | `graph` and either `point` or `address` | Address of a member, `null` for a nonmember, or the point at a valid address. |

Bounds are inclusive integer maxima from zero. Build expressions from
rational constants, names `x0`, `x1`, … and binary arrays such as
`["+", "x0", 1]` with `+`, `-` or `*`. A positive constant divided by a
square root minus a positive threshold can be lowered when the radicand
is provably positive. An explicit order lists every coordinate bit once
as `[coordinate, power_of_two]`. The budget stops new expansions once
that many states have finished. In-flight states can finish as recursion
returns. Enumeration and graph construction can require exponential space.

```sh
nietslov factor '{"rows":[[1,2],[3,6]],"queries":[[0,1]]}'
echo '{"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]}' | nietslov agent
```

## Can successive readings replace richer arithmetic?

In [continuation](continuation/README.md), one snapshot with rational drive
recovered the linear decoder for only 5 of 112 six-site networks. That
study used algebraic numbers to carry several independent values in one
snapshot.

The [new experiment](experiments/observations.py) keeps the rational drive.
It gives Nietslov all six readings at each step, starting from rest. When the
current decoder cannot reconstruct a reading, the difference supplies the
next independent site and its reconstruction weights. The decoder stores only
the selected sites and their weights. The experiment passes only that model
from one step to the next, testing whether a new caller can resume it.

| Observations since rest | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reference decoders recovered | 5 | 24 | 57 | 84 | 104 | 112 |

At step four, keeping only that snapshot recovers 5 decoders. Learning from
all four recovers 84. At each step the recovered networks match exactly
those in the [earlier control](continuation/controls.json) at the corresponding
algebraic degree. This agreement holds for these 112 networks.

We check that the learned and reference spaces have equal dimension and
that every reference basis vector can be reconstructed. After six observations
we freeze the decoder. Reading only its selected sites reproduces all six
values at step seven in every network.

## Can a new combination be ruled out before we learn it?

[Two sensors](experiments/joints.py) report whether their source is at the
low or high end of a three-position range. Both streams have the same six
initial readings, including an unrelated bit. Both then show the two sensors
on together for the first time, once for each value of that bit.

| Decoder input | Linear rank before and after | Readings rejected | Joint tests learned |
| --- | ---: | ---: | ---: |
| Readings alone | 4 | 0 | 0 |
| Two laws sharing one source | 4 | 2 | 1 |
| Same laws with independent sources | 4 | 0 | 0 |

Run `nietslov run joints` after installing the package. The decoder
gets each sensor's law separately. It receives no joint feature or error flag.

`Decoder(sites, relations=[left, right])` takes finite tables. Each row is a
dictionary of simultaneous assignments. Integer keys and decimal strings
index sites from zero. Other strings name hidden variables. Values are
rational. Each table allows any of its rows. Omitted keys are unconstrained. All tables must allow a
common assignment. Supply complete alternatives for each law. Treating a
sample as a complete table would turn missing data into false exclusions.

`observe(values)` learns a compatible reading as before. Otherwise it leaves
the linear decoder unchanged and returns a `Conflict`. Its `terms` exclude
the reading even with all other sites free. Dropping any one term permits
a completion, recorded in the corresponding entry of `witnesses`. This
gives one inclusion-minimal explanation. Other explanations may exist.
The decoder reuses that joint test on subsequent observations. You can
also call `conflict.matches(values)` directly. `read` remains linear and
does not certify feasibility.

The search can be exponential in the number of tables. It establishes
incompatibility relative to the supplied laws. It cannot infer from the
stream alone whether the sources are shared or which reading to change.

The same experiment inserts 16 independent hidden bits between the two
sensor laws. There are 65,536 assignments to these bits. Earlier, for a
fixed incompatible source, the search retried the last sensor for every
assignment. Now it tries just one. If a row adds no binding that a later
table can read, a failure further down cannot be repaired by choosing a
different row here. The excluded pair is unchanged.

Pass the same tables to `decode`, `nietslov decode --relations`, or the JSON
agent. For example, these laws copy a shared bit to two sites.

```sh
nietslov decode '[[0,0],[1,0],[1,0]]' --relations '[[{"0":0,"x":0},{"0":1,"x":1}],[{"1":0,"x":0},{"1":1,"x":1}]]'
```

The two rejected rows share a single conflict. Each entry in `rejected`
pairs a zero-based observation index with an index into `conflicts`.
Pass the returned model to resume with the same laws. The conflict cache
and rejection indices are local to each batch.
