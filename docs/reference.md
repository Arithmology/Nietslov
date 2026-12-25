# Nietslov reference

The declaration format, every operation, certificates and limits.

[README](../README.md) · [Documentation](README.md) · [Guide](guide.md) · [Reference](reference.md)

The [Rust library](../src/lib.rs) exposes typed operations for embedding.
Use `relation::Decoder` for streams, `closure::Explorer` for probes and
`grid::Graph` for repeated address queries. Each keeps state in memory.
Use `nietslov::execute(&request)`
for a single JSON value or `Session::default().execute(&request)` for a
stateful caller. Each returns `Result<serde_json::Value, String>`.

## Calling conventions

- `nietslov describe` and `{"operation":"describe"}` return the installed
  version, revision, protocol and catalog, including required arguments,
  optional arguments and examples.
  Use `nietslov NAME --help` for one operation.
- Pass a JSON argument object to `nietslov NAME` or use `-` for stdin.
  The human shortcuts are `list`, `run NAME [--output DIR]`, and
  `decode [ROWS] [--model MODEL] [--relations TABLES] [--live VALUES]`.
- A command that checks supplied evidence prints its verdict and succeeds
  only when `valid` is true. It exits with status 1 when `valid` is false
  or when the check ran out of budget and `valid` is null. This applies to
  `verify` and to replays with `exclusion`, `induce`, `transfer`,
  `blindspots` and `necessity`. Errors also exit with status 1. They leave
  stdout empty and write to stderr. Null evidence is an error and never
  starts a search. Omit `proof`, `model`, `link` or `audit` to search. In
  Python, `None` counts as omitted.
- `nietslov agent` reads one JSON object with an `operation` field and the
  named arguments. It writes one JSON object with `ok` and `result`, or
  `ok: false` and a string `error` with a nonzero exit status.
- `nietslov agent --jsonl` reads and flushes one JSON object per line.
  Errors are reported per request. A malformed line leaves the session
  available for the next request. Close stdin to end the session.
- Use zero-based indices, exact integer literals and strings such as
  `"1/3"`. Preserve arbitrary-precision integers when parsing JSON.
  Rational weights are returned as strings. Unknown arguments are errors.
  In relation rows only ASCII digit strings identify numbered sites.
  Other names, including Unicode digits, identify hidden variables.
  Two keys that name the same site are an error.

### Incomplete searches

An incomplete search leaves the question open. Keep any independently
verified evidence. Never infer absence or uniqueness from exhaustion.
For discovery requests, check the operation's own completion signal.

| Operations | Inconclusive signal |
| --- | --- |
| `questions`, `affine`, `spectrum`, `necessity`, `blindspots`, `transfer`, `renewal`, `induce` | `finished: false` |
| `index` | `stats.finished: false` |
| `closure` | `probe.status: "exhausted"` |
| `construct`, `exclusion` | `status: "unknown"` |
| `reduce` | `finished: false` means an incomplete range. `status: "unknown"` means no certificate was found. |
| `certify` | The error `search inconclusive` reports an unfinished search. |

In the agent response, `ok` describes request execution. Check the result
even when it is true. For a single request the agent's exit status follows
`ok`, so checking a rejected certificate still exits with zero there. Handle
other errors separately. An unsupported `construct` reading can also return
`unknown`. Inspect its `reason` before increasing a budget.

## Operations

| Operation | Arguments | Result |
| --- | --- | --- |
| `describe` | Optional `name` | Complete operation catalog or one specification. |
| `list` | None | Experiment names, questions and requirements. |
| `run` | `name`, optional `output` | Recomputed report and optional evidence in a new directory. |
| `spectrum` | `system`, optional `answers`, `budget` | [Discover a common domain](#discovering-a-common-domain), its values and possible zero tests. |
| `questions` | `polynomials`, optional `budget`, or `certificate` and `answers` | [Discover which zero tests suffice](#discovering-relations-between-questions) or complete partial answers. |
| `reduce` | `branches`, `through`, `depth`, optional `extra`, `budget`, or `certificate` and `starts` | [Discover or apply reductions](#reducing-whole-progressions) to smaller starts. |
| `partition_proof` | `problem`, optional `scope`, `budget`, `check` | [Partition search proof](#checking-the-partition-search) for an algorithm, one subtotal or the entire draw. |
| `draw_reduction` | `problem`, optional `check` | [Reduction of a balanced draw](#certifying-a-draw-reduction) to a count of representatives, with self-contained Lean source. |
| `compile_manifest` | `manifest` | Inspect [compiled mathematics and coordinate bindings](#problem-manifests) without search |
| `manifest` | `manifest`, optional `budget` | Search the same formal declaration and return the proof when found |
| `construct` | `problem`, optional `budget`, `strategy` | [Exact result](#asking-for-a-mathematical-result) for text, [unknown polynomial](#unknown-polynomial-functions) for operators or [infinite family](#discovering-infinite-families) for power sums. Includes evidence or an inconclusive outcome. |
| `certify` | `seeds`, `updates`, `target`, optional `budget` | A [portable limit certificate](#portable-certificates). |
| `verify` | `certificate`, optional `verifier` | Checked problem, verifier (`native` by default or `lean`) and `valid`. |
| `lean_source` | `certificate` | Self-contained Lean source string. |
| `decode` | `observations`, `sites` or `model`, optional `relations`, `live` | Model, optional live reconstruction, rejected readings and explanations. |
| `sweep` | `factors` or `model="current"`, optional `observations`, `objective`, `column` | Count compatible hypotheses, choose a probe and recover the predictions. |
| `successor_sweep` | `sites`, optional `observations`, `objective`, `probes` | Count distinct reachability behaviors and choose a seed. |
| `closure` | `sites` or `model="current"`, optional `observations`, `queries`, `budget` | Exact bounds, settled reading verdicts and the next distinguishing probe. |
| `matches` | `terms`, `values` | Whether a reading contains all the supplied conflict terms. |
| `factor` | `rows`, optional `queries`, `modulus` | Earliest independent row indices, reconstruction weights and coordinates for each query. Rational rows can split by disjoint column support. Queries may span blocks. A query outside the span gives `null`. Supply a prime modulus for integer rows over a finite field. |
| `nullspace` | `rows` | Pivot and free columns, with one rational solution to the homogeneous system per free column. |
| `binary_span` | `rows` of nonnegative integers | Echelon basis over GF(2), keyed by leading bit. Each integer encodes one row. |
| `join` | `sites`, `tables` as for `decode` | All distinct compatible assignments including hidden variables. |
| `supports` | `rows`, `lower`, optional `upper` | All sets of selected columns whose row sums meet the inclusive bounds. Nonnegative integers only. Omitting `upper` asks for equality. |
| `reachable` | adjacency lists `graph`, `starts`, optional `allowed` | Reachable states and corresponding minimum edge distances within the allowed states. |
| `cycles` | `successor`, one destination per state | Each recurrent cycle of the finite function once. |
| `affine` | `seeds`, `updates`, `below`, optional `budget` | Minimal machine, start indices and reachable intervals for integer arithmetic. |
| `exclusion` | `seeds`, `updates`, optional `target`, `budget` or `proof` | Discover excluded residue classes or check a specific target under rational affine actions. |
| `interactions` | `trials` | Ask for a missing observation or infer a predictive machine and action effects from repeatable trials. |
| `renewal` | `readings`, optional `attempts`, `budget` | Recover trials from a single history, test arbitrary repetition and plan the next probe and return where supported. |
| `transfer` | `systems`, optional `budget` or `link` | Find shared measurements and action translations, or check a proposed link. |
| `blindspots` | `systems`, optional `budget`, `audit` | Detect actions that transfer measurements conflate. Recover their effects or give an obstruction. |
| `necessity` | `system`, optional `budget`, `proof` | Discover which differences imply others, find erasing continuations or check the result. |
| `induce` | `readings`, optional `queries`, `budget` or `model` | Infer state and action assignments together or check an explanation against the record. |
| `history` | `machine` with `start`, `next` and `out`, optional `words` | Actions that can be kept as a set, behavior classes, witnesses and replayable records. |
| `distinguish` | `left`, `right`, each with `start`, transition rows `next` and state labels `out` | A shortest sequence of input indices separating the machines. An empty sequence separates their initial states. Equivalent machines give `null`. |
| `normalize` | `bounds`, `expr` | Lowered expression and primitive polynomial as exponent and coefficient pairs. |
| `index` | `bounds`, `expr`, optional `order`, `budget`, `trace` | A counted decision graph for `expr >= 0`, statistics and optional interval trace. Budget exhaustion returns a null graph with `finished=false`. |
| `prepare` | `graph` | Validate a serialized graph and retain it. Return dimensions and count. |
| `access` | `graph` and one of `point`, `address`, `project` or `queries` | Rank, unrank, or count and optimize under fixed coordinates. A batch returns answers in order. |

## Discovering the state space

```sh
nietslov affine '{"seeds":[0],"updates":[[3,0],[3,1]],"below":[1,64]}'
```

Each action `[a,b]` replaces x with ax + b. Outputs are the truth values of
x < t in the order of the thresholds in `below`. All numbers are exact
nonnegative integers. The example asks whether x is zero and whether it is
below 64. The engine discovers six reachable states. Give the returned
`machine` directly to `history` or `distinguish`.

State i represents a half-open interval `intervals[i]`, with a null upper
endpoint for an unbounded interval. Some intervals may contain integers
that no input produces. Intervals unreachable from every seed are omitted.
`starts` gives the state of each seed. The first is `machine.start`.

`budget` limits the number of intervals before unreachable ones are
dropped. The default is 65,536. On exhaustion the engine returns
`finished=false` and a null machine. In Rust, `affine::discover` returns
`Ok(None)` in this case. Python exposes `nietslov.affine` with the CLI
argument names. See [the derivation and controls](../experiments/README.md#when-does-unbounded-arithmetic-have-a-finite-description).

## Discovering a common domain

```sh
nietslov spectrum '{"system":[[0,0,0],[1,0,0],[0,2,0],[1,2,0]],"answers":[[true,null,null],[true,true,null]]}'
```

Supply a complete finite deterministic system. Rows are states, columns
are 1 to 64 unnamed actions, and entries are zero-based destination states.
There is no designated initial state. The indices have no arithmetic
meaning. The default budget of 67,108,864 work units covers exploration
and reduction. There can be exponentially many effects. The product table
alone takes quadratic space in their count. Exhaustion returns
`finished: false` and a null spectrum.

The `spectrum` lists one shortest word per effect in `words`, starting
with the empty word. Two words agree if they end at the same state from
every start. Row i of `next` gives the effects of appending each action
to word i. Use `next[0]` for the supplied actions.

A context is the set of effects reachable from one effect by appending
arbitrary words. Each retained context is a `point` at which all the words
can be evaluated. A word's local value is the transformation it induces
on that context. The `values` array names each transformation by the first
effect that realizes it. These names are local to the point.

- `separates` gives two effects with different values here that agree on
  every strictly smaller context contained here. Discarding contexts
  without such a pair preserves all differences. Agreement on the retained
  contexts implies agreement on every context by induction on size. The
  context of the empty word contains every effect.
- `absorber` is the local value unchanged by every prefix and suffix,
  or null. Two such values would both equal their product.
- `vanishing` lists the values that send the entire context into the union
  of its strict subcontexts. This removes precisely the possibility of
  returning to a generator of this context after some prefix, the word
  and some suffix. Restricted to the part outside those subcontexts,
  such words all induce the empty partial function, a two-sided zero.
  They can still have different consequences further down.

Only a nonempty domain with a vanishing value at every point produces
`questions`. These include a Boolean profile per point and the same
`rules`, `basis` and `decoders` as [polynomial questions](#discovering-relations-between-questions).
True means the action vanishes at that point. With optional `answers`,
each partial row concerns one unknown point shared by all columns.
The example returns `[[true,false,true],null]`. A null cell is ambiguous,
a null row is inconsistent. A null top-level `answers` means no batch
was supplied or no common test was available.

The resulting domain describes observable distinctions in this system.
It can have nested points and need not recover a unique hidden mechanism,
numerical labels or a polynomial formula.

Rust exposes `transfer::spectrum::discover` and `Spectrum::apply`.
The latter requires a discovered question set. Python exposes
`nietslov.spectrum(system, budget=None, answers=None)`.

## Discovering relations between questions

```sh
nietslov questions '{"polynomials":[[-6,-1,1],[-2,1,1],[6,-5,-2,1]]}'
nietslov run questions --output questions
nietslov verify --verifier lean - < questions/certificate.json
```

Supply 1 to 64 integer polynomials in one variable, constant term first.
Use `[0]` for zero and omit trailing zeros. Each column asks whether its
polynomial vanishes at the same unknown complex number. Indices start at
zero. Discovery takes no sample points, proposed pairings or target column.
The default work budget is 4,194,304. Search can be exponential. Exhaustion
returns `finished: false` and a null certificate, leaving the question open.

On success the `nietslov/questions/v1` certificate contains the input and
a witness. Its `factors` are pairwise coprime and need not be irreducible.
The result lists their indices with multiplicity in `parts`. Each
`profiles` row gives all answers together, first away from every root,
then at a root of each factor in order. Rows can repeat.

- `rules` lists every smallest set of other columns determining each
  target. A target with no such set has no entry. The target is true
  exactly for the patterns in `positive`, in `sources` order, on realizable
  inputs. In the example, columns 0 and 1 determine column 2 by inclusive OR.
- `basis` is one smallest subset determining all columns together. Its
  `decoders` recover each omitted column directly. Individually shortest
  rules can be circular, so these decoders may use more sources.

Call `questions` again with `certificate` and `answers`, one row per query.
Use true, false or null for each column. Replay fills every forced cell.
A null cell remains ambiguous. A null row means no input fits. For the
three polynomials above, `[null,true,null]` yields `[null,true,true]`,
while `[false,false,true]` yields a null row.

Native verification checks exact division, coprimality, the rules on all
profiles and recovery from the basis. Lean 4.37.1 proves the polynomial
identities and each stated equivalence for every input in a field of
characteristic zero. Neither verifier repeats the minimization or checks
that all shortest rules were listed. A smaller domain can admit more rules.
Compare the certificate's `problem` with the intended input.

Rust exposes `questions::discover`, `Certificate::{apply,verify,lean_source}`,
`wire::{question_certificate,parse_questions}` and `lean::verify_questions`.
Python exposes `nietslov.questions` with the same argument names as the CLI.

## Reducing whole progressions

```sh
nietslov reduce '{"branches":[[1,0],[3,2]],"through":100,"depth":24,"extra":24}'
nietslov run reductions --output reductions
nietslov verify --verifier native - < reductions/certificate.json
nietslov verify --verifier lean - < reductions/certificate.json
```

A table of d branches defines one deterministic update on nonnegative
integers. Entry r is a pair [p,q] sending d·k+r to p·k+q. The example
halves even numbers and sends odd numbers to (3x+1)/2.

Search positive starts in order from 1 to `through` inclusive (at least 2).
The first is a reference. A `drop` means the path reaches a strictly
smaller positive number within `depth` steps. Otherwise, try the earliest
meeting of the current path at step a ≤ depth with a smaller start's
path at step b ≤ a + extra. Both counts can be zero. Prefer the least b,
then the least smaller start. The engine attempts to extend this meeting
to a whole progression. It can miss alternatives if the extension fails.

`extra` defaults to zero. The sum of both allowances cannot exceed 256.
Branch entries, sampled states and starts must fit unsigned 64-bit integers.
An overflowing sample is an error. The optional `budget` counts visited
states (default 8,000,000). On exhaustion `finished=false` and `through`
names the last fully processed start, or zero. `work` includes partial
work. The completed starts after 1 divide into `drops`, `reduced` and
the `unresolved` list. A `found` result includes a nonempty certificate.
`unknown` means this search found no rules. Neither verdict settles the
remaining starts.

Each rule in `nietslov/reduction/v1` contains `steps` [a,b], `bases`
[c,f] and `strides` [D,E]. For every integer t ≥ 0, the positive start
Et+f is strictly smaller than Dt+c and their paths meet after b and a
steps respectively. This transfers properties of their common future.
A property of their earlier histories may differ.

For example, one rule from starts through 100 pairs 256t+63 with
192t+47. Apply just that rule to two new starts without searching again.

```sh
nietslov reduce '{"certificate":{"schema":"nietslov/reduction/v1","problem":{"branches":[[1,0],[3,2]]},"witness":{"rules":[{"steps":[8,6],"bases":[63,47],"strides":[256,192]}]}},"starts":[319,320]}'
```

This returns `[[0,239],null]`. The engine checks the certificate once,
then returns the first matching rule index and smaller start, or null.
Compare the certificate's branch table with the intended system.
`verify` and `lean_source` also accept the same certificate. The native
checker and Lean both propagate the two progressions exactly. Lean proves
the property for every t. Invalid evidence cannot be exported as a proof.

Rust callers use `reduction::discover`, `Certificate::{apply,verify,lean_source}`,
`wire::{reduction_certificate,parse_reduction}` and `lean::verify_reduction`.
The Python binding exposes `nietslov.reduce` with the same argument names.

## Unknown polynomial functions

Use `operator::discover(&problem, budget)` or send the `operator_example`
from `nietslov describe construct` to `nietslov agent`. The unknown f is a
polynomial over the rationals. A term with weight a, shift h and derivative
order r means a times the rth derivative of f evaluated at x + h.

- `operator` sums terms. The sum must equal `rhs` identically. Give
  1 to 12 ordinary polynomial coefficients in ascending order.
- `given` optionally lists equalities. Each has `terms` and `value`.
  Evaluate the sum of those terms at x = 0. `find` is a list of terms
  evaluated the same way.
- Supply weights, shifts, coefficients and values as integer or fraction
  strings up to 48 bytes each. A shift defaults to zero. A derivative
  order is an integer from 0 to 12 and defaults to zero. Each sum has
  1 to 8 terms. Supply up to 8 givens. Omit `strategy`.

For f(x+1) − f(x) = 2x + 1, the constant in f is free. Ask for
f(2) − f(0) and the result is 4. Remove the second term of `find` and
the result is `unknown`.

```sh
nietslov construct '{"problem":{"operator":[{"weight":"1","shift":"1"},{"weight":"-1"}],"rhs":["1","2"],"find":[{"weight":"1","shift":"2"},{"weight":"-1"}]}}'
```

The certificate `nietslov/polynomial-operator/v1` contains the problem,
one witness in ordinary ascending coefficients, the common value,
the first nonzero operator order k and reconstruction weights.
In Taylor coordinates uᵢ = f⁽ⁱ⁾(0), a term contributes a·hⁱ⁻ʳ/(i−r)!
at i ≥ r and zero below. Call the summed row m. Row j of the identity
has j leading zeros followed by m and equals j! times coefficient j
of the right side. If the last nonzero u is at d ≥ k, row d−k gives
mₖ·u_d ≠ 0. This proves a finite bound on every admissible polynomial.

Let b be the length of the right side after trimming trailing zeros.
The engine uses n = k + b coordinates, taking b = 1 when both k and b
are zero. The weights express the target as a combination of the b
identity rows followed by the givens. Verification checks that identity
and the witness without searching. The exported Lean theorem quantifies
over all finitely supported rational Taylor sequences.

The default budget is 16,384 entries. With g givens and r coordinates used by the
identity, givens or observation, the factorization costs r·(b + g + r + 1)
with a minimum cost of one. The witness retains all n coefficients,
filling unused positions with zeros. The engine declines if no leading
order is found through 12, r exceeds 12, the budget is insufficient, the
conditions conflict, the target varies, or any result rational exceeds
4,096 bytes.

## Problem manifests

A caller owns the transcription. Declare the mathematical objects,
domains, relations and one goal. Keep source prose, answer keys, proofs
and search instructions outside the declaration. An unknown field, a
`statement` field or a missing goal is an error. This deliberately ends
support for the earlier statement-only and mixed documents. For an
existing formal document, store any source statement separately. For
a prose-only input, write and review the mathematics before solving.
Retain the original release for historical statement certificates.

### Calling the compiler

```sh
nietslov describe manifest
nietslov compile_manifest problem.yaml
nietslov manifest problem.yaml --budget 16384
echo '{"operation":"compile_manifest","manifest":{"version":1,"goal":{"evaluate":"7*13"}}}' | nietslov agent --jsonl
```

The two operations accept the same document. Only the CLI reads files,
including `-` for stdin. An agent passes a JSON object or a YAML/JSON
document string. `describe` supplies the generated structural schema and
runnable examples. The compiler checks the mathematical bindings. The
optional search budget belongs to the outer request. To reproduce an
evaluation save the exact document, revision from `describe`, budget,
result and verification response.

`compile_manifest` returns the normalized manifest, `compiled` and
`coordinates`. Each coordinate records an object, its integer indices
and the generated symbol. Symmetric entries can share a symbol. Entries
describe coordinate expansion before further algebraic reductions.
Specialized solvers such as formal power series have no such expansion.
Inspection makes no claim about existence or solvability.

```yaml
version: 1
given: {I: 1..n, n: 4, colors: [1, 2]}
unknowns:
  c: {type: function, from: I, to: colors}
constraints:
  - forall: {a: I, b: I}
    where: a+b <= n
    require: not all_equal(c(a), c(b), c(a+b))
goal: {count: c}
```

Two colorings satisfy this condition. Repeated summands are allowed.
The compiler creates the coordinates, substitutes exact indices, removes
duplicate tests and chooses the native problem form. It can produce a
valid problem beyond the current search limits. Check `status` and
`reason` and retain `compiled` even for an inconclusive search.

- Give integer constants, rational strings such as `"-1/3"`, inclusive
  ranges or lists of integers. Lists retain repeated sampling positions.
  Index sets require distinct entries. Named constants can be used in range
  endpoints. Names start with an ASCII letter, use letters, digits and
  underscores and have at most 24 characters.
- A scalar unknown takes a finite domain, `real`, `positive`, `nonnegative`,
  `integer`, `natural` (includes zero) or `positive_integer`. Functions
  take one or several index sets, such as `from: [I, J]` with `m(i,j)`.
  Finite choices are independent by default. Function field `sampling`
  can request `draw` for ordered sampling without replacement or `pick`
  for subsets in increasing source position order.
- Use explicit `+ - * / ^`, parentheses, comparisons `= != < <= > >=`,
  `all_different(...)`, `not all_equal(...)` and indexed expressions such
  as `"sum(i in I: c(i)^2)"` and `"product(i in I: c(i))"`. A condition
  is a comparison or a quantified `require`. The optional `where` filters
  indices by comparisons joined with `&`. Index arithmetic is checked
  signed 64-bit arithmetic with exact division, positive modulus `%` and
  nonnegative integer powers of a single bound index.
  Unknown-dependent indices, shadowing and entirely empty filters fail.
- Use `evaluate` for a closed expression such as a [long sum](#long-sums),
  `find` for a determined value, `minimum` or `maximum` for optimization.
  Finite spaces also accept `minimizer`, `maximizer`, `sum`,
  `expectation`, `probability` and `count`. Count `all` or name the only
  unknown. Integer unknowns admit a count if the constraints
  [bound them](#integer-points). Real equations on single-letter variables
  accept `image` of an expression and `solve` for the sole variable or `all`.
- Version 1 rejects mixed finite and unbounded domains. Up to eight
  indices per binder, 4,096 coordinates and 2 MiB of compiled text are
  allowed, subject to expansion and native solver limits. Invalid
  declarations return errors. Search can return `unknown`. Budget follows
  `construct`. There is no strategy, result or proof field in the input.

### Impossibility over integers

Use the same version 1 declaration in Nietslov and Adynatos.

```yaml
version: 1
unknowns: {x: integer, y: integer}
constraints: ["x+y=7", "x-y=2"]
goal: {impossible: true}
```

Ask whether **no** assignment satisfies every constraint. Supply at least
one scalar unknown and one constraint. Nietslov accepts `integer`, `natural`,
`positive_integer` and finite integer domains under its usual domain rules.
For polynomial equations, a guard such as `not (x=0 and y=0)` excludes
the simultaneous zero. It compiles to a nonzero sum of squared differences.

The `manifest` result includes `impossible`. A certified contradiction or
zero finite count gives `true`. A checked witness or positive finite count
gives `false`. An inconclusive search gives `null`, status `unknown` and
no certificate. In Rust, use `Discovery::impossible()`. Replay with
`verify` against the original declaration. Unbounded model certificates
use native replay. Each engine runs its own search and verifier.

### Integer points

```sh
nietslov describe manifest | jq '.integer_points_example' | nietslov agent
nietslov construct '{"problem":"Model integer x,y,z; x^3+y^3+z^3=4; impossible"}'
nietslov construct '{"problem":"Model natural x,y; x^2+y^2<=10; x<y; count"}'
```

```yaml
version: 1
unknowns: {x: integer, y: integer}
constraints: ["x^2+x*y+3*y^2=59"]
goal: {count: all}
```

Four pairs satisfy this equation. The unknowns can be `integer`, `natural`
or `positive_integer`. Constraints are equations, comparisons and
exclusions between polynomials with integer or rational coefficients.

A count needs a finite range for every unknown whose value is not already
fixed by the others. The solver removes unknowns through affine equations and
takes ranges from completed squares and from the least values of the other
terms. An equation with two unknowns that splits into two linear factors
gives one candidate for every divisor of its constant. The solver then runs
through the ranges and solves the equations for the remaining unknowns.
Without a finite range, a count is 0 if some modulus excludes every
assignment. Otherwise it stays open with the reason
`no certified finite bound`.

Arithmetic on long numbers costs work that grows with their length, so the
budget also bounds time and memory. The work is charged before such a
number is formed. A range end longer than
16,384 bits counts as absent, and a substitution that grows past 4,096 terms
is dropped. Both only widen the ranges.

The goal `impossible` uses the same search. It looks at the points nearest
to zero, then for a modulus, then further out. A found point is the
certificate. If there is none, `composition.plan` names the proof:

| Plan | Native replay |
|---|---|
| `integer_range` | Derives the ranges again and visits every candidate. |
| `{"residues":{"modulus":9}}` | Substitutes every residue class into the equations. |

The second command above gives the modulus 9. An equation without a finite
range, without such a modulus and without a point near zero stays open. For
example, x² − 61y² = 1 has its first solution with y > 0 at y = 226153980.

The order of the steps does not depend on the budget, so the reported `work`
is enough to repeat an answer. `Count EQUATIONS over nonnegative integers`
keeps its [finite index and its Lean proof](#integer-domains) where that
index applies.

`lean_source` exports the other counts, exclusions and points when every
unknown is an integer and every equation and condition has integer
coefficients. The theorem states the declared conditions over `Int`, with
0 ≤ x for an unknown that is counted from zero. A count names a list of
points without repeats, of the claimed length, that holds exactly the
solutions. An exclusion states that no integer point meets the conditions.
Lean proves every range again from the completed squares, the least values
of the other terms, the linear conditions and the divisors of a factored
equation. An unknown that an equation determines is solved, and the kernel
visits every candidate for the others. A residue proof writes each unknown
as r + m·q and checks every class of r. A point is checked by substitution,
over the rationals if some unknown is not an integer. More than 16,384
candidates or classes, or more than 1,024 points, give `Lean table limit`.
A condition that an expression other than an unknown is an integer has no
Lean export.

### Complete solution sets

Use `goal: {solve: all}` to request every assignment. For a single
unknown you can also name it. The two examples run through the agent.

```sh
nietslov describe manifest | jq '.integer_solutions_example' | nietslov agent
nietslov describe manifest | jq '.finite_solutions_example' | nietslov agent
```

```yaml
version: 1
unknowns: {x: integer}
constraints: ["x^2=9"]
goal: {solve: all}
```

The `integer_roots` answer has `variable: x` and `values: ["-3","3"]`.
Values are distinct, sorted decimal integers. The accompanying linear
factors retain multiplicity and nonintegral roots for replay. This route
accepts one polynomial equation in a single letter with integer sums,
products and powers of degree 1 through 12. It requires a complete split
over the rationals. A remaining factor gives `unknown`, even when some
roots were found. For example, `2*x=3` has a certified empty list while
`x^2=2` remains unresolved by this route.

```yaml
version: 1
unknowns: {x: 0..2, y: 0..2}
constraints: ["x+y=2"]
goal: {solve: all}
```

The `points` answer has `variables: [x,y]` and
`points: [[0,2],[1,1],[2,0]]`. Read coordinates in the returned variable
order. This route handles polynomial equalities covering all single-letter
scalars on a common `0..N` range, or natural numbers when the equations
prove sufficient bounds. The native list limit is 256 points.
An unsupported declaration, a larger set or a budget stop never produces
a partial list labelled complete.

One returned assignment witnesses existence. Where `count: all` applies,
a positive count proves existence and a count of one proves uniqueness.
To prove a universal claim, retain the premises and count assignments
satisfying the negation when expressible. Zero counterexamples suffice,
even when the premises have no solutions. Check the original count as
well if nonemptiness matters. `find` requests a fixed value across the
solutions. It does not choose an arbitrary witness.

### More mathematical objects

The compiler uses each object's domain, shape and goal together.
Inspect any declaration with `compile_manifest` before spending a search
budget. For example, both occurrences of a symmetric matrix entry name
the same coordinate.

```yaml
version: 1
unknowns:
  A: {type: matrix, rows: 2, columns: 2, domain: real, symmetric: true}
constraints: ["trace(A)=5", "det(A)=6"]
goal: {find: "trace(A^2)"}
```

| Declaration inside `unknowns` | Mathematical contract |
|---|---|
| `M: {type: matrix, rows: 2, columns: 3, domain: real}` | Entries `M(i,j)` start at 1. Set `symmetric: true` only for square matrices. |
| `v: {type: vectors, count: 4, dimension: 3}` | Real vectors indexed from 1. Use `dot(v(i),v(j))` or `distance2(v(i),v(j))`. |
| `p: {type: polynomial, field: real, max_degree: 3}` | `max_degree` is an upper bound. `degree` requires a nonzero leading coefficient. Use one of the two. |
| `p: {type: polynomial, field: rational}` | With no degree bound, use a linear polynomial identity and a value observation. |
| `T: {type: series, variable: z}` | Supply the series relation and its constant term. Ask for a coefficient. |
| `a: {type: sequence, domain: integer, initial: [2,3], index: n, rule: "a(n+2)=a(n+1)+a(n)"}` | Supply the initialized prefix and recurrence. Use `find` with an indexed observation. |

For a fixed table use `given: {W: {entries: [[1,2],[3,4]]}}` and refer
to `W(i,j)`. For an image of rational scalars, declare the coordinates
as `rational`. A finite image requires completeness over the
reals and a rational witness for each value. It can therefore stop without
a result even if the rational image is finite.

For **one rational variable**, combine a polynomial equation with
polynomial comparisons `<`, `<=`, `>`, `>=` or `!=` in `constraints`.
Native replay proves the finite coordinate cover in `projection.preimages`,
including rejected roots. A residual factor with a positive constant
and otherwise only nonnegative even-power terms has no real root.
Replay tests every condition exactly and evaluates
the polynomial target on the surviving coordinates. It sorts distinct
outputs and keeps the first surviving witness for each. The result can be
empty. An unresolved cover stays unknown. The eight-condition limit covers
equations and comparisons together. This proof has no Lean export.

```sh
nietslov describe manifest | jq '.guarded_image_example' | nietslov agent
```

An image of a single coordinate can also be cofinite. The answer
`{"kind":"cofinite","excluded":["-3"]}` denotes the declared field
minus −3. An empty exclusion list denotes the whole field. Native replay
checks independent equations A(t)u + B(t) = 0, each with a separate
auxiliary u. It verifies a complete rational split of A and excludes
exactly its roots where B is nonzero. A common root leaves u free.
Repeated exclusions occur only once, in increasing order. Unresolved
factors or shared auxiliary coordinates do not establish this result.
This certificate has no Lean export.

```sh
nietslov describe manifest | jq '.cofinite_image_example' | nietslov agent
```

For polynomial images, the engine can use wider rational
witnesses at low degree. Above 128 bits, the component width times
the largest monomial degree must fit 8,192 bits, with the usual 1,024-bit
ceiling per numerator and denominator. Discovery checks the elimination
basis. Replay checks the original generators. Both check guards and the
target, charge additional work for wider arithmetic and require exact
substitution.

```sh
nietslov describe manifest | jq '.wide_witness_example' | nietslov agent
```

When an image exceeds the ordinary expression limit, the reader can
evaluate parenthesized groups containing no unknowns as exact rational
coefficients. Identical groups within an equation share the evaluation.
Use a named definition to keep repeated mathematics readable.

```sh
nietslov describe manifest | jq '.image_coefficients_example' | nietslov agent
```

The example gives `["-4/3","4/3"]`. The expanded problem stays in the
certificate. Replay rebuilds the coefficients and checks the full image.
Each closed group must be defined, even under multiplication by zero.
The remaining expression must fit the ordinary size and depth limits.
An `expression limit` leaves the result `unknown`.

The [declaration controls](../experiments/declarations/) contain complete
examples for individual object types. Only the `manifest` member of a
control is input. Reserved names include domain names, operators, native
keywords and functions such as `sum`, `total`, `min` and `avg`.

### Ordered entries

Use `strictly_increasing`, `strictly_decreasing`, `nondecreasing` or
`nonincreasing` with two or more entries. The compiler compares
neighbors in the supplied order. Repeated entries matter. A single
function or matrix name denotes its cells in lexicographic index order.

```yaml
version: 1
unknowns:
  f: {type: function, from: 1..3, to: 1..4}
constraints: ["strictly_increasing(f)"]
goal: {count: f}
```

This returns four. To order each row separately, quantify the row index
and use a list such as `nondecreasing(A(i,1),A(i,2),A(i,3))`.
Use `all_different` for distinct entries in any order.

### Observing repeated labels

A finite sample chooses positions. In a population `[7,7,9]` there are
three equally likely positions. Both copies of 7 contribute independently
to the mass of that label. `contains_all(f,a,b)` asks whether each named
value occurs at least once among the entries of `f`. Repeating a requested
value has no effect. Use the predicate in a constraint to condition a
sample, or as the probability goal to observe an event.

```yaml
version: 1
unknowns:
  f: {type: function, from: 1..2, to: [7,7,9], sampling: draw}
constraints: ["contains_all(f,7)"]
goal: {probability: "contains_all(f,7,9)"}
```

Four of the six ordered draws contain both labels, so the probability
is `2/3`. Repeated values keep their original sampling mass.

### Inferring finite ranges

For integer counts with inequalities, sums, expectations and probabilities,
the compiler can infer finite ranges from required comparisons. For example,
the constraints `-2<=p`, `p<q` and `q<=4` on integers bound both variables.
The compiler retains all three comparisons. It uses only conditions shared
by all assignments. A probability event never bounds its own sample space.
Every coordinate needs both bounds within signed 32-bit range. An interval
can still exceed the solver's resources.

### Named mathematical expressions

```yaml
version: 1
given: {n: 4}
unknowns:
  s: {type: function, from: 0..n, to: [-1,1]}
definitions:
  C:
    indices: {k: 1..n}
    value: "sum(i in 0..n-k: s(i)*s(i+k))"
goal: {minimum: "sum(k in 1..n: C(k)^2)"}
```

A definition names a scalar expression or an indexed family of expressions.
Its optional `where` filters the finite integer indices. Argument order is
the order of the declared indices. All entries are checked before search.
An entry can refer to other definitions in any order. Cycles, shadowing,
empty families and out-of-domain references fail compilation. Definitions
introduce no independent choices. Each expression is expanded in its own
scope with parentheses. They apply to ordinary models and finite spaces.
Sequence, permutation-word and formal identity compilers have their own
binding rules and reject extra definitions.

### Long sums

```yaml
version: 1
goal: {evaluate: "sum(i in 1..1000000: i^2)"}
```

An `evaluate` goal normally writes out every term of a sum. If the result is
too long for the expression reader, there are two other forms.

- A polynomial of degree at most 12 in consecutive indices becomes a
  [polynomial sum](#polynomial-sums). Its closed formula is proved for every
  upper end, so a million terms take no more work than ten.
- Other sums and products are added up exactly while compiling. For example,
  `sum(i in 1..100: 1/(i*(i+1)))` compiles to `Evaluate (100/101)`. Replay
  compiles the declaration again and thereby repeats the addition. A Lean
  export covers the compiled problem, which here is only the total. The
  limits on expansion still apply. All terms of one request share 262,144
  units of work, and totals are formed in pairs. If the work runs out or a
  partial total has more than 65,536 bits, the sum is written out term by
  term instead. A long one then ends with `expression limit`.

### Subsets and scoped predicates

```yaml
version: 1
given: {V: [5,8,2,7]}
unknowns:
  x: {type: function, from: "subsets(V,2)", to: 0..1}
constraints:
  - forall: {S: "subsets(V,3)"}
    require: "not all_equal(e in subsets(S,2): x(e))"
goal: {count: x}
```

Each subset is enumerated once in increasing label order. An index set
has distinct labels. Subset sizes range from one through eight and each
domain has at most 4,096 entries. A subset may itself be the source of a
nested subset. Refer to a subset-indexed function with the bound subset.
Use a rectangular domain for ordered pairs. No quotient by vertex or
color permutations is implied.

Ordered and distinctness predicates accept the same binders as sums.
For example `all_different(i in I, j in I where i<j: a(j)-a(i))`
compares every selected difference. For distinct bit coordinates a
nonconstant tuple has a sum between 1 and one less than the tuple size.
The compiler can use these bounds for `not all_equal` when every
argument is a bit. Other domains keep the general comparison.
At least two arguments are required.
Repeated expressions retain their multiplicity.

### Closed finite measures

A measure binds a domain, predicates and group action in one expression.
Omit the quotient to keep labels. Every predicate must hold simultaneously.
Within a measure, repeated predicates or generators have no additional
effect. No outer fields besides the version and goal are permitted.

```yaml
version: 1
goal:
  measure:
    domain: {functions: {domain: {product: [2, 2]}, codomain: 3}}
    quotient: [axes, values]
```

This counts ternary functions on two binary coordinates up to permuting
coordinates and renaming colors. The `factors` generator additionally
allows an independent permutation of the symbols on each axis. Products
of binary sets support any positive codomain size in the byte domain.

| Domain | Predicates | Quotient generators |
| --- | --- | --- |
| `families: {subsets: {of: n, size: k}}` | `spanning`, and for pairs also `connected`, `even_degree`, `{degree: d}` | `vertices` |
| `families: {injections: {length: 2, into: n}}` | `strongly_connected` | `vertices` |
| `orientations: {subsets: {of: n, size: 2}}` | `{outdegree: d}` | `vertices` |
| `families: {product: [n, n]}` | uniform positive `{degree: d}` required, optional `connected` | `factors` required, optional `exchange` |

A family is a subset of the indicated set. An orientation selects one
direction for each pair. A degree applies to every vertex. Spanning
requires every vertex to occur. In a product the two copies are disjoint.
`factors` acts independently on each copy and `exchange` swaps them.
Positive sizes and degrees use byte integers, with degree zero also
allowed for ordinary graphs and orientations.

Inspect `manifest.cycle_index_example` through `describe` in a research
installation. Rust callers can build `goal::measure::Measure` or load a
manifest and use the standard compilation and discovery methods. The
compiled `Cardinality` expression is a closed mathematical request.
Native verification recomputes the exact count with the supplied limits.
There is no Lean exporter for this reduction. Work charges class visits,
cycle splits, coefficient transitions and function assignments by orbit.
Retained state counts toward the table budget. Unrepresentable widths
and exhausted budgets give no cardinality.

### Exact joint integrals

The closed `integral` goal has a `domain` and one statistic. It takes no
outer data. For example, a Hermitian Gaussian with matrix variable H
has independent, centered coordinates on and above the diagonal. The
upper entries have independent real and imaginary parts.

```yaml
version: 1
goal:
  integral:
    domain:
      hermitian_gaussian:
        order: 2
        diagonal_variance: 2
        off_diagonal_component_variance: 1
    expectation:
      - trace: H^2+I
```

For Rust use `goal::measure::integrals::Integral` or the regular
manifest methods. Inspect `joint_integral_example` under `describe
manifest` in a research installation. The finite rational result is
returned as `answer.value`. Native replay reconstructs the joint law,
normalization and statistic. No Lean exporter is provided.

**Matrix laws.** The positive integral diagonal variance must be twice
the rational variance of each off-diagonal component. A second family
uses `domain: {haar: {unitary: n}}` or
`domain: {haar: {unitary_symplectic: n}}`. Here U is the random matrix
and n is its full complex size, even in the symplectic case.

The `expectation` list multiplies scalar observations. Use either traces
or absolute determinants throughout. Each observation contains
`trace` or `abs_det` of a rational polynomial in the matrix and identity
I, with optional scalar `power` defaulting to 1. Absolute determinant
powers must be even. A `covariance` list takes two real statistics.
Complex unitary trace covariance is unsupported. Trace products use
exact derivative tables. Determinants use fraction-free elimination.

**Polynomial densities.** A domain with `product` and `density`
specifies one `{interval: [a,b]}` per coordinate on identical supports.
The density multiplies the same factors on each coordinate and a power
of every pair difference. A factor `{linear: [c,d], power: k}` contributes
(c+d x) raised to k. The `density.each` list accepts nonnegative factors
with nonzero weight. The `density.pair_difference_power` can be 0, 2 or 4.
Use `probability: {each_in: [[u,v],[w,z]]}` for a union of intervals
applied to every coordinate. The compiler clips and merges intervals.
Specify exact fractions as strings.

**Walk bridges.** A `walks` domain takes equal-length `start` and `end`
lists, `increments: [-1,1]` and an integer `steps`. Every path takes
independent fair steps conditioned on its specified endpoint.
`probability.every_time` takes a list of simultaneous predicates
including endpoints. `positive` excludes zero and negative positions.
`strictly_increasing` orders the positions by path index and requires
equal parity among the starts. Impossible conditioning is an error.

### Replay and scope

The Rust entry points are `manifest::Manifest::parse`, `inspect`,
`compile`, `discover`, `discover_with_resources` and
`Discovery::certificate`. Call `Certificate::verify_against` or send
the original declaration with the outer certificate to `verify`.

```sh
jq -n --rawfile manifest problem.yaml --slurpfile r result.json \
  '{operation:"verify",manifest:$manifest,certificate:$r[0].certificate,verifier:"native"}' | nietslov agent
```

For a manifest certificate, `binding` reports `against_input` when the
caller supplies the original document and `enclosed_only` otherwise.
Always check `valid`. Passing a plain goal proof with a manifest is an
error. `lean_source` accepts the same optional original declaration.
Rust checks the declaration and recompiles it for exact agreement with
the inner proof. Where supported, Lean checks the compiled mathematical
claim. The Rust compiler and the caller's translation remain outside that
kernel proof. Keep timeouts, unavailable exports and inconclusive searches
separate from fully verified answers.

### Additional mathematical objects

In `nietslov describe manifest`, each example is a complete executable
request. The following examples cover the remaining formal object types.

| Object | Example | Semantics |
| --- | --- | --- |
| Finite arrays | `array_example` | Product axes preserve labeled entries. |
| Sequences | `statistics_example` | A recurrence and initial values bind successive entries. |
| Weighted arrays | `network_example` | Matrix entries are integers or declared scalar names. |
| Matrices | `matrix_example`, `minors_example` | Matrix words retain factor order, dimensions and symmetry. |
| Vectors | `vectors_example` | Use dot products, squared norms and distances on indexed vectors. |
| Points and signals | `metric_example`, `lag_example` | Signed orientation and aperiodic products use explicit coordinates. |
| Bounded polynomials | `integral_example` | Specify the field and exactly one of `degree` and `max_degree`. |
| Unbounded rational polynomials | `identity_example` | A quantified identity and point values constrain the unknown function. |
| Power series | `series_example` | Equations, initial values and the requested coefficient supply the problem. |
| Finite assignments | `minimizer_example` | An attaining assignment accompanies the optimal value. |

```sh
nietslov describe manifest | jq '.identity_example' | nietslov agent
```

For a finite `minimizer` or `maximizer`, ask for the attaining assignment
when the question requires a witness. A finite frontier can retain an
attaining prefix per live row. Its storage counts against the table
limit and the final example is checked on the original expressions.
Other finite objectives can require full enumeration.

For a finite `minimizer` or `maximizer` with no feasible assignment,
a complete search returns `{"kind":"empty"}`. Native replay checks the
same constraints and objective. A budget stop remains inconclusive.
A value-only minimum, maximum, expectation or conditional probability
on an empty space remains undefined.

```sh
nietslov describe manifest | jq '.empty_optimizer_example' | nietslov agent
```

## Asking for a mathematical result

```sh
nietslov construct '{"problem":"Evaluate (17-5/2)*(-1/3)"}'
echo '{"operation":"construct","problem":"Determine r^2-s^2 given r-s=0"}' | nietslov agent
nietslov construct '{"problem":"Solve a*b=22; a*b-a=11"}'
nietslov run goal-discovery --output goals
nietslov verify --verifier lean - < goals/certificate5.json
```

Use `goal::discover(problem, budget)` in Rust. Supply a complete request
in the following language. The engine discovers intermediate observations
automatically. Use `goal::discover_direct` or `"strategy":"direct"` for a
comparison with composition disabled.

| Request | Required result |
| --- | --- |
| Evaluate, Compute, Calculate or Find | An exact rational value for a closed expression |
| Expand or Simplify | Polynomial coefficients with their exponent vectors in first variable order, or a scalar |
| Solve | A unique assignment, a complete set of rational roots or square preimages with multiplicities, all assignments or the empty set |
| Factor | A scalar and primitive linear factors with multiplicities |
| Sum *expression* for i=A..B | A polynomial in the upper endpoint, the empty-range result and a value when B is numeric |
| Determine *expression* given *equations* | One value shared by all solutions and an example establishing existence |
| Image *expression* given *equations* | Every value with a witness, or the finite complement of a coordinate image |

Use single Latin letters, decimal or integer literals, parentheses, `+`,
`-`, `*`, division by nonzero scalars and integer powers of magnitude 1–32.
In a [composed target](#composed-observations), divisors and bases of
negative powers can also vary if each case proves them nonzero.
Write explicit products when in
doubt. Adjacent coefficients and letters are allowed. Separate equations
with semicolons. Simple inline LaTeX with braced fractions is supported.
Unrestricted polynomial identities hold over fields of characteristic zero.
For a finite integer domain use the form below.

The solver expands each equality as a polynomial equal to zero. It tries
the original equations and then products with monomials of total degree
at most one and two. Every monomial has a shared coordinate. All actual
solutions satisfy this linear system with the constant coordinate fixed
to one. The converse can fail. The engine checks a proposed point in
the original equations. For a requested quantity it also checks that
every free direction leaves its value unchanged. An inconsistent system
cannot justify an arbitrary value.

The [search budget](#search-resources) counts matrix entries across trials
or one normalization for a scalar or polynomial. Parsing and
expansion have separate limits including 1,024 input bytes, eight variables,
eight equations, 128 nonconstant coordinates and 4,096 uncollected terms
per expression. Exceeding a limit, an unsupported request or an insufficient
representation returns `unknown` with a reason. Multiple isolated solutions
and arbitrary solution families can remain unresolved.

For `found`, compare the certificate's `problem` and `answer` to the request
and returned result. The portable `nietslov/goal/v1` certificate gives the
depth to replay. Native verification reconstructs just that representation.
Lean proves the parsed identity, solution equivalence or forced value with
existence directly. The translation from text to mathematics is outside the
Lean proof. Inspect it using `lean_source`. An external proof that fails
to compile is a verification error.

Some kinds of certificate have no Lean proof to export. `lean_source`,
and `verify` with the `lean` verifier, refuse them with an error containing
`no Lean export`, whether or not Lean is installed. A partial bound or a
proof beyond a Lean size limit is refused with its own message. Replay
all of these natively. A finite count or optimum that no list of choices
could settle can still have a proof [from a table](#checking-a-table-in-lean).

### Search resources

```sh
nietslov describe construct
nietslov construct '{"problem":"Space a,b,c,d in 0..11; maximum 1728*a+144*b+12*c+d","budget":{"work":25000,"table_bytes":4194304,"workers":1}}'
nietslov run resource-budgets --output limits
```

Text goals accept a numeric `budget` or an object. Each field is optional.

| Field | Default | Scope |
| --- | --- | --- |
| `work` | 16,384 | Total search units across attempts and workers, up to the host's maximum `usize` |
| `table_bytes` | 33,554,432 | Retained sum and join entries, ordered row heads and matching pairs, finite-space frontiers and prefix caches, draw masks, incidence tables and affine program cells |
| `workers` | automatic | Positive upper bound on parallel draw workers, also limited by available CPUs and jobs |

The numeric form sets work alone and preserves the existing response shape.
An object adds `resources` with the effective limits, `peak_table_bytes` and
`workers_used`. The top-level `work` gives the charged units. A limit is an
allowance. Completed searches and unsupported representations can stop early.
Automatic draw scheduling stays serial below one million remaining units.
An explicit worker limit also enables parallel scheduling on smaller draws.

Storage accounts for entry sizes, retained row data and integer magnitudes.
Successive minimum search boxes reuse the allowance. Process RSS also
includes allocator overhead, spare capacity, worker scratch space and other
memory outside these indexes. Use an OS limit for a hard RSS boundary.

An incomplete search returns `unknown`. After a full unsuccessful minimum
search box, `excluded_through` records its upper endpoint. On storage
exhaustion `required_table_bytes` gives the size with the next entry included.
A rejected finite product reports its exact `required_work` as a decimal
string even when it exceeds the host integer range. Neither figure estimates
the total cost of finding an answer.

Rust callers use `goal::Resources`, `discover_with_resources`,
`discover_direct_with_resources` and `partition_proof_with_resources`.
The corresponding `verify_with_resources`, `lean_source_with_resources`
and `lean::verify_goal_with_resources` let the verifier choose its own
limits. In the CLI and agent, pass `budget` alongside a goal certificate
in `verify` or `lean_source`. With no replay request the original defaults
apply, 16,384 units for ordinary goals and up to 100 billion for balanced
draws and factored graphs. Explicit limits override both defaults. An
insufficient native replay budget returns an error. For larger results
supply the same or greater resources when checking. Certificates contain
no resource grants. Lean kernel, input shape and arithmetic limits remain
independent of native work.

### Admissible examples

```sh
nietslov construct '{"problem":"Model real x,y,z; x+y=5; y+z=8; x>2; z<6; find z-x"}'
```

The answer is 3 for every solution. The example in the certificate
must also respect both strict inequalities. When the initial solution
violates a constraint, `goal::discover` can reuse the free parameters of
an affine system to find another solution. It eliminates one parameter
at a time by comparing its lower bounds with its upper bounds. It then
reconstructs a point and checks all the original equations and guards.

The search is bounded by the request budget and a limit of 256 bound
pairs per step. Integer and disequality constraints are checked on the
reconstructed point. Finding a rational point need not settle either.
An unsuccessful search gives no proof of infeasibility.

### Periodic observations

```sh
nietslov construct '{"problem":"Model natural t; t>=5; t<100; mod(t,8)=2; mod(t,6)=4; maximum t"}'
echo '{"operation":"construct","problem":"Space k in 17..100016; where mod(k^2+2*k+1,12)=4 | mod(k,9)>7; count"}' | nietslov agent
nietslov construct '{"problem":"Evaluate mod((41^511+3)*5^1234,119)"}'
```

The answers are 82, 44,445 and 81. Use `goal::discover` or `construct`.
The engine can treat one natural variable as a repeating sequence.
Use `Model natural x` with optional separate lower or upper bounds on x,
or `Space x in lo..hi` with inclusive natural endpoints. Conditions
compare `mod(P(x),d)` to natural literals using `=`, `!=`, `<`, `<=`,
`>` or `>=`. Use parentheses, `&` and `|` to combine tests. The requests
`minimum x` and `maximum x` return a value. A `count` returns the number of
matching integers. Only a minimum can omit an upper endpoint.

P uses natural constants, addition, multiplication and positive powers.
An outer `mod` can also enclose a closed expression with large exponents.
The engine reduces after each operation, including repeated squaring.
This representation accepts positive 32-bit moduli, bounds through
2⁶³ − 1, up to 32 comparisons and expressions with a conservative
unreduced size of at most 65,536 bits. Other existing scalar forms
retain their original limits.

The least common multiple of the moduli supplies a period. Each position
checked costs one budget unit. A count uses the multiplicity of each
position in the original interval. An extremum stops at the first
accepted position from the relevant end. Missing witnesses or exhausted
budgets leave the request unanswered. Native replay reconstructs the
domain. Lean checks the witness and every better candidate, or proves
the count over the full interval by induction on repeated blocks.

### Finite spaces

```sh
nietslov construct '{"problem":"Space x,y in 1..6; where x+y>=6; probability x=y"}'
echo '{"operation":"construct","problem":"Space k in 0..3; R:Rectangle; R.width=k; R.height=k+1; expectation R.area"}' | nietslov agent
```

Conditioning on a sum of at least six leaves 26 ordered pairs, four with
equal values. The first request returns **2/13**. In the second, the
positive side lengths required by Rectangle leave three admissible
positions. The mean area is **20/3**.

Use `goal::discover` or `construct`. A `Space` consists of semicolon-separated
declarations, optional conditions and one final question. Each assignment
of **positions** carries equal initial weight. A list can repeat a value.
Each new declaration starts an independent group.

| Declaration | Meaning |
|---|---|
| `x,y in -3..7` | Independent choices from an inclusive integer range |
| `draw x,y from [2,3,3,7]` | Different positions, ordered draws without replacement |
| `pick x,y from [2,3,3,7]` | Two-element subset, bound in increasing position order |
| `let t=x+y` | A scalar expression in names already in scope |
| `where x>0 & (x=y \| t<4)` | Restrict the space before measuring |

Both ranges and lists work with all three binding forms. Use comparisons
`=`, `!=`, `<`, `<=`, `>`, `>=`. Conjunction `&` binds tighter than
disjunction `|`. Retain [object declarations](#mathematical-objects)
and their constraints if needed. Every unbound field must reduce to a
function of the positions. Unknown continuous choices have no implied
distribution.

End with `count`, `sum EXPR`, `minimum EXPR`, `maximum EXPR`,
`expectation EXPR`, `probability CONDITION` or `find EXPR`. The latter
succeeds only for a constant observation on a nonempty space. Empty
spaces have count and sum zero. Their other observations are undefined.
The goal is `measure`. Answers have kind `count` or `value`, in exact
decimal integer or rational notation. The trial index reports inclusive
upper position indices, the number of states including the initial
state and the total feasible multiplicity. Work counts attempted
position transitions, including excluded positions.

When a space uses only explicit axes and `where` filters, the solver can
also evaluate scalar operations on the outcomes. For example,

```sh
nietslov construct '{"problem":"Space x,y in 0..3; where mod(x+y,3)=1; expectation max(x,y)"}'
```

This returns 2. The solver collects the operands of the filters and
target, compiles each shared polynomial once and retains the multiplicity
of every distinct operand tuple. It then applies the scalar operations
to each tuple. This step costs one additional work unit per tuple.
Supported operations include absolute value, rational division, exact
square root, floor, ceiling, order statistics and natural-number
operations such as remainder and greatest common divisor.

Every operation must be defined throughout the sampling space, including
positions excluded by a filter or a short-circuited disjunction. An
undefined operation leaves the request unanswered. For this representation
Lean checks domain conditions over the original position tuples in
addition to the requested result.

The native fold visits available positions directly. For total arithmetic
and order statistics, it can discard a partial assignment as soon as a
required polynomial comparison fails. It keeps all branches when an
operation could be undefined. In either case it checks the original
predicate on every surviving tuple.

The general fold uses at most eight bound positions and 64 entries per range or list
with signed 32-bit integer values. Polynomial expressions use explicit
multiplication, positive integer powers and constant divisors. The
[model limits](#relational-models) apply after expansion. Each atomic
condition uses one equation slot in a model. Spaces on explicit axes
can instead collect the operands of up to 32 comparisons, including
those in the requested probability. The compiled observation and its
constraints share a cap of 128 coefficients and output slots. Axis
exponents are limited to 64. Exhaustion gives `unknown`.

Native verification repeats the finite fold. Lean evaluates the
original expressions independently over positions, checking replacement
and order by their indices. For independent axes the exporter lists at
most 2,048 cumulative prefixes, trying early filters when the full
product exceeds that. Beyond it, Lean checks [a table](#checking-a-table-in-lean) where one exists.
Otherwise the replay work allowance limits the cumulative prefixes. A
draw counts prefixes of distinct positions. A pick counts only increasing
position tuples. Equal entries at different positions remain distinct. A
compressed native result can require a larger replay allowance for
positional export.

#### Counts with overlapping sums

```sh
nietslov construct '{"problem":"Space a,b,c,d,e,f,g,h,j,k,l,m in 0..1; where a+b+c+d+e+f+g+h+j+k+l+m=5; count"}'
nietslov run partial-sums --output totals
nietslov verify --verifier lean - < totals/certificate0.json
```

When a space cannot use the general reader, an independent-position
`count` can use up to 128 variables, 512 comparisons and 16,384 input
bytes. Supply one or more `where` filters joined by `&`. Compare sums of
distinct variable names with signed 32-bit integers using `=`, `>=` or
`<=`. Each list or range has at most 64 entries. Draws, picks, disjunctions
and computed expressions remain subject to the general limits except for
[balanced draws](#balanced-draws).

The API orders each sum by declaration order and shares identical
prefixes. At most 512 distinct partial sums may be needed. Once a sum
has no future use the solver drops it. At each block boundary it adds
the multiplicities of identical remaining sums using arbitrary precision.
A block has at most 64 local assignments. Work counts each incoming
state and each position tried while building a new local transition.
The trace gives the cumulative number of states at block boundaries.

The certificate retains the original problem and exact count. Native
verification recomputes the fold. Lean checks [a table](#checking-a-table-in-lean)
of the original intervals and domain entries.

#### Positive integer ranges and Vieta descent

```sh
nietslov construct '{"problem":"Space a,b,c in 1..96; where a^2+b^2+c^2=3*a*b*c; count"}'
```

A `count` over three through eight independent positive integer ranges
can exceed 64 entries per range when a mandatory equality reduces to
the Markov–Hurwitz equation ∑ xᵢ² = k ∏ xᵢ with k a positive integer.
The example counts 34 labeled triples. Adding `a<=b & b<=c` leaves
seven. Endpoints are signed 32-bit integers. All other filters are
checked on the labeled solutions. An equality inside a disjunction
alone cannot generate the search. Ordinary input and model limits apply.

Sort a solution and call its last two coordinates y ≤ z. For each
coordinate t, replacing it by the sum of all other squares divided
by t gives the other positive integer root of its quadratic. Replacing
a nonmaximum strictly exceeds the maximum. Only a unique maximum can
decrease. Thus each sorted nonminimal tuple has exactly one smaller
parent. Repeated coordinates generate the same child only once.

At a minimal tuple let h be k times the product of the first n−2
entries and S their square sum. Both roots of
`t² − hy t + S + y²` must be at least y, with z the smaller one.
Their sum and product imply h ≥ 3 and (h−2)y² ≤ S ≤ (n−2)y².
This bounds the prefix product and y independently of the input
ranges. From these finitely many roots, follow increasing replacements
until the sorted upper bounds exclude the entire branch. Lower bounds
and other filters affect only the final labelings.

Work charges prefix visits, candidate y values, sorted tuples and
partial labelings. Native verification recomputes the count. Lean does
not follow the descent. It checks short ranges through [a table](#checking-a-table-in-lean).

#### Maximum binary selections

For `Space` with independent binary variables, the objective can be
the sum of all variables. The [study](../experiments/binary_selections.rs)
uses these restrictions, also shown by `binary_selections_example` in
`nietslov describe construct`.

* A sum of distinct variables can require at most one, at least one,
  or exactly one. Pair conflicts give a graph of compatible choices.
  A proper coloring bounds every clique from above. If a requirement
  is still unmet, at least one of its remaining members must be used.
  The search branches on the requirement with the fewest options.
* A sum of distinct products of two variables can allow at most one.
  Each pair must occur once, and the graph of products must split
  into complete blocks. The solver prepares the valid subsets of each
  block once. Selecting k members costs k(k−1)/2 product rows.
  Balancing the remaining block sizes gives a lower bound on cost.
  The search tries totals from largest to smallest and rejects any
  repeated use of a row, conflict or unmet requirement.

Limits are 128 variables, 128 lower bounds, 128 product rows and 12
variables per product block. Other shapes can still use the finite
expression solver. The table limit covers the incidence masks and
block choices. The work limit covers preparation, search and the final
check of the winning assignment against the original expressions.
Native replay repeats this argument. Lean instead checks [a table](#checking-a-table-in-lean)
of the selections, within its size limit.

#### Affine caps

When every comparison forbids selecting an entire triple in a binary
maximum, a pair of vertices may determine the third. The solver checks
each connected component for ternary affine coordinates. Starting from
an arbitrary origin, it extends a basis using the inferred third points.
It then checks every pair against the reconstructed coordinates. Missing
lines, conflicting completions and nonaffine geometries prevent this
reduction. Unrestricted positions contribute one each.

Split the last coordinate into three parallel sections. A forbidden
line is either inside one section or has one point in each. Section
sizes can be sorted because permutations of the three labels preserve
both cases. Translating the first two sections independently and the
last by minus their sum preserves lines. A common invertible linear
map sends a basis of the first section's span to initial coordinate
vectors. This also covers lower-dimensional spans.

The search tests total sizes in descending order. For each pair of
sections the third must avoid every point completing a line across them.
Search within the remaining points checks internal lines. A single
search per dimension suffices for isomorphic components. The final
assignment is checked against the original expressions. Native replay
reconstructs the coordinates and the search. Lean instead checks
[a table](#checking-a-table-in-lean) of the selections, within its size limit.

The binary selection limits apply. A section must fit in fewer than
32 bits. The largest supported component therefore has 81 points.
Work covers the pair and section checks. The table limit covers the
incidence and retained section masks. See `affine_caps_example` in
`nietslov describe construct` and the [study](../experiments/affine_caps.rs).

#### Complete graph incidence

For a count over independent binary variables, sums of distinct names
can identify edges. A candidate labeling must place every variable on
one vertex pair, with exactly one variable per pair. Neither names nor
the order of the constraints supply a proof. See `edge_counts_example`
in `nietslov describe construct`.

* If the total is n−1 and each nontrivial cut has a positive sum,
  the selected edges form a spanning tree. The solver constructs every
  cut from the vertex stars. It checks all other restrictions as exact
  sums, with up to eight such marks, including marks on cuts. By the
  [weighted matrix-tree theorem](https://web.stanford.edu/~lindrew/18.212.pdf#page=90)
  the desired count is a coefficient of a Laplacian minor. A large
  requested exponent can be replaced by its complement on n−1 edges.
  The determinant expansion retains only degrees up to those requested.
* To exclude a two-coloring, each of two families must forbid every
  monochromatic clique of its size in its color. Co-occurrences
  suggest stars. After checking the labeling, the solver verifies the
  number of distinct supports and their vertex sets. It applies the
  [Ramsey upper bound with the parity improvement](https://math.mit.edu/~apost/courses/18.204_2018/ramsey-numbers.pdf#page=4).
  Only a contradiction permits disregarding further restrictions.

This reduction accepts up to 2 MiB and 16,384 comparisons. It tries
trees on 4–13 vertices and coloring exclusions on up to 22 vertices
with clique sizes 3–8. Additional restrictions can prevent recognition.
Work covers the incidence checks and coefficient computation. The table
limit covers the degree masks and determinant table, capped at 2²²
coefficients. The existing small folds retain precedence. Native
verification repeats the reduction. Lean instead checks [a table](#checking-a-table-in-lean)
of the edges, which only small graphs allow.
See the [installed study](../experiments/edge_counts.rs).

#### Weighted selections on a sphere

For at least three sites with the same positive squared radius, require a
binary selector per site by `b^2=b` over the reals. Each pair must have a
squared distance at least `c*b_i*b_j` with common positive integer `c`.
Maximize a positively weighted sum of all selectors, using integer weights.
The engine matches coordinate axes and recovers which selector belongs
to each point from all incident pairs. Repeated, missing or inconsistent
pairs prevent this reduction.

Normalize the required squared distance by the squared radius to get
`g`. A selected set of size `m` can carry the largest `m` rewards in any
order. Unselected sites may repeat a point. The certificate gives
original coordinates and all selector values. Each coordinate is an
integer multiple of one fixed square root per axis. This keeps the
norms and pair distances rational. Native replay reconstructs the
bound and witness. There is no Lean export.

- For `g > 2`, all off-diagonal inner products are negative. An affine
  dependence would give disjoint convex combinations with a common
  value, whose squared norm would be negative. Thus `m <= d+1`. The
  nonnegative squared norm of the sum gives `m(g-2) <= g`. A centered
  simplex attains the smaller bound. Beyond the diameter one site fits.
- For `g <= 2`, signed axes give up to `2d` sites. With
  `s = 1-g/2`, an off-diagonal product `t` satisfies
  `t^2 <= s + (s-1)t`. Sum and apply the trace bound
  `tr(G^2) >= m^2/d` and the nonnegative sum of Gram entries to get
  `m(1/d-s) <= g`. A bound that leaves room for more sites is insufficient.
- For `g <= 1`, try a triangle and its antipodes in two dimensions,
  or signed pairs of coordinate axes divided by the square root of two
  in higher dimensions. Fitting every site proves optimality immediately.
  At `g = 1` the circle bound follows by summing consecutive angles.
  When a higher-dimensional contact bound is needed, the identity
  `kissing_bound` records the dimension. The verifier assumes the
  published optimality theorems for [three dimensions](https://arxiv.org/abs/math/0410324)
  and [four dimensions](https://annals.math.princeton.edu/2008/168-1/p01).
  It checks the reduction and attainment. It does not reprove those theorems.

Other successful cases use `spherical_selection`. Unsupported separations,
incomplete matches and exhausted budgets yield no proof from this method.
See `active_sphere_example` in `nietslov describe construct` and the
[installed study](../experiments/active_sphere.rs).

#### Counts of order relations

A binary space can encode a relation by one bit for each directed
pair of distinct labels. Opposite bits must sum to at most one
(or have zero product), or every opposite sum must be exactly one.
Transitive closure requires every implication `x*y<=z`. The equivalent
`x+y<=1+z` also works. The engine reconstructs the labels from directed
triangles, checks every conclusion in both orientations, and requires
all comparisons to be accounted for. Names and declaration order carry
no information. The supported range is three through twelve labels.

Total orders correspond to permutations. For partial orders,
inclusion-exclusion over nonempty subsets of maximal elements removes
at least three labels across successive selections. The engine counts
extensions of the remaining orders by their downward closed subsets.
It merges isomorphic bases using the least predecessor list over
topological orders, retaining all label multiplicities. This is a
count of labeled relations, including the empty relation when allowed.

The table limit covers the retained levels, ideals and signed terms.
Work covers recognition, canonical ordering, ideal generation and
placement counts. Native replay recomputes the count. Lean checks small
cases by listing the relations. See `order_relations_example` in
`nietslov describe construct` and the [study](../experiments/order_relations.rs).

#### Counts from row and column exclusions

For independent finite positions sharing a set of distinct values,
the count operation can identify a rectangle from pairwise inequalities.
The longer side must equal the size of the value set, at most nine.
The shorter side must have length at least two. The intersection of
two adjacent cells’ closed neighborhoods gives a line. The engine
recovers both axes and checks the entire inequality graph, including
the absence of extra exclusions. Repeated inequalities are harmless.

A row is a perfect matching of columns to available values. Remove
one matching at a time. When every remaining edge must occur, choose
one edge and move its matching first, restoring the possible orders
in the count. Otherwise enumerate all next matchings. The result
includes all labelings. To reuse a completion count, the engine must
exhibit row and column permutations preserving every available edge.
Distance profiles only narrow this search.

Work covers reconstruction, matching branches, profile comparisons
and permutation trials. Each retained table entry charges the profile,
the remaining masks and the count. Exhaustion and arithmetic overflow
produce no certificate. Native replay repeats the calculation. Lean
instead checks [a table](#checking-a-table-in-lean) of the entries,
within its size limit. See `latin_rectangles_example` in
`nietslov describe construct` and the [study](../experiments/latin_rectangles.rs).

#### Cycles through binary words

For a finite binary count, sums of squared differences give Hamming
distances. The engine can recover groups of coordinates belonging to
one word when each pair is required to differ. It checks every axis
matching, including consistency around cycles. Distance one must be
required along a single cycle through all positions. Bit equalities
can fix any subset of one word. All other constraints must be covered.

The current mask fits all words of lengths two through five. Translate
the selected word to zero and order the coordinate changes to search
one representative per axis permutation. Multiply by the orderings and
the allowed translations. Labels are retained, so reversing a traversal
counts separately. Work covers reconstruction, visits and candidate
steps. The search table stores one 32-bit neighbor mask per word.
Native verification repeats the calculation. Lean checks small cases by
listing the words. See `cyclic_words_example` in `nietslov describe construct` and the
[installed study](../experiments/cyclic_words.rs).

#### Counts with conditional choices

Suppose disjoint groups of binary variables each sum to one. Then
`a*x+b*y+c*z` is a Boolean lookup if `a+b+c=1`. Its value is the
entry paired with the selected variable. An omitted entry gives zero.
A term containing two different members of one group also vanishes.
The solver tries both factors of the first term to recover a selector
group. Multiple live entries for a single selector prevent this
interpretation.

An equality between two such sums becomes implications in both
directions. Each true product on the left forces the entry chosen on
the right, and conversely. Indexing the implications by their premises
lets each new selection trigger just the relevant checks. Once these
consequences are exhausted, the search branches on an unassigned group.
Every branch fixes one distinct choice. A contradiction contributes zero.

All variables must belong to exactly one group. The reduction supports
up to 128 variables and 262,144 units for expanding sums and building
the implication index. Existing small counts keep their earlier solver.
If its frontier table cannot fit, propagation can use the remaining work
and the released memory. For larger count inputs, up to 2 MiB, the full
system must compile before admission. Table bytes cover the group masks
and indexed implications. Work includes construction and all triggered
rule scans. Incomplete searches give no count. Native replay reconstructs
the implications. Lean instead checks [a table](#checking-a-table-in-lean)
of the choices, within its size limit. See `conditional_choices_example`
in `nietslov describe construct` and the [study](../experiments/conditional_choices.rs).

#### Exact covers

A binary position can represent a choice that meets several requirements.
For example, in `Space a,b,c in 0..1; where a+b=1 & b+c=1; count`
one may choose `b` alone or both `a` and `c`. When each distinct sum
requires exactly one selection, the input can contain up to 4,096 binary
positions, 128 distinct sums and 512 comparisons. For 257 or more
positions the text limit rises from 16,384 bytes to 2 MiB. The same
sum can have separate upper and lower bounds meeting at one. A name may
occur only once per sum. Each domain contains zero and one exactly once.

The solver groups choices covering the same requirements and retains
their multiplicity. It factors disconnected groups and doubles the
count for each unused position. Within a group it picks the uncovered
requirement with the fewest compatible choices and branches on these
choices. The remaining requirements determine all future choices.
The table budget covers the incidence lists and up to 262,144 cached
counts. Work charges visits and scans of candidate choices. Exhaustion
never returns a partial count.

Existing small folds retain precedence. An eligible prefix fold can
also use this reduction if its table cannot fit. Native verification
recomputes the count. Lean checks [a table](#checking-a-table-in-lean) of the
positions, which large covers exceed.
See the [installed study](../experiments/exact_covers.rs).

#### Balanced draws

```sh
nietslov construct '{"problem":"Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t; count"}'
nietslov run balanced-draws --output groups
nietslov verify --verifier lean - < groups/certificate0.json
```

The example counts 2,592 assignments. A single `draw` must use every
position once. Use `where` and `&` to equate the sums directly or through a
shared `let` sum. The equalities must connect all sums into one group.
Each sum uses two to five distinct names. Positions
with equal values remain distinguishable. The extended reader accepts
at most 25 positions and 16,384 input bytes.

The sums must partition the variables into equally sized groups, or
form two such partitions with every group in the first meeting each
group in the second exactly once. Up to two further sums may each meet
every group in both partitions exactly once. The engine discovers this
structure from membership. The total of the draw divided by the number
of groups fixes the common sum. A nonintegral quotient gives count zero.

The count includes all labelings. Two extra sums induce a relative
permutation. Its cycle lengths determine which pairings are compatible
and how many labelings each admits. The [table budget](#search-resources) limits the incidence index.
Intersections larger than 256 candidates use a wider worker buffer.

Work charges the total
check, candidate subsets, ordered pairs in the incidence index, first
partition nodes, local transversal sets, second partition extensions and
candidate transversal pairs. Exhaustion returns `unknown`. The trace gives the number of eligible sets
in `parameters` when indexed, and cumulative work in `index.states`.
Lean independently sums over individual unused positions for up to nine
positions. Larger counts return `Lean draw limit` on export.

#### Certifying a draw reduction

```sh
nietslov describe draw_reduction
nietslov draw_reduction '{"problem":"Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t; count","check":true}'
nietslov run draw-reductions --output reductions
```

`goal::draw_reduction(problem)` generates a `DrawReduction` for a
balanced draw with an integral common sum. The result contains the
original `problem`, forced `total`, number of eligible position subsets
(`candidates`), symmetry group size (`multiplicity`) and Lean `source`.
It accepts the same block shapes and subset limit as balanced draws.
The search allows 65,536 nodes and selects a subgroup of at most 32
permutations. It can fix blocks to meet this bound.

`DrawReduction::verify()` regenerates the source, checks all fields and
runs Lean 4.37.1. Pass `check: true` over JSON to request this step.
When `reduction_verified` is true the kernel has proved that the subsets
are complete and duplicate-free, and that each compatible representative
accounts for exactly `multiplicity` solutions. The proof also gives a
recurrence for counting representatives. Its numerical value remains
open. Use `verify` on an answer certificate for the separate count check.

#### Checking the partition search

```sh
nietslov describe partition_proof
nietslov partition_proof '{"problem":"Space draw a,b,c,d from [-1,-1,1,1]; let t=a+b; where c+d=t; count","scope":"count","check":true}'
nietslov run partition-proofs --output partitions
```

`goal::partition_proof(problem, scope, budget)` returns a `PartitionProof`.
The original draw must have an integral common sum. The source embeds
its signed values and all blocks. The kernel checks a separate search
over position subsets. It counts the two cover roles separately and
assigns labels by refining the possible images of each block. This
independently checks the mathematics behind the native shortcuts.

| `PartitionScope` | JSON scope | What Lean checks | Success field |
| --- | --- | --- | --- |
| `Algorithm` | `algorithm` (default) | The partition recurrence counts every labeled solution exactly once. Its value remains unevaluated. | `algorithm_verified` |
| `FirstPair` | `first_pair` | The exact `subtotal` with both unordered partitions fixed in their specified roles. Requires two covers. | `subtotal_verified` |
| `Count` | `count` | The exact `count` for the whole draw. | `count_verified` |

`first_pair` takes the first contributing pair in native search order.
`partitions` and `transversals` use zero-based indices into the input
values. The proof checks the complete transversal list and the subtotal
for those partitions. The search order is outside the theorem.

The default native budget is 16,384. Numerical requests accept the same
[resource settings](#search-resources) as balanced draws. A generated numerical claim is unverified
until `PartitionProof::verify()` succeeds. Set `check` to true to run the
kernel through JSON. The budget limits native work only. Numerical proofs
can use substantial memory. The ordinary 5 × 5 full count exceeded 16 GiB.
For large problems, export the source and check it with a resource limit.
The existing answer verifier retains its nine-position limit.

### Mathematical objects

```sh
nietslov describe construct
nietslov construct '{"problem":"Theory A,B:Motion; A.time=2; A.distance=30; A.speed=B.speed; B.distance=45; find B.time"}'
echo '{"operation":"construct","problem":"Theory type Gauge(x:real,y:real)=y=3*x+1; A,B:Gauge; A.x=2; B.x=A.y; find B.y"}' | nietslov agent
```

The two trips share a speed. The requested duration is **3**. The second
request introduces a new mathematical object. Each instance has its own
input and output. Connecting the first output to the second input gives
a final reading of **22**.

Use `goal::discover` or `construct`. Both accept
`Theory DECL; FACT; ...; find EXPR`. The built-in definitions appear in
`goal::THEORY_TYPES` and the `types` field of `describe construct`.
Additional definitions in `goal::OBJECT_TYPES` appear under `objects`.
An object name there is imported on first use unless already defined
locally. Each entry uses the same syntax as a local definition without the
leading `type `. These definitions specify the model's assumptions.
For example, Motion has a strictly positive duration and nonnegative
distance and speed. Use a scalar rate for signed change. Work in a
single consistent system of units.

- Bind names before use with `A,B:Rectangle` or `k:integer`. Scalar
  domains are `real`, `positive`, `nonnegative`, `integer` and
  `natural` (includes zero). A field such as `A.area` always denotes the
  same quantity. `Segment` contains points, so `S.start.x` is a scalar.
- Define a type with `type Name(field:Type,other:Type)=FACT&FACT`.
  Omit the equals sign and facts for a record with independent fields.
  Inside its definition only its own fields are visible. Types may nest.
  A type must be used. Recursive instantiation and shadowing a built-in
  type are rejected. Names are case sensitive and begin with a letter
  followed by letters or digits. Underscores separate field paths in
  the compiled model.
- State simultaneous comparisons and equations. Use the scalar expression
  syntax of [Model](#relational-models) with explicit multiplication.
  Each attribute is a scalar wherever an expression accepts one.
  Unit conversions are never implicit.
  The last clause requests one scalar value.

The compiler first binds literal observations, then looks for equalities
that can define remaining fields. It orders dependencies, preserves
constraints even when a field is substituted and leaves cycles as
simultaneous equations. Integer coordinates remain explicit. A directly
observed sign restriction can exclude an otherwise possible root. The
resulting Model is the replayable `interpretation`. A certificate binds
the entire original Theory request. Lean verifies the unfolded model,
including a satisfying instance for a determined result. Applicability
of a type to the situation and the meaning of its defining equations
remain assumptions.

Limits include 1,024 bytes each for input and compiled model, 24 bytes
per flattened field name, eight levels below each root, 128 objects
including scalar fields and 128 expanded facts. Model limits apply to
the remaining unknowns and constraints. A determination can fail even
when a value is unique, including when a polynomial factor remains
unresolved.

### Measured objects

```sh
nietslov describe construct
echo '{"operation":"construct","problem":"Measure A:Motion; B:Motion; A=3 km; A=20 min; B.speed=A.speed; B=12 km; find B.time in h"}' | nietslov agent
```

The two journeys share a speed. The second takes **4/3 h**. Give each
object a name and a type, record literal observations or equal fields,
then ask for one field. Use one declaration per object. A literal can be
a signed integer, decimal or fraction. Supply units on every literal or
omit them throughout. An equality between fields requires matching
dimensions. Omit a field name only when its dimension singles it out.
A length alone cannot distinguish the side of a square from its perimeter.
Fields ending in `OverPi` must always be named. They denote a quantity
divided by π.

The public catalog exposes `goal::MEASURE_TYPES` as `dimensions` and
`goal::MEASURE_UNITS` as `units`. Each unit entry gives its spellings,
axis (0 for length, 1 for time, 2 for mass), exponent, numerator and
denominator of the scale before exponentiation in metres, seconds or
kilograms. Thus one litre is (1/10 m)³. Use `cm^2`, `cm²` or
`square centimetres` for area, and `/` or ` per ` for rates. An explicit
`in UNIT` selects the output basis. Other axes use metres, seconds or
kilograms. Without a requested unit, all observations must agree on one
scale per axis.

Use `Measure X:Cube; X.volume=8 L; find X.side in cm` to obtain
**20 cm**. The clauses correspond to the formal fields. Lean checks
the normalized equations and witnesses. Units and conversions are
assumptions of that mathematical proof.

For a nonnegative target, a projection certificate may include a
`positive_factor` in ascending powers. The verifier checks the original
polynomial identity, an explicit sign restriction and a monic factor
with nonnegative coefficients and positive constant. Such a factor has
no root on the allowed half-line. This can certify a unique positive
side from a volume even when the polynomial does not split into
rational linear factors.

### Relational models

Use `goal::discover` or the text `construct` operation. The same text
works through the agent transport.

```sh
echo '{"operation":"construct","problem":"Model poly u 2; u[1]=3; u(0)=7; find u(4)-u(-4)"}' | nietslov agent
nietslov construct '{"problem":"Model seq natural s 6=5|s(i-1)+2; positive x; rate(total(s),x,3); find x"}'
nietslov construct '{"problem":"Model rel shear(A,k,B)=B.x=A.x+k*A.y&B.y=A.y; point U=3,7; point V=17,7; real k; shear(U,k,V); find k"}'
```

Start with `Model`, separate declarations and facts with semicolons and
end with `find EXPR`. Use the original measurement units consistently.
A model is a formal statement. The caller is responsible for matching it
to the original wording, including units, object identity and domain.

| Input | Meaning |
|---|---|
| `real x,y`, `positive p`, `nonnegative u`, `integer k`, `natural n` | Unknown scalars. Naturals include zero. |
| `rational x` | Rational coordinate requiring a rational witness. The legacy syntax `inferred real x` remains an alias. |
| `let a=EXPR` | A scoped name for a previously expressible quantity. |
| `poly f 2`, `poly g <=3` | Unspecified polynomials of exact or bounded degree. `f(7)` evaluates and `f[2]` refers to the quadratic coefficient. |
| `point A`, `point B=u,v` | Unknown or given point with coordinates `A.x`, `A.y`. |
| `seq integer a 4=4,3,7,9` | Four entries in order. `a(1)` is first. `total(a)` and `avg(a)` require a complete sequence. |
| `seq real b 6=1\|b(i-1)/2` | Initial terms before the bar, then the update for each remaining one-based index `i`. Terms may depend on earlier terms and scalar unknowns. Indices must be closed. |
| `rate(a,t,r)`, `ratio(a,b,c,d)` | Uniform amount over positive duration, or equal ratios with both divisors nonzero. |
| `distance(A,B,d)`, `midpoint(A,B,M)`, `collinear(A,B,C)` | Nonnegative Euclidean distance, midpoint or collinearity. |
| `parallel(A,B,C,D)`, `perpendicular(A,B,C,D)` | Directions of AB and CD, each with distinct endpoints. Parallel includes coincident lines. |
| `turn(A,C,B)`, `translate(A,u,v,B)`, `reflectX(A,k,B)`, `reflectY(A,k,B)` | B is A after a counterclockwise quarter turn around C, a translation, a reflection across x = k or one across y = k. |
| `rel link(a,b,t)=a+2*b=t&a>0` | Local relation defined by simultaneous comparisons separated by `&`. Uppercase initial parameters are points, lowercase are scalars. Only formal parameters are in scope. Each definition must be used. |

Use `=`, `!=`, `<`, `<=`, `>` or `>=` for one comparison. Write
multiplication explicitly. Division requires a nonzero constant divisor,
except in an objective with [one free coordinate](#one-free-coordinate).
Use powers from 1 to 32. Model, Theory and Space share the same scalar
operations as Evaluate. Variance, dot products, determinants and traces
accept polynomial entries. Order statistics, rounding, absolute value,
square roots and natural-number operations normally require known arguments.
[Composed targets](#composed-observations), [finite spaces](#finite-spaces)
and [periodic observations](#periodic-observations) can also use bound variables.
For example, `Space x,y in 1..3; probability det([[x,1],[y,1]])=0`
returns 1/3. An unsupported operation on a bound variable stays unresolved.

A complete Model sequence can supply the entries to `sum`, `product`, `mean`,
`sumsq`, `pvar`, `svar`, `min`, `max`, `range` or `median`, subject to the same
restrictions. For example, `Model real x; seq real a 4=x|a(i-1)+3; a(4)=17; find mean(a)`
determines the starting term and returns 25/2.

Names start with an ASCII letter followed by ASCII letters, digits
or underscores, up to 24 characters. Keywords, built-ins and i are reserved.
Each request has at most 1024 bytes, eight unknown scalar coordinates
including coefficients, eight equality rows, 64 terms per sequence and
256 closed checks. Expansion limits also apply.

**Proof boundary.** Scalar and point bindings expand structurally.
A polynomial of exact degree requires a nonzero leading coefficient.
Closed sequence terms are evaluated once, with separate checks on steps
and indexed lookups. Each symbolic term expands into its defining expression
with the original domain guard. Lean checks the expanded polynomial and
the closed indices. A closed model returns a value. With unknowns,
a determined answer includes an admissible assignment. The equality
proof can cover a larger domain. One rational witness must satisfy
every original comparison and integrality requirement. The existence
check prevents contradictory data from implying an answer.

For an affine observation the solver can project simultaneous linear
conditions onto its value to exclude candidates, including endpoints
ruled out by a strict inequality. The optional `projection.excluded` array holds
root and power pairs. Both retained and excluded factors participate
in the checked identity. Lean checks the expanded equations, rational
witness and any necessary restriction on the requested root in an ordered
field. It trusts the translation from declarations to that statement.
Unresolved cases include irrational witnesses and some nonlinear
restrictions. A search limit gives `unknown`.
A local relation introduces hypotheses. Supplying an inferred theorem or
a reduction as a hypothesis changes the question.

### Factored search

```sh
nietslov construct '{"problem":"Model natural u,v,w,t; u>0; v>0; w>0; u^2+2*v^2+3*w^2=t^2; minimum t"}'
nietslov run factored-search --output factored
```

When a scalar `Model` extremum or an independent `Space` count or
extremum exceeds the dense expression limit, `goal::discover` can
keep a shared graph. Each `let` references its defining node. The
optional `Discovery.factorization` reports variables, nodes, constraints
after compression, the size of one complete pairwise `all_different`
group, forced coordinates and the number of additive input terms.
A graph can accompany `unknown`. Only a certificate supplies an answer.

For a natural minimum, discovery also tries the graph after a dense
attempt fails. It derives finite sublevel sets in two cases.

- A target bounds the input coordinates from above. Each remaining
  coordinate is fixed by an equation `f(inputs) = c*y^k` with positive
  integral `c,k`. The search joins compatible tuples on their shared
  inputs. It exhausts the first successful box before returning a minimum.
- A sum of independent positive multiples of coordinate powers equals
  a positive multiple of a target power. Each input coefficient and
  exponent must be at least the corresponding target coefficient and
  exponent. Nonnegativity then bounds each input by the target.
  The solver indexes partial sums, looking for exact complements in
  ascending target order.

Both accept individual integral lower bounds.

A weighted sum of three positive powers with a common exponent can use
a smaller index. Suppose the coefficients (including the target's) are
congruent and nonzero modulo a prime `p > 3` with `p - 1` dividing the
exponent `k`. A least solution cannot have all four bases divisible by
`p`, since division would give a smaller solution. Modulo `p`, each
power is zero or one, so exactly two inputs are multiples of `p`.
Discovery requires lower bounds that permit this division. It tries
each inequivalent choice of the remaining input. For even powers, the
same argument modulo four can also exclude even targets when all
coefficients share one odd residue.

For an isolated input `z`, the difference `D*t^k - C*z^k` must be
divisible by `p^k`. Linked lists of equal residues generate those
differences in increasing order for each target. The solver joins
differences with the other two terms in disjoint value intervals. A
full index triggers another batch in the same interval. Hash hits
require exact equality. All orientations must be settled, even after
a witness is found. Only a completed box advances `excluded_through`.
Work charges setup, row visits, candidate pairs and collision checks.
The table allowance covers the powers, links, cursors and join index.

```sh
nietslov construct '{"problem":"Model natural x,y,z,t; x>0; y>0; z>0; 16*x^4+26*y^4+31*z^4=t^4; minimum t","budget":{"work":350000,"table_bytes":65536}}'
nietslov run power-windows --output windows
```

A third representation applies when the requested minimum is a shared
value of several copies of `c*x^p + d*y^q` on disjoint pairs covering the
natural variables. Coefficients and powers must be positive integers.
The solver follows the equalities from the requested expression and
reports the number of copies in `factorization.shared_images`. It merges
the increasing rows once. Each emitted pair costs one unit. Only pairs
at the current value can participate in a joint assignment. The original
predicates decide whether a combination works, including whether pairs
may repeat. Each tested assignment costs one unit. Row heads and current
matches share the table allowance.

```sh
nietslov construct '{"problem":"Model natural a,b,c,d; a>0; b>0; c>0; d>0; a<c; 2*a^2+b^3=2*c^2+d^3; minimum 2*a^2+b^3"}'
nietslov run ordered-representations --output ordered
```

A `sublevel` certificate
contains an attaining assignment. Native verification checks the original
equations and inequalities and repeats the search. Lean checks finite
integer spaces without determinants through [a table](#checking-a-table-in-lean).
Other graphs have no Lean export. Work charges each tuple evaluation and join
visit, including the first dense attempt. The default budget is 16,384.
[Explicit limits](#search-resources) control discovery and native replay.
Incomplete searches, table limits and arithmetic overflow leave the
answer open.

The graph accepts up to 2 MiB of input, 128 scalars in a model or
256 in a finite space, and 65,536 comparisons. It supports integer
constants, addition, subtraction, multiplication, positive integral
powers up to 32, `max` and square determinants of order at most 12.
Each independent axis has up to 4,096 signed 32-bit entries with
multiplicity. Counts, probabilities, sums and expectations keep the
16,384-byte and 512-comparison limits. The dense and specialized
readers keep their existing limits.

### Finding a finite frontier

```sh
nietslov construct '{"problem":"Space x in [-2,-2,3]; a,b,c,d,e,f,g,h,j,k,l,m,n,o in 0..1; let t=max(0,x^2-5); where x+a<4; probability t>0"}'
```

The answer is `1/5`. There are two copies of −2, each compatible
with both values of a. Only one choice of a admits 3. The other
axes have the same multiplicity in the numerator and denominator.

Use `goal::discover_with_resources` in Rust, or send the
`finite_frontier_example` from `describe construct` to the agent.
The existing certificate stores the original question and the exact
count or value. Native verification rebuilds the calculation.

A short formula can still require too many polynomial coefficients.
The reader checks the limit of 128 slots, one per output plus one per
stored monomial, before committing to a coefficient table. If the
expanded table is too wide, the engine can evaluate the same sum,
expectation, event or extremum using its original factors. For example,
the seven binary factors in `finite_product_example` expand to 128
terms before the output slot.

An ordinary `Space` with independent axes can also execute a shared
integer graph while retaining its original expressions for Lean export.
The compiler bounds the intermediates and aggregate before taking this
path. It accepts total integer operations including minimum, maximum,
absolute value and remainder of a nonnegative dividend by a positive
constant. Partial operations and wider arithmetic retain their original
evaluation and domain checks. Surrounding whitespace does not select
an evaluator within the finite input limit.

For a large constrained product the engine tries to forget each
variable after its last use. It compares declaration order, expression
order and a traversal of neighboring constraints. At each step the
remaining comparisons and shared arithmetic determine which partial
assignments have identical continuations. Counts add their multiplicities.
Sums carry the total of the observable so far. Extrema keep the better
partial value. Probabilities divide the count satisfying both the
condition and event by the count satisfying the condition alone.
Conditions may conjoin comparisons and parenthesized unions of integer
equalities. A union counts an assignment once even if several equalities
hold. An empty conditioning space has count and sum zero. Its conditional
means, probabilities and extrema are undefined.

This reduction applies to factored finite measurements, large constrained
counts and extrema, and large additive extrema even without constraints.
Ordinary counts dominated by local tests can merge prefixes even below
16,384 tuples. Other small counts and extrema retain direct enumeration.
Complete distinctness groups and determinants keep their own paths.
A transition costs one work unit per distinct
axis value and incoming state. Both live tables count toward the storage
limit. There is no guarantee of a narrow frontier. An incomplete layer,
a table limit or signed 128-bit overflow supplies no answer. A separate
one-sided bound can still be available.

### Checking a table in Lean

```sh
nietslov construct '{"problem":"Space a,b,c,d,f,g,h in 1..6; where max(a,b)>=c; sum a*b"}'
nietslov run table-proofs --output tables
nietslov verify --verifier lean - < tables/certificate0.json
```

Lean can check a count, sum, mean, probability or optimum over finite
integer choices without going through the choices. The exported file
first states the whole question. For the example above it reads:

```lean
def d0 : List Int := [1, 2, 3, 4, 5, 6]
noncomputable def output : List Int :=
  d0.flatMap fun (v0 : Int) => -- a
  d0.flatMap fun (v1 : Int) => -- b
  d0.flatMap fun (v2 : Int) => -- c
  d0.flatMap fun (_v3 : Int) => -- d
  d0.flatMap fun (_v4 : Int) => -- f
  d0.flatMap fun (_v5 : Int) => -- g
  d0.flatMap fun (_v6 : Int) => -- h
  only (max v0 v1 ≥ v2) <|
  [v0 * v1]
```

`output` has one entry for every choice that meets the conditions. The
theorem `certified` is a statement about this list. Repeated entries of a
domain count separately.

| Answer | Theorem |
| --- | --- |
| Count | `output.length = N` |
| Sum | `output.sum = S` |
| Mean | `output ≠ [] ∧ (output.sum : Rat) / output.length = q` |
| Probability | `Given.output ≠ [] ∧ (output.length : Rat) / Given.output.length = q`, where `Given` leaves out the event |
| Maximum | `m ∈ output ∧ ∀ a ∈ output, a ≤ m` |
| Maximizer | `gives x y = [m] ∧ ∀ a ∈ output, a ≤ m`, where `gives` is the same question at one choice |
| Nothing allowed | `output = []` |

Two partial choices can share the rest of the calculation when every
unfinished condition and the unfinished target have the same value so
far. [`lean/Table.lean`](../lean/Table.lean) proves for all questions of
this form, in any order of the variables, that merging them changes no
answer. The exported file writes one short function per variable. Lean
checks that these functions are the table of the question above and then
evaluates them in its kernel, which computes equal calls once. The file
contains nothing from the native table except the order of the variables.

The supported operations are addition, subtraction, multiplication,
powers, `min`, `max`, absolute value and remainders by a positive
constant. The exporter fills the same table first. A wrong answer gives
`answer does not follow`. A table that would take Lean more than about
fifteen seconds or two gigabytes gives `Lean table limit`, even if native
replay is fast.

### Recovering a finite order

A factored `Space` can ask for a minimum or maximum over a complete
order or a directed tour without declaring its vertices. Use
`goal::discover_with_resources` in Rust. For the CLI or agent, see
`finite_order_example` under `nietslov describe construct`.

The input axes must be binary, one zero and one one. The objective must
be affine in the axes. The solver recovers incidence from constraints,
independently of the names and declaration order.

* For a total order, one axis represents each unordered pair. Two unit
  inequalities per triple forbid the two cyclic orientations. For
  instance, `a+b-c>=0 & a+b-c<=1` rules out the two cycles when the
  three variables compare the first and second objects, the second
  and third, and the first and third. Fix individual comparisons with
  equalities. The reconstruction checks every forbidden corner and the
  consistency of all edge orientations.
* For a tour, one axis represents each directed edge between distinct
  vertices. Outgoing and incoming sums at each vertex must be one.
  Every proper nonempty subset must have an outgoing sum of at least
  one. The engine reconstructs the two partitions of edges and checks
  the complete family of cuts, including both directions.

The supported sizes start at five objects. Edge sets must fit in 128
bits. On each extension, the table retains a best cost for the visited
set and, for a tour, its last vertex. Work charges affine traversal,
cut checks and attempted extensions. Native verification reconstructs
the order and repeats the optimization. Lean instead checks
[a table](#checking-a-table-in-lean) of the edges, which only small orders
and tours allow. Incomplete constraints may still admit a different finite
search. Only completed searches can supply a value.

### Joining equal sums with bounded storage

```sh
nietslov construct '{"problem":"Space x,y,z,w in 0..79; where x+y=z+w; count"}'
```

The [finite frontier](#finding-a-finite-frontier) reveals a useful special
case. With three or four independent axes and one equality, the only
quantity crossing an axis boundary may be the unfinished sum. Each axis
can then contribute any checked integer expression of its own value.
The engine evaluates these contributions once, orders them and combines
ties. Pairing the longest list with the shortest leaves two sorted
streams. For three axes one list is the singleton zero. A heap stores
one head per row. Matching groups contribute the product of their
multiplicities. Signed domains and repeated entries are allowed.

This is a count reduction on the shared expression graph. Smaller
enumerations and the dedicated prefix and dense readers keep their
own paths. Work charges each axis entry and each pair removed from a
stream. Storage includes the contribution lists and heap heads.
On overflow or interruption no partial total is certified.
Native verification rebuilds both streams. The Rust API is
`goal::discover_with_resources`. The JSON request in `sum_stream_example`
is available through `describe construct`.

### Counting by symmetry and interval length

For larger products, a finite count can use a different order of
representatives. The axes must share the domain `1..m` with maximum
`m`. Each comparison orders a word against a permutation of its
coordinates. The offsets and sorted coefficients must match on the two
sides. For weights in increasing order each weight must exceed
`(m−1)` times the sum of all smaller weights. Thus one step at the
first differing coordinate outweighs every possible change after it.
This proves the same lexicographic order for expanded sums and nested
products, including different scales or bases across comparisons.
One common coordinate order must select minima throughout or maxima
throughout. The solver checks group closure, transitivity and the
action on the remaining axes.

Integer inequalities are made strict before removing positive common
factors. Bounded polynomial expansion includes determinant guards.
On positive axes, affine factors with the same unsigned coefficients
can be multiplied when each pair sums to a polynomial with nonnegative
coefficients and at least one positive coefficient. At most one factor
can then be nonpositive, including zero. The product has positive sign
exactly when every factor is positive. Multiplying by the unsigned form
preserves the sign and can expose a polynomial in squares.

The solver looks for an invariant inequality `F = -K Z² + L Z + M > 0`,
where `Z` is a label or its square and `K` is a positive multiple of
another coordinate in the same representation. It verifies that
`L² + 4 K M` is a positive multiple of two images of the other guard.
On `F > 0` their signs agree. A connected graph of these identities
proves that changing the orbit representative preserves the entire
predicate. Every additional guard must be a proved positive expression,
a duplicate or a member of this same orbit. The coefficients must also separate into two interchangeable
blocks with at most one product interaction.

Placing a maximum first leaves one interval of possible final labels
per surviving block pair. Integer squares check its endpoints. Lexical
comparisons clip this interval, using the remaining positions to decide
equality at a tie. A completed scan sums the lengths. Native verification
reconstructs the reduction and repeats the count. There is no Lean
export for this path.

Work covers graph setup, group composition, block construction and
candidate block pairs. The table allowance covers retained block rows
and labels. Above 16,384 tuples, increasing the work allowance to the
product size keeps the interval scan eligible during discovery and
replay. If the proof obligations fail, the ordinary product limit
still applies. A stopped scan supplies no count. An independently
verified bound may still be available.

```sh
nietslov run orbit-intervals --output bracelets
```

### Attained bounds

```sh
nietslov construct '{"problem":"Model real u,v; u>=0; v>=0; 2*u+v<=17; u+3*v<=21; maximum 4*u+3*v"}'
echo '{"operation":"construct","problem":"Model real x; x>=-2; minimum x/3+7"}' | nietslov agent
```

End a `Model` with at least one unknown with `minimum EXPR` or
`maximum EXPR`. The same requests work through `goal::discover`.
The result has goal `minimum` or `maximum`. An `extremum` answer contains
the rational `value`, one attaining assignment in `example` and sparse
`weights`. The first example returns 39 at (6, 5). Multiplying the two
upper bounds by 9/5 and 2/5 gives exactly the desired upper bound.

Each weight is a pair of a zero-based source index and a rational string.
The sources in order are the nonzero equality residuals, then the
positive and nonnegative conditions written with zero on the right.
When the objective or a source contains products or higher powers,
append each nonzero affine equality residual multiplied by each scalar
variable, in equation order then variable order. Use the model's
expanded declarations and internal variable order. Equality residuals
use left minus right. Inequality weights must be nonnegative.

The weighted sum equals objective minus value for a minimum and value
minus objective for a maximum. Native verification checks this polynomial
identity and evaluates every premise and the objective at the witness.
Lean proves the inequality over an ordered field and checks an exact
rational assignment including any integer or disequality conditions.

Nonlinear proofs specify an `identity`. Tangent bounds on active
faces also carry nonnegative guard multipliers in `weights`.
`tangent` supports an affine objective on a definite ellipsoid,
including cross terms and affine sections. The engine solves for the
contact point and factors the quadratic form into positive squares.
The same factorization proves a minimum of a positive definite quadratic
or a maximum of a negative definite quadratic subject to affine equalities.
The stationary point must also satisfy the original guards. Closed
affine inequalities can [select a boundary](#quadratic-bounds-on-affine-faces).
`discriminant` bounds an affine function of the product of three
coordinates when their sum and sum of pairwise products are fixed.
It uses the squared product of pairwise differences. Both
require an exact rational endpoint construction and an admissible
witness. For example, `Model real x,y; 4*x^2+9*y^2=36; minimum 4*x`
returns −12 at (−3,0).

For a homogeneous quartic objective T with one quadratic equality
B = r, r nonzero, the solver can propose a direction v with zero or one
in each position. It checks the sign of B(v) against r. A minimum
requires an exact proof that B(v)² T − T(v) B² is nonnegative everywhere.
A maximum reverses the sign. This works over real coordinates, including
individual nonnegativity conditions. The attainable point uses a shared
scale sqrt(r/B(v)), or scales one linear block by r/B(v). Irrational
coordinates in `example` use `sqrt(rational)`.

- `ordered_gaps` replaces even powers with powers of squares. For
  translation-invariant forms it can instead translate the least
  coordinate to zero. It checks coefficients in all required orders
  of the resulting coordinates, using one order when symmetry is proved.
  Multiplying by the sum of the gaps can resolve a mixed sign. That sum
  is positive away from the zero gap vector, where homogeneity applies.
- `principal_minors` discovers a block making B linear and T quadratic
  in that block. It proves all principal minors of the symmetric gap
  matrix nonnegative using the same coordinate checks.

Native replay reconstructs the direction from the attaining assignment
and checks its exact scale, value and polynomial sign. Neither identity
has a Lean exporter. Failure of a sufficient sign test leaves the bound open.

```sh
nietslov construct '{"problem":"Model real a,b,c,d,e; a^2+b^2+c^2+d^2+e^2=7; minimum a^4+b^4+c^4+d^4+e^4"}'
```

`symmetric_vertex` reduces a symmetric polynomial of degree at most six
in three variables to a quadratic in their product when the first two
elementary symmetric functions are known. The vertex must be the requested
extremum and attainable at r, r + √d, r − √d with r the mean. The
certificate includes those coordinates and checks the sign restrictions.

`balanced_product` bounds a scaled and translated product of three
nonnegative monomials with a fixed positive sum. Each has degree at most
two. The solver constructs equality in the arithmetic–geometric mean
inequality using the exponent matrix. It checks all three factors on a
common square-root scale. This reduction requires three sign-restricted
variables and a full-rank exponent matrix.

`finite_image` substitutes a chain of polynomial definitions into a
closing equation. It can remove factors forbidden by disequalities.
If the observation satisfies a quadratic relation with two rational
values, the optimum still needs a witness. This reduction uses a cubic
factor shared with the selected level and coprime to every excluded
condition. Repeated `root(...)` expressions in an example designate
the same arbitrary real root of that cubic. The Lean theorem quantifies
over ordered fields where every monic cubic has a root. As with the
square-root property for radical witnesses, this real-field property
is explicit in the theorem parameters.

For extrema on integer coordinates (including naturals) the reader rounds a
one-variable affine inequality inward to its equivalent closed integer bound.
For example, `n<6` and `2*n<=11` both yield `n<=5`. This step precedes the
weighted proof.

The search treats distinct monomials as independent coordinates when
deriving bounds. A relaxed endpoint must be attainable in the original
model. Open endpoints, loose bounds, missing witnesses, unbounded
objectives and exhausted resources can all give `unknown`. At most 128
monomial coordinates and 256 bound pairs per elimination step are used
within the shared budget. The solver spends work on coefficient entries,
specializations, root searches and verification.

#### One free coordinate

```sh
nietslov construct '{"problem":"Model real x; maximum (2*x-1)/(x^2+2)"}'
nietslov construct '{"problem":"Model real x,h; x^2*h=32; x>0; minimum x^2+4*x*h"}'
nietslov construct '{"problem":"Model positive x; minimum 2*x+3/x"}'
```

If no other method proves a bound, the solver tries to write the objective
with a single coordinate. An equation that is linear in a coordinate gives it
as a quotient of polynomials in another one. The first maximum is 1/2 at
x = 2. The minimum of the second objective is 48 at (4, 2).

The real roots of the derivative, of each divisor and of each condition cut
the line into intervals. The objective is monotone on every interval. Its
values at the cuts and its limits at open ends therefore decide. For integer
coordinates the first and last integer of every interval take the place of
the cuts. The free coordinate is rational if it is declared `rational`, or if
a rational coordinate is a fraction of degree one in it. An irrational cut
then counts only as a limit. `Model rational x; (x^2-2)^2*(x-5)>=0; minimum
x^2` has the minimum 25 at x = 5, because x = √2 is excluded.

A rational optimum has kind `extremum`, the identity `critical` and no
`weights`. Replay does not repeat the search. It evaluates the objective at
the example and proves that the difference from the value keeps one sign
under the conditions. Any other optimum has kind `algebraic_extremum`. The
last minimum is 2√6 at x = √6/2. Its `value` and every entry of `example`
are exact numbers:

| Field | Contents |
|---|---|
| `closed` | A formula with a square root, or null. |
| `polynomial` | Integer coefficients in ascending order. |
| `lower`, `upper` | Rational ends. Exactly one root of the polynomial lies between them. Equal ends are the number itself. |

Replay derives an algebraic optimum again.

`lean_source` exports both kinds. The theorem holds in every ordered field
of characteristic zero. It solves the equations in the order of the
elimination, so every condition, divisor and difference from the value
becomes the sign of a polynomial in the free coordinate. An equation first
loses every factor that it shares with a condition `≠`. Rational cuts split
the line into pieces. On each piece a polynomial equals a positive
number times powers of distances to the cuts, or keeps the sign of its
Bernstein coefficients after the piece is halved. For an algebraic optimum
the claim covers every root t of the example's polynomial between its
rational ends, and the kernel checks that the polynomial changes sign
there. The difference from the value at s, times the squares of the
divisors at s and t, is (s − t)² times the divisor at s times a polynomial
in t, modulo the polynomial of t. The interval is halved until that
polynomial, the conditions and the divisors keep one sign on it. Where the difference vanishes faster than (s − t)², as for
(x² − 2)² at x = √2, the reason is `turning point has no Lean export`. So
it is where the conditions leave only a few irrational points, as
b = a² − 2, a = b² − 2 and a ≠ b do. A
polynomial of degree above 12, more than 32 cuts or more than 64 pieces in
a subdivision give `Lean table limit`.

Only this method accepts an objective that divides by an unknown expression.
No divisor may vanish under the conditions, even if it cancels. The other
coordinates must follow from the equations, with up to 16 coordinates in
all, at most 512 terms and degree 64 after each step and 128 conditions. The
work grows with the degree and with the length of the coefficients.

An open question states the `reason`. The first five are final:

| Reason | Example |
|---|---|
| `the objective is unbounded` | `Model real x; x!=0; minimum x+1/x` |
| `the bound is approached but not attained` | `Model positive x; minimum 1/x` |
| `a divisor vanishes on the domain` | `Model real x; minimum 1/x` |
| `inconsistent conditions` | `Model real x; x>2; x<1; minimum x+1/x` |
| `no rational point attains the bound` | `Model rational x; x>0; minimum 2*x+3/x` |
| `a quotient needs a single free coordinate` | `Model real x,y; minimum x/y+y/x` |
| `a rational coordinate is a fraction of higher degree in the free one` | `Model rational x; real y; x=y^2; y>0; minimum 2*y+3/y` |

A divisor that is zero everywhere vanishes on the domain unless the
conditions leave no point, as in `Model real x; x^2<0; minimum 1/(x-x)`.

### Possible values

```sh
nietslov construct '{"problem":"Image x*y given (x*y-1)*(x*y+2)=0"}'
echo '{"operation":"construct","problem":"Given x^2=1, find all possible values of x"}' | nietslov agent
```

Use `goal::discover` or `construct` with `Image EXPR given EQUATIONS`.
For unrestricted polynomial observations the claim holds in every field
of characteristic zero. `answer.values` lists the distinct values in
increasing rational order. Each entry in
`answer.examples` gives one assignment for the value at the same index.
Empty arrays certify inconsistency. The examples need not exhaust the
assignments. For the first request above the product is either −2 or 1,
with infinitely many choices of x and y for either product.

`Determine` still requires one common value and a nonempty solution set.
A `relations` composition derives consequences from polynomial premises
before introducing the observation. It can cancel factors with explicit
nonzero guards and eliminate a coordinate from a single equation with a
provably nonzero monomial coefficient. A constant remainder still requires
an admissible witness. A pure cube with a rational root determines its
coordinate over ordered fields.

For a complete autocorrelation on three to five coordinates, `Image` can
factor the product of the coefficient polynomial and its reversal.
This path requires distinct rational reciprocal pairs and rational scales.
It checks both signs for every choice and returns the sorted image.
`nietslov run hidden-relations --output relations` exercises both paths.

For unrestricted nonlinear equations, it first tries the original
unlifted representation. If that does not settle the observation,
it asks the same projection question as `Image` and accepts a singleton.
For a quadratic in two unknowns, discriminant endpoints can suggest
integer slices to search for a witness. Failure to find a point supplies
no evidence against a value.

When several given equations have the same leading monomial, direct
cancellation can expose a lower-degree equation before substitution.
The solver tracks the linear combination in the original coordinates.

The optional `projection` field of a goal certificate supplies a polynomial
identity. Let fᵢ be the left side minus the right side of each given
equality, followed by t minus the requested expression. Each entry
in `multipliers` is a sparse polynomial hᵢ encoded as pairs of exponent
vectors and rational strings. Coordinates follow the first appearance of
variables in the target, then the givens, with t last. Terms have strictly
increasing lexicographic exponent vectors. Native replay multiplies out

```text
sumᵢ hᵢ fᵢ = productⱼ (t − valueⱼ)^powersⱼ
```

and checks every example against the original equations and observation.
The exponents in `powers` belong to this identity. They carry no claim
about the number of assignments. Lean checks the identity before using
the givens, then proves coverage and existence for each reported value.
Projection certificates have depth zero. Verification uses the supplied
identity and examples without searching for them.

This is a bounded search. Up to 64 rows, 512 terms per polynomial, total
degree 64 and a final covering polynomial of degree at most 12 are
supported. The budget counts term operations, specializations, root
search and the closing arithmetic checks. Unresolved factors, missing
rational witnesses and exhausted resources can all give `unknown`.
For example, the image of x² given x² = 2 depends on the field. The
solver cannot give one set with rational witnesses for every field.

### Real quadratic witnesses

```sh
nietslov construct '{"problem":"Model real a,b; a+b=7; a*b=11; find a^4+b^4"}'
```

A real declaration in `Model`, `Theory` or a recovered number group
allows irrational coordinates. For example, `Theory x:real; x^2=7; find x^4`
and `Let x be a real number. If x^2=7, find x^4.` both replay as
`Model real x; x^2=7; find x^4` and give 49. A bare `Determine` request
supplies no such domain.
If a projection fixes a rational value but rational witness search
fails, Nietslov can restrict the equations to an affine line. A quadratic
on that line may supply a common square root. In this example the
coordinates are 7/2 − √5/2 and 7/2 + √5/2 and their fourth powers sum
to 487. A polynomial identity separately proves uniqueness of the value.

An optional `projection.quadratic` contains a positive integer `square`
as a string and one pair of rational strings per coordinate in variable
order. A pair [a, b] represents a + b z with z² = square. All coordinates
share z. The readable `answer.example` must match those pairs. Native
verification substitutes into the original equations and the requested
expression and checks the constant and linear coefficients modulo
z² − square. It rejects a mismatch even when the displayed value is right.

Lean proves the theorem over an ordered field with square roots of all
nonnegative elements, a property of the reals. The theorem explicitly
quantifies this property and checks nonnegativity before using it.
The extension also accepts `Determine … given … over the reals` and an
explicit declaration such as `Real x,y satisfy x+y=6 and xy=7. Find x^2+y^2.`
The declaration must cover exactly the variables in the request. Unknown
point coordinates and nonnegative real variables admit a shared square
root. When a coordinate must be nonnegative the checker requires a
nonnegative offset and coefficient of the nonnegative root. For example,
two distance equations can imply an affine constraint by cancellation
while the shared distance is irrational. A restriction involving only
fixed rational coordinates can be checked directly. Integer conditions
still require a rational witness. Unrestricted
`Determine` and `Image` retain the field-independent guarantee above.

For `Determine 1/u+1/v given u+v=9; u*v=14 over the reals`, the result
is 9/14. For a variable denominator, projection keeps the numerator N
and denominator D of the requested expression and a product G of
all divisor conditions, including those in the givens. The graph
equation is G(tD−N) = 0. If a cleared solution makes any divisor zero
then every t satisfies this equation there, so a finite covering
identity is impossible. The engine can therefore abstain even if the
answer would be unique after excluding those points. Lean checks
definedness and the conclusion in the original expressions.

### Composed observations

```sh
nietslov construct '{"problem":"Determine abs(x+y) given x^2+y^2=65; x*y=28"}'
echo '{"operation":"construct","problem":"Image max(x,y) given x+y=4 over 0..4"}' | nietslov agent
nietslov run composed-observations --output composed
nietslov verify --verifier native - < composed/certificate4.json
nietslov verify --verifier lean - < composed/certificate4.json
```

The first request proves that the sum is either −11 or 11. Both give
11 after taking the absolute value. The second returns 2, 3 and 4.
Use `Determine … given …` or `Image … given …` with polynomial equations.
For nonpolynomial targets the solver can project operands, condition later projections
on earlier values and reject combinations that violate a linking equation.

A `Model` or `Theory` declaration can use the same scalar operations.
For example, `Model integer x; x^2=9; find abs(x)` returns 3. For a bounded
natural domain, the finite plan filters the points by every condition
before evaluating a polynomial or scalar target. With integer coordinates,
an affine lower bound that excludes −1 and every smaller integer also
establishes nonnegativity. The original bound still applies.

A projection can cover several possible inputs giving the same output.
If that fails, a model can instead determine a single rational operand
under its original restrictions. For example,
`Model real z; z^2=576; z>0; find sqrt(z+1)` gives 5. The restriction
excludes the negative root before taking the square root. Omitting
`z>0` leaves the request unresolved. Rejecting one example alone cannot
exclude a whole branch.

The `determined` plan has one step. Its projection proves the operand
has exactly one value and supplies an admissible assignment. The final
calculation may use that value repeatedly. For example,
`Model real r; r^2=26; find (r^2)/(r^2)` returns 1. Its quadratic
witness establishes existence over the reals. The scalar calculation
only uses 26. The same witness restrictions apply on replay. Native and
Lean verification also check closed calculations in the premises, such
as `Model real t; t^2=sqrt(625); find abs(t)`.

A nonempty image requires a solution even for a component that
contributes no operand.
An undefined operation on any feasible branch leaves the request open.
For example, `Determine sqrt(x) given x^2=4` has a negative branch.
For `Determine x/x given x^2=x` the branch at zero prevents cancellation.
Even `0*(1/x)` requires a proof that x cannot vanish.

A depth-zero goal certificate may carry `composition` in place of
`projection`. Its `plan` selects shared expressions, coordinates, a whole
system, connected components, a finite integer index or a determined operand. Within each
component coordinates follow their order of appearance in the givens.
The `steps` list contains the ordered local images, examples and
projection identities.
The checker reconstructs each local question and every required child
from the original request and preceding results. It checks the identities,
tests every link and reconstructs the complete image and final witnesses.
For the finite plan the steps are empty and replay rebuilds the index.
Omitting a case or supplying an extra step invalidates the certificate.

Three real reductions also use an empty `steps` array. The `moments`
plan takes the first n power sums of n variables for 2 ≤ n ≤ 4.
For a sum of the same rational function of each variable, the power
sums fix the multiset. The witness supplies every root including repeats.
Lean checks the annihilating polynomial and interpolates the function
on its distinct roots, checking every denominator. A pole, an incomplete
set of powers or failure to split the polynomial over the rationals
prevents this reduction.

For homogeneous quadratic forms set equal to constants, `square_forms`
looks for independent signed sums of the coordinates whose squares follow
from the equations and earlier products. This applies to two through four
unrestricted real variables and polynomial targets of degree above two.
Each step retains both signs of a positive rational square, takes zero
once and excludes a negative square by order. Every admissible leaf must
give the same answer and at least one must exist. Native replay reconstructs
the basis and all branches. Lean proves the cases in the original variables.

The `products` plan handles even powers with up to eight real variables.
It recovers entries of the matrix M = xxᵀ by linear projection, then
uses Mᵢⱼ Mₖₖ = Mᵢₖ Mⱼₖ at positive diagonal entries to determine more
products. A consistent assignment with one square root per connected
group must satisfy every original equation. Independent changes of sign
within this construction preserve the reported even powers.

Lean proves the original conclusion, including an assignment for each
reported value. Polynomial covers use characteristic-zero fields. Targets
with deferred scalar operations use rational arithmetic and explicit
domain conditions. Integer domains use bounded natural numbers and Lean
checks any inferred bounds. The native checker and Lean export require
no new search for a projection. Lean may need more resources for large
case splits or boxes.

The default 16,384 work units are shared across direct search, attempted
plans, splits and joins. Larger systems reserve part of this allowance
for composition. The direct control can therefore explore a single
projection further. Each composition allows up to 128 projection steps,
256 live rows and 256 distinct results. Exhaustion gives `unknown`.

### Observations and definitions

```sh
nietslov construct '{"problem":"Determine (u+2v)^5 given 3u+6v=15"}'
nietslov construct '{"problem":"Let f(t)=t^3-2t and g(z)=3z+4. Evaluate f(g(-2))"}'
echo '{"operation":"construct","problem":"Let f(x)=(2x-5)^2. Solve f(t)=9"}' | nietslov agent
```

A value request may start with `If EQUATIONS,` or `Given EQUATIONS,`.
It may instead place the equations after `given`, `when`, `if`, `where`
or `at`. Include all
premises, including ones unrelated to the requested expression.

Use `Let f(t)=EXPR. REQUEST` or `Define f(t)=EXPR. REQUEST` for a unary
polynomial. Up to eight definitions can appear together in declaration
order. Each body may use its own parameter and earlier functions. It
cannot depend on any other variable. Names for functions and parameters
are single letters. Calls expand by structural substitution with a
512-node limit per substitution. An undefined argument is rejected even
when the function is constant. The certificate retains the complete text.
Lean sees the expanded expression. The translation, including expansion
of definitions, remains outside its proof.

For a nonlinear polynomial observation with affine equations, Nietslov
finds a particular solution and a basis for all possible changes of the
variables. It substitutes this representation into the observation.
Only a constant polynomial gives a unique value. This trial uses one
matrix entry per row and coordinate plus one normalization. The optional
`parameters` field reports the dimension of the solution space, including
zero for a unique point. If expansion exceeds the limit, the solver can
still try multiplying the equations as above. Explicit finite integer
domains continue to use their own index.

### Closed operations inside a request

```sh
nietslov construct '{"problem":"Determine (x+y)^2 given x+y=choose(8,3)"}'
nietslov construct '{"problem":"Count x+y=choose(5,2) over nonnegative integers"}'
echo '{"operation":"construct","problem":"Sum sqrt(4)*j for j=1..n"}' | nietslov agent
```

Arguments are normally closed and evaluated before search, including
inside constraints and function definitions. A [composed observation](#composed-observations)
can also evaluate these operations in the target after proving a finite
set of possible arguments. Lean checks the domain
and exact value together with the requested conclusion.

| Expression | Domain and result |
|---|---|
| `abs(x)`, `floor(x)`, `ceil(x)` | Absolute value, floor or ceiling of a rational |
| `sqrt(x)`, `\sqrt{x}` | Nonnegative rational square root, if exact |
| `factorial(n)`, `n!` | Factorial of a natural number up to 128, including 0! = 1 |
| `choose(n,k)`, `\binom{n}{k}` | Natural arguments up to 128, zero when k exceeds n |
| `gcd(a,b)`, `lcm(a,b)` | Greatest common divisor or least common multiple of two natural numbers, zero for (0,0) |
| `mod(a,b)` | Nonnegative remainder for natural a and positive b |

Numerators and denominators at these boundaries are limited to 1,024 bits.
Write `3! = x` with a space to avoid `!=`. Double factorials and irrational
roots return `unknown`. `Determine sqrt(x) given x=4` returns 2.

### Observations of finite lists

```sh
nietslov construct '{"problem":"Solve mean(a,7,10)=6"}'
nietslov construct '{"problem":"Evaluate median(13,-5,2,7)"}'
nietslov construct '{"problem":"Determine dot([25%,75%],[r,s]) given r+3s=48"}'
echo '{"operation":"construct","problem":"Count sumsq(r,s)=25 over 0..5"}' | nietslov agent
```

List entries are expressions. Each occurrence counts, including duplicates.
Use nonempty comma-separated lists inside calls. The following operations
compose with other expressions in a single request.

| Expression | Meaning |
|---|---|
| `sum(a,b,c)`, `product(a,b,c)` | Sum or product of all entries |
| `sumsq(a,b,c)` | Sum of their squares |
| `mean(a,b,c)` | Arithmetic mean |
| `pvar(a,b,c)`, `svar(a,b,c)` | Sum of squared deviations from the mean divided by n or n−1 |
| `dot([a,b],[c,d])` | Sum of pairwise products of two equally long vectors |
| `min(a,b,c)`, `max(a,b,c)`, `range(a,b,c)` | Minimum, maximum or maximum minus minimum |
| `median(a,b,c)` | Middle entry after sorting, averaging both middle entries for even length |

A sample
of size one gives `unknown`. Order comparisons use rational entries,
either closed or proved case by case in a composed target. Lean sorts
them independently. Integer constraints accept sums, products, squares
and dot products of integer expressions. They exclude divisions and
variances.

An attached percent sign divides by 100. Write
`12.5% * 16`. An apparent remainder such as `17%5` is rejected.
Percentages return exact rational values.

### Matrix observations

```sh
nietslov construct '{"problem":"Evaluate rank([[2,4,0],[1,2,0],[0,0,3]])"}'
nietslov construct '{"problem":"Compute inverse([[2,-1],[-4,2]])"}'
nietslov construct '{"problem":"Evaluate $\\det\\begin{pmatrix} 3 & 4 \\\\ 2 & 5 \\end{pmatrix}$"}'
echo '{"operation":"construct","problem":"Find the eigenvalues of [[2,1],[0,2]]"}' | nietslov agent
```

Use a rectangular list of nonempty rows. In the table, replace A with
the entire matrix. The reader also accepts a single TeX `matrix`,
`pmatrix` or `bmatrix` environment. Indices start at zero.

| Request | Result |
|---|---|
| `Evaluate rank(A)` | Number of independent rows, their indices and weights reconstructing every row |
| `Evaluate nullspace(A)` | Basis vectors as rows and the free columns used to read their coefficients |
| `Evaluate inverse(A)` | Entries of the two-sided inverse or a nonzero left kernel vector proving singularity |
| `Evaluate charpoly(A)` | Coefficients and powers of the characteristic polynomial det(tI − A) |
| `Evaluate eigenvalues(A)` | Complete list of eigenvalues with algebraic multiplicities when the characteristic polynomial splits over the rationals |
| `det(A)`, `trace(A)` | Scalar expressions that can also appear in equations, observations, counts and calculus |

Rank and nullspace accept rectangular matrices. The other operations
require square matrices. Each dimension is at most six, reduced to
four for determinants, characteristic polynomials and eigenvalues.
The ordinary expression limits also apply. Only determinants and
traces allow unknown entries. Inside `trace` or `det`, an exponent from 1 through
32 applies to the square matrix itself. A matrix of the same dimensions
may then be added or subtracted. For instance
`Evaluate trace([[1,2],[3,4]]^2)` returns 29. Expansion of the diagonal
products shares a limit of 512 copied expression nodes.
For example, `Determine det([[u,v],[1,1]])
given u-v=11` has the value 11 while both entries remain free.

For a free 3×3 real matrix a separate representation accepts nine distinct
scalar names in a single declaration. Give the trace, trace of the square
and either the determinant or trace of the cube as rational constants
in any order. In the latter case Newton's identities recover the determinant.
Repeat the same matrix
in each expression. Run `nietslov describe construct` for `trace_power_example`.
From these three invariants the characteristic polynomial determines a
third-order recurrence for all power traces. A companion matrix witnesses
the givens. Lean proves the recurrence for arbitrary matrix entries and
checks the witness. The work charge is nine entries plus three per power.

Rank and nullspace cost one unit per entry. Inversion also charges
for the identity matrix. Polynomial goals use their existing budgets.
Lean checks row reconstruction and independence, equivalence to the
nullspace parametrization, both inverse products or a nonzero
annihilator. Determinants are translated to polynomial expressions by
cofactor expansion. Lean checks the resulting equations and identities.

### Polynomial calculus

```sh
nietslov construct '{"problem":"Differentiate (2x-3)^5"}'
nietslov construct '{"problem":"Let f(t)=t^3-7t+2. Find f\u0027(3)."}'
nietslov construct '{"problem":"Integrate 5 with respect to y"}'
nietslov construct '{"problem":"Evaluate $\\int_{-2}^{3} (2x+1)\\,dx$."}'
echo '{"operation":"construct","problem":"Integrate (x+2)^2 from -1 to 3"}' | nietslov agent
```

Use one variable and a polynomial of degree at most 12. State the
variable for a constant. An evaluation point or integration bound
can be a signed integer, decimal or fraction. Write `at x=3` for
evaluation, or give the function definition and ask for `f'(3)`.
Use an explicit group for a sum following a typeset derivative
operator. Typeset integrals require a differential such as `dx`.
Unbound variables, nonconstant divisors and unsupported conditions
return `unknown`.

All coefficient vectors start with the constant term. The trial uses
one unit of work per input coefficient including zero coordinates.

| Answer kind | Contents |
|---|---|
| `derivative` | Variable and derivative coefficients. Optional `at` and `value` specify the point and slope. |
| `antiderivative` | Coefficients of the primitive with zero constant. Add any constant when `arbitrary_constant` is true. |
| `integral` | Variable, original `from` and `to`, coefficients of a `primitive` and the signed `value`. Reversing the bounds reverses the sign. |

Native verification checks a polynomial identity by simultaneous Horner
evaluation of a polynomial and its first-order change. The number of
distinct checks exceeds the degree of the possible difference. The
[Lean proof](../lean/Calculus.lean) works over linearly ordered fields
and quantifies over all points or all sufficiently fine tagged
partitions. It requires the pinned Lean toolchain and its standard library.

### Polynomial sums

```sh
nietslov construct '{"problem":"Sum (u+2)^4/7 for u=0..m"}'
nietslov construct '{"problem":"Evaluate $\\sum_{j=2}^{7} (2j+1)$."}'
echo '{"operation":"construct","problem":"Let f(t)=t^3-2t. Sum f(k) for k=2..17"}' | nietslov agent
```

Bounds are inclusive. Use a nonnegative integer as the lower endpoint
and either a nonnegative integer or a different single letter as the
upper endpoint. Numeric endpoints have at most 48 digits. The summand
is a rational polynomial in the index alone, of degree at most 12,
with at most 1,024 bits per coefficient after clearing denominators and
the same limit on the denominator. Group additive summands in parentheses
in LaTeX. The parser declines expressions with unclear scope.

For `answer.kind = "sum"`, read `coefficients` in order of increasing
power of `upper`. Use the polynomial when the endpoint is at least
`start` and `below_start` (zero) otherwise. A symbolic endpoint ranges
over all natural numbers and has `value: null`. A numeric endpoint also
returns the exact `value`. For degree d the budget counts (d+1)(d+2)
entries, independent of the number of terms.

Native replay checks the boundary and the polynomial difference identity
at d+1 distinct arguments. The degree bound makes this exact. The Lean
proof uses induction on the number of terms, including a proof of the
empty interval. It evaluates a numeric result only after proving the
general formula.

### Complete root sets

```sh
nietslov construct '{"problem":"Solve y^4=4*y^2 over the reals"}'
nietslov construct '{"problem":"Factor 3y^4/7-12*y^2/7"}'
```

For one nonlinear equality in one variable, `Solve` can return `roots`
as sorted pairs of exact values and positive multiplicities. The first
example gives `[["-2",1],["0",2],["2",1]]`. An explicit `over the reals`
or `over the complex numbers` is supported when the conclusion holds over
every field of characteristic zero. `Factor` returns the scalar times
the product of `(linear * variable + constant)^multiplicity` for each
factor. Append `over the integers` to require integral coefficients.

The index searches for rational roots after clearing denominators. For
primitive leading coefficient a > 0, every rational root x has integral
a·x and |a·x| is at most a plus the largest absolute nonleading coefficient.
`root_search` records this scale and radius, index states, candidates and
remaining degree. The index accepts degrees through 12 and a radius under
2⁶⁴. Work counts states, addressed candidates and exact division attempts.
If a factor remains, `Solve` also tests whether a shift makes the polynomial
even. Its two highest coefficients determine the only possible center.
All odd coefficients must vanish after translation. The polynomial in the
squared distance must split completely into positive rational roots.
An unresolved factor still gives `unknown`. Native verification of
rational roots uses exact division without
repeating the search. Lean checks the product identity, and for `Solve`
also the equivalence between the equation and the stated solution set.

```sh
nietslov construct '{"problem":"Let g(z)=(z+2)^2-9. Solve g(g(w))=0 for w"}'
```

The optional `for w` must name the only variable of the equation. For
`kind: square_preimages`, each pair [d,m] in `squares` denotes both
center − √d and center + √d with multiplicity m per sign. The example
returns center −2 and pairs [4,1] and [10,1]. Native replay multiplies the
quadratic factors back in the original coordinate. Lean proves the exact
factorization and both directions of the solution claim over any
characteristic-zero field with square roots of nonnegative rationals,
including the reals and the complex numbers.

`Solve abs(t^2-6)=abs(t) over the reals` returns `quadratic_branches`.
Each [center,square] in `branches` contributes both center ± √square
to the union. Both the sum and difference must be quadratic with real
roots. A repeated value denotes one member of the solution set.

`Solve x^4-10*x^2+22=0` returns `nested_preimages`. Start at zero.
For each entry d in `offsets`, replace every current value y by
both signs of √(d + y). Finally add `center`. The offsets [3,5]
give ±√(5 ± √3). The solver recovers monic quadratic layers from the
coefficients, checks the complete product, and requires nondecreasing
offsets at least two so all branches stay real. The current degree
limit permits two or three layers. Both representations describe sets
without multiplicities.

For a degree-eight polynomial in a shifted variable, `radical_pairs`
describes two quadratic factors in the squared coordinate. Each [a,d]
in `pairs` contributes `center ± √(a ± √d)` with independent signs.
The engine uses a cubic resolvent to find the factors. Verification
multiplies them back and checks a > 0 and 0 < d < a² for each pair.

### Integer domains

```sh
nietslov construct '{"problem":"Count 5h+7k=70 over nonnegative integers"}'
nietslov construct '{"problem":"Solve u^2+v^2=25 over 0..7"}'
echo '{"operation":"construct","problem":"Determine r*s given r+s=1 over nonnegative integers"}' | nietslov agent
```

Append `over 0..N` for one inclusive range applying to every variable.
For large affine counts with this range, a row whose last variable has
coefficient ±1 fixes that variable from earlier choices. Lean proves the
shorter enumeration gives exactly the original list, including when a
forced value falls outside the range. This affects proof cost only.

For a sum of three positive unit fractions equal to a positive rational,
`Count` sorts the denominators a ≤ b ≤ c. For a right side m/n the bounds
are ma ≤ 3n and (ma − n)b ≤ 2na. The remaining fraction forces c.
The count restores distinct orders, including repeated denominators.
Lean proves membership in the resulting list equivalent to the original
predicate and checks its length and absence of duplicates.

For four or more interchangeable unit fractions, each sorted section
with k remaining terms of sum m/n has n/m < x ≤ kn/m for its least
denominator. Cancel common factors after each subtraction. For the last
pair x ≤ y, v = mx−n divides n² and lies in [1,n]. The complementary
factor is my−n. Since gcd(m,n)=1, v ≡ −n modulo m forces the corresponding
congruence for its complement. With n = PQ and coprime blocks, write
v = ab for divisors a of P² and b of Q². Join Qa and −P(Q²/b) modulo m,
then check the original interval including the previous denominator.
Short intervals and low storage use direct enumeration. A run of length
r divides the number of labelings by r!. Checked overflow and budget
exhaustion leave the question open. Workers share the same work allowance.
Work includes attempted denominators, trial divisions, stored or probed
divisors and examined join entries. These counts have native replay only.
The two- and three-coordinate paths keep their existing Lean proofs.

For other counts, `over positive integers` shifts each coordinate by one before
inferring bounds. For example `Count 1/u+1/v=1/4 over positive integers`
returns 5. Arithmetic can include division by a variable or a positive
integer literal. The solver clears only divisors guaranteed positive.
Lean checks the original rational equality on all successor coordinates
before using the finite count. Trial bounds apply to the zero-based indices.
With `over nonnegative integers`, the solver needs to prove an upper
bound for each variable. In a row whose nonconstant coefficients all
have one sign, each pure power bounds its variable by an exact integer
root. Mixed monomials can vanish and supply no such bound alone.
The solver also checks equations of the
form axy + bx + cy + d = 0 for distinct x and y with a ≠ 0. They imply
(ax + c)(ay + b) = bc − ad. If the product is nonzero, its absolute
value bounds both integer factors, including negative factors. A zero
product supplies no bound. Each variable keeps the smallest certified
upper bound from any row. If any variable remains unbounded by these
rules, the result is `unknown`.

```sh
nietslov construct '{"problem":"Count x*y+2*x=3*y+9 over nonnegative integers"}'
nietslov construct '{"problem":"Image x+y given x*y=6 over nonnegative integers"}'
```

The first count is 1, with inferred bounds [6, 1]. The second image
is {5, 7}. In both cases Lean derives containment from the input before
checking the entire finite domain.

Use integer constants and polynomial sums, differences and products
including positive integer powers. Each expression is limited to 64
uncollected terms. Bounds must fit in an unsigned 32-bit integer.

- `Count` returns the exact cardinality as a decimal string.
- `Solve` lists the complete set of points in lexicographic order, with
  variable names in first appearance order. More than 256 points gives
  `unknown`. Counting has no such limit.
- `Determine` returns a common value and a satisfying assignment. The
  solver first counts all feasible assignments. It then imposes the
  value observed at one witness and checks that the count is unchanged.
  No feasible assignment or more than one possible value gives `unknown`.
- `Image` and composed targets evaluate the expression at each feasible
  point within the work allowance, retaining one witness per value.

The shared work allowance counts completed index states and addressed
points. Each trial's `index` records bounds, states and the count, which
is null on incomplete search. The native checker rebuilds the index.
The Lean export checks the original integer predicates by independent
enumeration and proves any derived bounds. Large boxes can exceed the
external verifier's resources even when the counted index is small.

## Discovering infinite families

```sh
nietslov construct '{"problem":{"sum":{"power":3,"terms":3,"value":2}}}'
echo '{"operation":"construct","problem":{"run":{"power":3,"counts":[2,3,4,4,3,2]}}}' | nietslov agent
nietslov run constructions --output families
nietslov verify --verifier lean - < families/certificate1.json
nietslov lean_source --raw - < families/certificate1.json > Family.lean
```

Supply one question. Every base is an integer and the exponent is 2, 3 or 4.

- `sum` asks for infinitely many distinct ordered tuples of two or three
  bases whose powers add to `value`, a signed 64-bit integer.
- `run` asks for infinitely many positive starts N such that N+i requires
  exactly `counts[i]` powers. Supply 1–16 counts between 1 and 4.

The solver derives independent positions (`anchors`, zero-based) by
appending unit powers to shorter representations. It computes the shortest
sums modulo 2 through 16 and joins matching observations by start. It tries
integer polynomials of degree at most four and infers two-state recurrences
from triples of observations using exact linear algebra. Direct search
requires at most two independent positions of at most two terms each and
a common modular proof of minimality.

When one or both positions need more terms, the default `auto` strategy
can ask a different question. A row of k powers can come from c powers
k−c positions earlier by adding ones. For odd powers it can also come
from later positions by adding negative ones. The solver tries the
shortest extensions first. For odd powers, it can also turn a difference
of one and three powers into a difference of two pairs by negating one
base. Each new question gets a direct search only. The solver reverses
the move, selects the requested rows and checks the entire original claim
again, including growth and minimality.

```sh
echo '{"operation":"construct","problem":{"run":{"power":3,"counts":[4,4]}}}' | nietslov agent
```

When this search runs, `auxiliary` lists blocked positions, proposal and
rejection counts, and the attempted questions. Each attempt reports the
original window's zero-based `offset`, the optional reverse `transfer`
[from, to] and `moved_index` in the source row, reuse within this request,
work, rounds and outcome. The certificate always names the original
problem. No part of the trace is needed to verify it.

For comparison, `direct` disables the extra search, `nearest` tries the
first feasible unit extension, `extend` continues through unit extensions
and `blind` enumerates arbitrary extra counts within the same distance
limits. Only `auto` moves signed terms. Rust callers can select these
controls with `construction::discover_with` and `construction::Strategy`.

`rounds` records the base radius, observations retained, up to 16 example
starts, histories tested for polynomials and recurrences, and the number of
uniquely inferred steps. `work` counts sampling probes, histories and step
trials plus one unit per proposal and projection check. The optional
`budget` defaults to 8,000,000 shared across all searches for one input.
Each round keeps up to
32,768 observations and tries up to 100,000 ordered histories per length
from 2 to 5. The largest possible radius is 2048. A search can finish below
budget. `unknown` with a null certificate is inconclusive, including when
no supported plan exists. The observations need not exhaust the box.

For `found`, pass the returned `certificate` field to `verify` or
`lean_source`. Compare the checked `problem` with the question. The
`nietslov/family/v1` witness describes an orbit starting at (0,0).
`step=[p,q]` sends (x,y) to (1+x+p·y, x+q·y). Each base in `rows` has
coefficients in the order 1, x, x², x³, x⁴, y. An independent checker can
verify the initial sum or row differences, then prove they are invariant
under substitution of the step. For a run, the first row starts positive,
stays in one residue class modulo `modulus` and grows strictly. Shorter
sums must miss each required residue. For a fixed sum, `measure` gives the
sign and one-based index of a coordinate that grows strictly. Growth follows
from a positive constant increment with all other coefficients nonnegative
on the nonnegative state space. The unused field is zero.

Rust callers use `construction::discover`, the `verify` and `lean_source`
methods on `construction::Certificate`, `wire::{family_certificate, parse_family}`
and `lean::verify_family`.
Native replay checks polynomial identities without repeating discovery.
Lean export requires a valid witness. The generated theorem proves the
quantified claim directly. Rejected input to the exporter or failure of
the external proof returns an error.

## Portable certificates

```sh
nietslov certify '{"seeds":[0],"updates":[["1/3",0],["1/3","2/3"]],"target":"1/4"}' > certificate.json
nietslov verify --verifier native - < certificate.json
nietslov verify --verifier lean - < certificate.json
nietslov lean_source --raw - < certificate.json > Proof.lean
```

The last three commands take a bare certificate on stdin. In the JSON API
pass the same object as `certificate`. For example, an agent can send
`{"operation":"verify","verifier":"lean","certificate":...}` using the
result of `certify`. The response identifies the exact `problem` checked.
Compare it with the intended inputs when receiving evidence from others.

The schema `nietslov/affine-limit/v1` asserts that no finite word reaches
the target and every positive rational tolerance admits a finite word
strictly within that distance. It has two data fields alongside `schema`.

- `problem` contains nonempty `seeds`, ordered `updates` of the form
  `[a,b]` for x ↦ ax + b, and `target`. All rationals are reduced strings
  with positive denominators. Write integers as `"0"` or `"-1"`.
- `witness` contains a closed `interval`, distinct excluded `points` with
  the target first, and two words, `cycle` and `suffix`. Words list
  zero-based update indices in execution order.

An independent checker can validate the following conditions.

1. All seeds and points lie inside the interval. No seed is an excluded
   point. Every update has positive slope and maps the interval into itself.
2. Every preimage of an excluded point under every update lies outside
   the interval or is itself listed. This rules out a first visit.
3. The cycle composes to x ↦ ax + b with 0 < a < 1. Its fixed point
   b/(1−a) maps to the target under the suffix. Repeating the cycle
   before applying the suffix multiplies the error by a each time.

`certify` errors on an inconclusive search, hit, positive gap, arithmetic
limit or unsupported update system. The existing `exclusion` operation
retains those cases. A malformed certificate is an error. A rejected
witness returns `valid:false` and leaves the mathematical claim open.

Rust callers use `exclusion::System::certify`, `Certificate::verify`,
`wire::{certificate, parse_certificate}` and `lean::{source, verify}`.
Only external verification requires Lean 4.37.1. The [Lean proof](../lean/Limit.lean)
defines reachability and proves that every accepted witness implies both
claims. The adapter supplies the exact numbers. The kernel checks the
instance with `decide +kernel`. A rejection requires a proof that the
witness fails the check. Toolchain errors and resource limits return
errors. There is no fallback to another verifier.

## Proving exclusion

```sh
nietslov exclusion '{"seeds":[0],"updates":[[3,0],[3,1]]}'
```

Omit `target` to discover impossible events. Here the engine finds
exclusions modulo 3, 9, 27 and 81. For example, 64 is excluded modulo 81,
so no sequence can reach 64, 145, 226 or any other value in that class.

The `residues` result gives `classes`, each with a `modulus`, `reachable`
remainders in discovery order and the sorted `excluded` complement.
A reachable remainder says that some value has this remainder. To ask
about one exact value, supply `target`. A rational x = n/d reduces
to n times the modular inverse of d. The engine skips moduli where
an input denominator has no inverse.

Discovery tries m = 2, 3, …, charging m units of `budget` per attempt
(default 4,096, through m = 90). It skips a report if each exclusion
already follows from a reported divisor of m. No discovery within
budget gives `unknown`. Pass the result as `proof` without `target`
to check its classes. In Rust, use `System::exclusions(budget)` and
`verify_residues(&class)`. An empty result leaves the question open.

For a specific target, run

```sh
nietslov exclusion '{"seeds":[0],"updates":[["1/3",0],["1/3","2/3"]],"target":"1/4"}'
```

Give the complete list of allowed actions x → ax + b. Any finite word,
including the empty word, may act on any seed. The engine derives its
own invariant from the rational inputs. A finite record alone cannot
justify excluding an event under other possible actions.

- `hit` gives a `seed` index and a `word` of action indices in execution order.
- `separated` proves that every reachable value stays at least `bounds[i]`
  from `points[i]`. The target comes first. The bound can be conservative.
- `limit` proves that the target never occurs and that the infimum
  distance is zero. In the example the excluded `points` are 1/4 and
  3/4. Repeating `cycle` [1,0] divides the error by nine each time.
  Apply `suffix` after the repetitions. A second form gives a `divisor`
  coprime to all reachable denominators. It excludes the target or
  its predecessors in an interval covered by contracting images.
- `unknown` makes no claim. The default `budget` allows 4,096 distinct
  backward points. Some searches can keep growing without bound.

Pass the completed result as `proof` with the original inputs to check
it without searching. For example, the following returns `{"valid":true}`.

```sh
nietslov exclusion '{"seeds":[0],"updates":[["1/3",0],["1/3","2/3"]],"target":"1/4","proof":{"status":"limit","points":["1/4","3/4"],"cycle":[1,0],"suffix":[]}}'
```

Rust callers prepare `exclusion::System::new(&seeds, &updates)` once
and reuse `discover(&target, budget)` and `verify(&target, &proof)`.
`Ok(None)` means unknown. Python exposes `nietslov.exclusion` with the
CLI argument names. See [the experiment](../experiments/README.md#when-can-an-event-be-excluded-forever).

## Inferring states and interactions

```sh
nietslov induce '{"readings":["A","B","A","C"],"queries":[[3,2,1]]}'
```

Supply one nonempty sequence of reading labels. Only equality and order
matter. The engine infers a state for each position and an action for
each gap. A state emits one reading. The same state and action always
give the same next state. No action names, state count, arithmetic or
candidate machines are required.

Here `forks` is `[[0,2]]`. The two departures from A lead to different
readings. They must differ in state, action or both. Each row of `forks`
keeps the first departure to each distinct successor reading for one
repeated reading.

- `counts` lists each feasible pair of state and action counts and how
  many assignments realize it. Assignments related by renaming count
  once. The example has eight assignments across five size pairs.
- `frontier` gives one assignment per size pair where reducing one
  count requires increasing the other. Here three states need two
  actions. With four states, one action suffices. No pair is preferred.
- `models` answers each query `[states, actions, address]`. Addresses
  start at zero within a size pair. An unavailable address gives `null`.
  Counts and addresses are arbitrary-precision integers.

Pass a returned assignment as `model` with the original readings to check
it without searching. For example, the following attempt to merge both
departures fails at positions 0 and 2.

```sh
nietslov induce '{"readings":["A","B","A","C"],"model":{"states":[0,1,0,2],"actions":[0,0,0]}}'
```

A successful check returns the observed `[state, action, successor]`
rules. Unobserved transitions stay open. The count excludes unused
names and makes no assumptions about extending a model beyond the record.
Different assignments can fit every observation. Counts carry no
probability interpretation.

The search can grow exponentially. The default `budget` of 262,144
charges one unit per stored state position and new action-count node.
If the search cannot finish, `finished=false` returns the forks and
`extremes` only. These minimize states first and actions first respectively,
breaking ties by the other count. A single model suffices when they
coincide. Set `budget` to zero to compute just these results.

Rust callers use `induction::Space::discover(&readings, budget)`,
`counts()`, `frontier()` and `model(states, actions, &address)`.
`Ok(None)` means the index did not fit. The functions `induction::forks`,
`induction::extremes` and `Model::check` work independently of the index.
Python exposes `nietslov.induce` with the CLI argument names.
See [the controls](../experiments/README.md#which-states-and-interactions-do-the-readings-require).

## Discovering transfers

```sh
nietslov transfer '{"systems":[[[0],[0],[1]],[[0,0],[0,0],[0,1]],[[1],[0]]]}'
```

Give two or more complete deterministic tables. Each row lists one state's
successors under local actions numbered from zero. State numbers and columns
have no shared meaning. The search takes no start, target, outputs, probes
or proposed pairing.

Each link names two systems by index. For each side, run both words of
each test from the same raw state and compare the endpoints. The vector
of yes/no answers determines a value in `left_classes` or `right_classes`.
The arrays give that value in row order. Equal readings must always give
equal next readings under the same local action.

`forward[a]` is a shortest word on the right implementing left action
`a` from **every** matching start. An empty word leaves the reading
unchanged. Concatenation translates any finite sequence. Reachability of
measured values therefore carries forward and exclusion carries back.
`backward` describes the opposite translation. A missing direction is
`null`. Its `obstruction.action` requires a simultaneous effect outside
`obstruction.closed`, a set of vectors containing the identity and closed
under all destination actions. Each vector lists the images of classes
0, 1, … in order.

Here the first two tables share three values. Action 0 on the right
requires two applications of action 0 on the left. There is also a
two-value reading. No combination of endpoint comparisons can identify
the phase of the third table's cycle.

With `finished=true`, the result covers every pair, nonconstant stable
reading obtainable from endpoint comparisons, and alignment up to common
renaming. Different alignments can disagree. A fact about a particular
named state needs an interpretation consistent with the chosen alignment.
Durations, probabilities and differences hidden by a reading have no
guarantee. The search can grow exponentially or worse. The default budget
of 1,048,576 charges work on state pairs, tests, partitions, word effects,
alignments and certificates. With `finished=false`, returned certificates
still hold and missing links remain open.

Pass one returned `link` with the original `systems` to check it without
search. Replay checks readability, stability, each translation and any
obstruction. It returns `valid` and a conflict on failure. Malformed input
is an error. Replay does not check minimality or completeness of a list.
Rust exposes `transfer::discover(&systems, budget)` and
`Link::check(&systems)`. Python exposes
`nietslov.transfer(systems, budget=None, link=None)`.
See [the controls](../experiments/README.md#which-consequences-transfer).

## Auditing blind spots

```sh
nietslov blindspots '{"systems":[[[1],[0]],[[1],[2],[3],[0]]]}'
```

Give one or more complete deterministic tables in the same format as
`transfer`. The engine computes its finest state measurements again.
It then asks which different sequences of actions these measurements
identify, even if every coarser reading and all future actions are
available. A word means a sequence of local column indices, with `[]`
for doing nothing.

On both cycles above every state looks alike. Try doing nothing and
moving one step. The new states still look alike. Comparing the two
endpoints **from a common start** reveals that the words did different
things. On the four-cycle the difference between doing nothing and
moving twice survives this comparison too. No experiment substituting
a word from the two-cycle for the step can expose that difference.
Repeating any such word twice restores every two-cycle start.

The report contains `classes` in row order and `audits` for the systems
themselves, then for every ordered pair of distinct systems. Each audit
asks whether experiments in the `reference` can recover the raw effects
hidden by the `target` measurements.

- A probe's `collision` gives two target words whose final classes agree
  from every start and whose earlier probe results also agree. Its
  `start` and `endpoints` exhibit a raw disagreement. The probe's own
  `start` is in the reference. Replace each target letter a with
  `images[a]` and run the two translations from that reference start.
  Their endpoints differ. Each probe may use a different substitution.
- `verdict.recovered` is an executable machine on target letters. For
  each reachable row, `out` gives the target endpoints from all starts
  followed by one reference endpoint per probe. Replace the first block
  with its original classes. The resulting observations identify exactly
  one row. The machine is closed under every action, so this holds for
  all finite words. An empty probe list means no effect needed repair.
- `verdict.obstruction` gives a remaining collision. Every substitution
  by reference words, including empty words, makes the two words agree
  everywhere in the reference. No collection of those probes suffices.

The numbers in a row identify endpoints for replay. Only equality within
each coordinate matters. There is no shared naming or designated origin.
The audit assumes access to both endpoints from the same start. It cannot
recover differences erased before the tables were supplied. Its guarantee
covers action effects. Timing, cost and interpretations remain outside it.

The budget defaults to 1,048,576 units of work on measurements, rows,
paths and substitutions. Joint histories and assignments can grow
exponentially. With `finished=false`, only completed audits are returned.
Omitted cases remain undecided. To replay a single audit pass it as
`audit` with the original `systems`. The result is `valid` with a boolean
or `null` on insufficient budget. Invalid input structure is an error.

Rust exposes `transfer::audit(&systems, budget)` and
`Audit::check(&systems, budget)`. Python exposes
`nietslov.blindspots(systems, budget=None, audit=None)`.
See [the experiment](../experiments/README.md#what-do-the-measurements-hide).

## Which distinctions are necessary?

```sh
nietslov necessity '{"system":[[1],[2],[3],[0]]}'
```

Give one complete action table. No observation, start, target or pair to
protect is required. Two words have the same **effect** if they end
together from every starting state. A **record** assigns a value to each
effect. Its value and the next action must suffice to update it. This
allows a record that stays constant. It excludes hidden memory of the
path taken to reach an effect.

The result's `proof.words` lists a shortest word for each effect, starting
with `[]`. Follow `next[i][a]` to append action a to effect i. For every
unordered pair of distinct effects, `pairs` answers two separate questions.

- **Can later actions erase the difference?** `erase` indexes a shortest
  word in `words` that makes the two effects identical. Both sides receive
  the same continuation. A null value rules out every finite continuation.
- **Can a changing record ignore it?** `if_equal` assigns a class to each
  effect. It is the finest record identifying this pair. If it also
  identifies x and y, every record distinguishing x from y must
  distinguish the original pair. Otherwise this very record is a
  counterexample. To run it, start at class `if_equal[0]`. For any effect
  i in the current class, action a leads to class `if_equal[next[i][a]]`.
  The choice of i makes no difference.

`forces_constant` is true exactly when `if_equal` has one class. Then any
record that changes anywhere must distinguish the pair. The table alone
never demands that a record change. Each pair is tested separately.
Different optional distinctions may require different records.

In the example, forgetting the difference between zero and one step
forces every step to look alike. Forgetting the difference between zero
and two steps leaves the alternating record `[0,1,0,1]`. Neither difference
can be erased by walking further. In contrast, with `[[0],[0]]` one more
reset erases the difference between resetting and doing nothing. Any
changing record must still distinguish their initial effects.

Pass the returned `proof` and original `system` to check the entire result.
Replay checks the effect graph and word order. It independently composes
all transformations and connects every pair of common suffix images.
The connected components must agree exactly with the reported classes.

The work budget defaults to 1,048,576. The number of effects m can grow
exponentially. Listing all conditional records takes O(m³) entries.
Discovery returns `finished=false` and `proof=null` on exhaustion. Replay
returns `valid` with a boolean or null if its separate budget runs out.
Malformed input is an error.

Rust exposes `transfer::necessity(&table, budget)` and
`Necessity::check(&table, budget)`. Python exposes
`nietslov.necessity(system, budget=None, proof=None)`.
See [the experiment](../experiments/README.md#which-distinctions-can-a-changing-record-ignore).

## Recovering trials from one history

```sh
nietslov renewal '{"readings":["A","B","A","B","A","B","A"]}'
nietslov renewal '{"readings":[0,2,0,1,0,1,0,2,0,1,0,2,0],"attempts":[1,1,0,1,0,0,1,1,0,0,1,0]}'
```

Give an ordered record ending **now**. Each state emits one exact reading.
The same attempt in the same state has the same successor. For an autonomous
process omit `attempts`. This assumes one fixed evolution step per gap.
For recorded attempts give one opaque nonnegative ID per gap. The engine
receives no state count, trial markers, return word or designated start.

The `access` result describes the evidence for repetition.

- `minimum` counts states in a smallest deterministic realization. `models`
  counts such fits on visited positions up to renaming. Unobserved transitions
  have no assigned destinations. `visits` gives positions sharing the final
  state in **every** smallest fit. This is a hypothesis about the present.
- `trials` gives one representative span `[l,r]` per distinct word between
  consecutive visits. Read the attempts at indices `l..r` excluding `r`
  and their responses at `l+1..=r`. `order` is the recorded sequence of
  trial indices. `challenge` is a shortest unseen sequence of those indices.
  An empty trial list means no common earlier visit was established.
- `through` is the largest completed state count for which **every** fit
  up to that size supports **every** finite trial schedule from now, with
  identical readings on observed transitions. Hidden states may change.
  `obstruction.states` gives a first larger fit that loses this property.
  From its last state run the trial indices in `schedule`. On the final
  trial, `step` indexes the attempted gap in the input. `observed` points
  to the conflicting successor reading or is null for a missing transition.
  Missing evidence leaves the response open. Without trials both fields
  are null. A finite record alone gives no upper bound on the real state count.

When attempts and visits permit it, `learning.evidence` lists the actual
spans used by [the trial learner](#learning-from-repeatable-trials).
`learning.inference` is its answer. The engine checks a proposed machine
against every recorded prefix from each shared visit. A disagreement adds
the corresponding observed span and triggers a new fit. For the next
missing word or challenge, `learning.plan` lists trial indices that run
the probe and complete its return. A null plan means these trials cannot
supply that prefix. No attempt is assumed controllable or permitted.
Append actual outcomes to the history and call again. A new measurement
can revoke the previous identification.

In the first example, two states suffice. Every fit through six states
continues the alternation. Seven distinct states can leave the next step
open. In the second example the learner asks for `000`. The plan `[2,1]`
expands to `00` then `01`. The fourth step completes the return.

The default budget of 262144 covers search nodes and replay steps.
The autonomous fit charges one unit per reading. Learning has a separate
allowance of the same size for refit inputs and prefix checks. With
`finished=false`, an incomplete minimum returns `access=null`. Later
exhaustion retains completed layers only. An unfinished learning pass
gives `learning=null`. Search with multiple attempts can be exponential.

Rust exposes `renewal::discover(&readings, attempts, budget)` and Python
exposes `nietslov.renewal(readings, attempts=None, budget=None)`.
See [the experiment](../experiments/README.md#can-one-history-supply-its-own-trials).

## Learning from repeatable trials

```sh
nietslov interactions '{"trials":[{"word":[],"reading":1},{"word":[7],"reading":0},{"word":[7,7],"reading":1}]}'
```

Use this when observations include identifiable attempts from a common
reset. Give the sequence of opaque nonnegative attempt IDs as `word` and
the final reading as `reading`. The engine derives the vocabulary from
those words. In the example it finds a two-state toggle. The trial with
one attempt gives a zero reading. Its permission is still unknown.

An optional boolean `permission` records reliable evidence that the final
attempt was allowed or denied. Omit it on reset. A denial is an observed
outcome of an attempt. Never infer denial from a missing response.
If any explicit permission is supplied, required transitions also need
this evidence. Conflicting readings or permission reports for the same
word violate the deterministic reset assumption.

- `need_attempt` means there is no recorded token to investigate.
- `ask` gives a `word` to try from reset. The boolean `permission` here
  indicates whether to **measure** permission. Add the trial to the
  accumulated set and call again.
- `hypothesis` gives a smallest predictive `machine` consistent with the
  trials. Column j corresponds to the raw IDs in `actions[j]`.
  `permissions[state][j]` is the recorded permission for its representative
  trial, or null without a signal. Keep this table alongside the machine
  if permission matters. The machine alone predicts readings.

The raw `histories` reach the inferred states. The `suffixes` are common
continuations whose recorded responses distinguish the states. A
`challenge` is a shortest unobserved word using the known tokens.
It can expose a false merge. Agreement on a finite record cannot rule
out additional states, unknown tokens or future distinctions.

Rust exposes `interactions::discover(&trials)` and Python exposes
`nietslov.interactions(trials)`. See [the controls](../experiments/README.md#which-interactions-have-the-same-effect).

## Learning from histories

Supply a finite deterministic machine with its starting state, a complete
table `next[state][action]` and an observable label `out[state]`. Each word
starts afresh. No action order, implication, settled response or grouping
of the states is required as a separate input.

```sh
nietslov history '{"machine":{"start":0,"next":[[1,2],[1,3],[3,0],[3,1]],"out":[0,1,2,3]},"words":[[0,1,0,1]]}'
```

Here action 0 sets a bit and action 1 toggles another. The result has
`set_actions=[0]`. The word gives `ordered=[1,1]`, `closed=[0]` and
`output=1`. Replaying `[1,1,0]` preserves the output after **every**
subsequent word. The two toggles matter. The witness `[1,1]` versus
`[1]` produces different outputs.

- `classes` assigns each reachable state a number. States in the same class
  have equal outputs and matching successor classes for every action.
  Unreachable states have `null`.
- `set_actions` contains every action whose presence alone suffices.
  Each other action has a pair of witness words. Erasing that action
  from both leaves identical words, yet the original final outputs differ.
- In each record, `ordered` retains all other actions in order. `closed`
  lists the set actions that now make no further observable difference,
  including any already implied by the history. Replay `ordered` followed
  by `closed`. Intermediate outputs during the replay may differ.

Rust callers prepare `history::History::new(&machine)` once and reuse
`record(&word)`. Python callers use `nietslov.history(machine, words)`.
The result concerns the supplied transitions and observable labels.
[The experiment](../experiments/README.md#when-does-a-history-become-a-set)
gives the criterion and tests its limits.

## Counting possible answers

Use `sweep` when you can list what each candidate predicts for each
question. Each row is a candidate and each column a probe. Answers are
nonnegative integers. Put candidates with shared constraints in one table.
Multiple tables describe independent choices. Each probe must report a
separate answer for each table.

```sh
nietslov agent --jsonl <<'JSONL'
{"operation":"sweep","factors":[[[0,0],[0,1],[1,1]],[[1,0],[0,0]]]}
{"operation":"sweep","model":"current","observations":[[0,[0,1]]]}
{"operation":"sweep","model":"current","observations":[[1,[1,0]]]}
JSONL
```

The six initial combinations predict four different responses to column
zero. Seeing `[0,1]` leaves two combinations. Column one then distinguishes
them. The final `resolved` rows are `[[0,1],[1,0]]`. An impossible batch
leaves the previous model intact. Outside a session, send the tables and
all observations together.

`remaining` counts compatible row combinations including repeated rows.
`behaviors` counts distinct predictions. Let b be the number of remaining
combinations giving a particular answer. The default `objective="worst"`
minimizes the largest b. With `objective="mean"` every row combination has
equal weight, so the expected remaining count is `sum_squares / remaining`,
where `sum_squares` sums b² over answers. Both scores factor across
independent tables. The solver multiplies the local results using arbitrary
precision. Once a table has only one distinct response left, its
multiplicity scales the selected scores once. Only unresolved tables
participate in comparing probes. Ties go to the
lowest column. The scores optimize one step.

Pass `column` to score just one probe. An `ask` splits the population.
`unresolved` means the restricted choice cannot separate the remaining
behaviors. `complete` means every answer is known within the supplied family.
Rust callers use `sweep::Sweep::new`, `observe`, `split`, `next_probe` and
`resolved`. Clones share the prepared tables. Python exposes `nietslov.sweep`.

### One successor per site

Use `successor_sweep` when each of 1–14 sites has one unknown successor
and a probe returns all sites reachable from its seed, including the seed.
Count each distinct reachability behavior once. The general `closure`
operation admits additional joint rules and can require further probes.

```sh
nietslov successor_sweep '{"sites":14}'
nietslov successor_sweep '{"sites":4,"observations":[[[0],[0,2]]],"probes":[[1],[2,3]]}'
```

Send the full transcript on each call. The first call uses symmetry to
score every seed size. Later calls score singleton seeds, whose responses
determine every union. Give `probes` to choose another set of candidate
seeds. Ties use the lowest bit mask. At completion `resolved[i]` contains
the sites reachable from i. Several wirings can still agree on every answer.

Rust's `sweep::successor_sweep` takes bit masks with bit i for site i.
The CLI, agent and Python's `nietslov.successor_sweep` use lists of sites.
The search can take exponential time and space. The [five studies](../experiments/sweeps.md)
measure how many observations the choices save over complete runs.

## Learning from probes

Use `closure` when activating a set of sites returns its least settled
superset. This assumes a deterministic closure operator. The response
contains the seed, grows monotonically with it and stays unchanged when
probed again. Each observation is a pair `[seed,response]` of site lists.
If you only know that X is settled, send `[X,X]`.

```sh
nietslov closure '{"sites":4,"observations":[[[0],[0,2,3]],[[1],[1,2,3]]],"queries":[[0,1],[2,3],[2]]}'
```

Neither two-site query has appeared. Any settled set containing 0 or 1
must include both 2 and 3. So `[0,1]` is excluded. The intersection
`[2,3]` is forced to be settled. Whether `[2]` settles alone remains
undetermined. Each answer includes the smallest and largest possible
response across all compatible closure operators. Equal bounds determine
the response exactly.

For `probe.status="ask"`, activate the returned seed and add its response.
In `agent --jsonl` use `"model":"current"` in place of `sites` for the
next batch. A failed batch leaves the previous model intact. A seed of
`[]` is a real probe. `complete` means every response is determined.
`exhausted` means the search ran out of nodes. Raise `budget` to retry
the search from the start. The default is 4,096 nodes per call.
Search and the total number of probes can be exponential.

Rust callers use `closure::Explorer::new(sites)`, `observe(seed, response)`,
`bounds(seed)` and `next_probe(budget)`. There are 1 to 64 sites and
bit i of a `u64` represents site i. See the [experiment](../experiments/exploration.rs)
for the loop. Python's `nietslov.closure` takes the same arrays as the CLI.

## Retaining work

```sh
nietslov agent --jsonl <<'EOF'
{"operation":"decode","observations":[[2,1,0]]}
{"operation":"decode","model":"current","observations":[[0,1,1]]}
{"operation":"decode","model":"current","live":[3,5]}
EOF
```

The last result contains `"values":["3","5","7/2"]`. A session retains
one decoder, one closure explorer, one sweep and one graph. The last successful `decode` supplies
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

`grid::Graph::project` counts completions under partial assignments and
returns attained endpoints of a signed integer linear observation. The
`access` equivalent works with an explicit or prepared graph. The following
two requests can share one `nietslov agent --jsonl` session.

```jsonl
{"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]}
{"operation":"access","graph":"current","queries":[{"project":{"fixed":[2,null],"weights":[2,-1]}},{"project":{"fixed":[3,null],"weights":[0,1]}},{"point":[2,5]}]}
```

The first projection fixes x₀ = 2 and leaves x₁ free. Two points remain.
The minimum of 2x₀ − x₁ is −1 at (2, 5) and the maximum is 0 at (2, 4).
Fixing x₀ = 3 gives count zero and two null endpoints. Each nonempty
endpoint has a `value` and a `point` in the original coordinates. Equal
endpoints prove constancy over that restricted graph. Both arrays have one
entry per coordinate. A restriction is a nonnegative integer or `null`.
All-zero weights give a count and a witness. Each projection visits the
decision nodes once and follows two paths, accounting for skipped bits.
It leaves the graph and its global addresses unchanged.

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

The installed `list` catalog gives each study's `requires`. Native studies
run in-process. Those marked Lean also invoke the pinned checker and export
their certificates and proofs when given an output directory.

`revision.txt` in each evidence directory records the same source revision
as `describe.revision`. Pin that revision to reproduce the checker. A
`-dirty` suffix means local changes were present. Builds without source
metadata report `unknown`. Save the exact build in either case. Certificates
keep their existing schema. An older checker may reject newer evidence.

For the archived research, install the
[research package](guide.md#reproduce-an-experiment). The native CLI
looks for the Python interpreter next to it, then `python3` on PATH.
Set `NIETSLOV_PYTHON` to the research environment's interpreter to select
it explicitly. Before starting an archived study the runner checks
the installed Rust binding against the CLI version and revision. A
mismatch, a legacy runner or an unknown revision stops the run before
it creates an evidence directory. Use matching builds from one revision.

### Further extremum certificates

`construct` uses the ordinary model grammar for all bounds. Inspect
`separation_example`, `sum_of_squares_example` and `polar_example` through
`nietslov describe construct`. The extremum gives an exact value and an
attaining assignment. Native replay reconstructs the reduction. Lean checks
the original bound and existence. A finite search for a point never proves
a global bound on its own.

* `separation` treats the scaled squared Vandermonde of four real variables
  with fixed sum and squared norm. The assignment can contain nested radicals.
* `sum_of_squares` certifies homogeneous quartics on diagonal ellipsoids
  when a rational trial point and an exact low-rank square decomposition agree.
* `tangent` also handles linear observations on two equal-length orthogonal
  vectors with a nonsingular rational polar factor.
* For affine problems with many inequalities an active basis can supply the
  same weighted identity as direct elimination. Strict inequalities and every
  other domain restriction still hold at the returned point.

### Determining a value from matching bounds

```sh
nietslov construct '{"problem":"Model real x,y; x+y=10; x>=5; y>=5; find x"}'
nietslov run matching-bounds --output matching
nietslov verify --verifier lean - < matching/certificate0.json
```

Here the equations alone leave x free. The first inequality gives x ≥ 5.
The sum and the second inequality give x ≤ 5. The assignment (5, 5)
satisfies the full model. The answer has kind `determined` and value 5.

After an unresolved projection, a polynomial observation with a non-strict
inequality can use the remaining search budget to prove both bounds.
Weighted identities, tangent, discriminant and sum-of-squares proofs can
participate. The two values must agree exactly and be attained. A missing
bound, unequal values or an infeasible witness leaves the request open.
The `bounds` composition plan has empty `steps`. Native replay reconstructs
both bounds from the original question. Lean proves equality and checks
an admissible assignment. Use `strategy: "direct"` to skip this fallback.

### Proving intermediate observations

```sh
nietslov construct '{"problem":"Model real x,y; x^2+4*y^2=25; x*y=6; x>0; find x^3+8*y^3"}'
nietslov run target-reductions --output reductions
nietslov verify --verifier lean - < reductions/certificate0.json
```

Here (3, 2) and (4, 3/2) are feasible. Their difference suggests x + 2y.
Its square is 49. Since xy = 6 and x > 0, the other factor is positive.
Only 7 survives, and the original cubic sum is 91.

After the existing methods leave a guarded polynomial target unresolved,
`goal::discover` can ask intermediate questions and use proved equalities
until no further progress is possible within the caller's work allowance.
It follows variables through equations and comparisons connected to the
target, even when a useful comparison mentions none of the requested
variables. Candidates include expressions from those comparisons, combinations
of linear or quadratic monomials suggested by exact feasible differences,
and simple pairs of target coordinates. It skips shifts and rescalings of
the same question. A constant nonzero product can transfer a sign between
its factors, including through newly proved equations. Every attempt
shares the original work budget. `strategy: "direct"` skips composition.

`reduction_search` reports sample and candidate counts and how many proposed
constants varied. A `counterexample` gives two feasible points and their
different target values. When present, `same_on` gives an expression that
cannot distinguish them. Disagreement rules out a constant target.
It can coexist with a proved minimum or maximum. A failed search for
disagreement establishes nothing.

A certificate with plan `reductions` lists intermediate questions in
`composition.reductions`. Each term is an exponent vector in declaration
order paired with a rational coefficient string. Each question includes
its value and either a projection identity or, when omitted, a requirement
to reproduce matching attained bounds. Replay works forward using only
earlier equalities. It derives signs from the model and checks the final
projection or weighted bound and rational witness against all rows. A sign alone can suffice,
in which case the list is omitted. Lean proves the answer under the original
hypotheses and checks the example. Neither verifier uses sampled points.

Guarded real `find` requests can use all 16 positions of the dense
coordinate mask. The bounded integer and rational-function paths keep
their own semantics. The search reserves half the remaining work for
proofs and uses an integer slice radius equal to the integer square root
of the sampling allowance. Candidate directions use all target axes.
Each successful direction leaves the queue permanently. The engine
stops on proof, disagreement for a fixed-value request, exhaustion or
a pass without a new fact.
The shared compiler and projection verifier still enforce their arithmetic
and encoding limits. Equation order can affect how much work remains.

For a guarded minimum or maximum left unresolved by the usual bounds,
a proof that the expression is constant, together with a feasible point,
proves either extremum. Both native and Lean replay the stronger equality.

```sh
nietslov construct '{"problem":"Model real x,y; x^2+y^2=25; x>=5; find y"}'
nietslov construct '{"problem":"Model real x,y,z; x*y>=3; x*y<=3; z>=-1; z<=2; minimum x^2*y^2+z"}'
nietslov run backward-questions --output backward
```

The first query asks for y. Proving x = 5 first forces y = 0. In the
second query the target varies. For a target T and a comparison G ≥ 0,
the engine can cancel a shared term and ask whether T − λG is constant.
Positive λ suggests a lower bound and negative λ an upper bound. Here
G = z + 1 and λ = 1. Proving xy = 3 gives T − G = 8. The engine verifies
the lower bound and checks attainment at (3, 1, −1). Replacing z ≥ −1
with z > −1 makes 8 unattainable and leaves this minimum open.

A weighted endpoint after reductions has no final `projection`. Its
`answer.weights` refer to the same bounds calculation after the proved
equalities have been added. Replay checks each equality before adding it.
Lean derives these steps locally from the original assumptions.

### Bounding an integer search with adjacent fractions

```sh
nietslov construct '{"problem":"Model natural u,v; v>1; u^2=1+15*v^2; maximum 5-2*v"}'
```

Here the first admissible pair is (31,8), giving −11. The `mediants`
identity applies to two nonnegative integer coordinates when a
normalized equation gives A U² − B V² = C with A,B positive integers,
0 < C² ≤ AB, and U,V positive integer powers of the respective
coordinates. To minimize, all nonconstant objective terms must have
nonnegative coefficients. For maximization they must be nonpositive.
Additional equations and filters are tested at each candidate.

The axes are checked separately. For U,V positive, U/V lies within
1/V² of √(B/A). Between adjacent fractions of determinant ±1, every
interior integer pair is a positive integer combination of the
endpoints. The mediant therefore has denominator s ≤ V. A distinct
fraction cut off from the root by that mediant would differ from it
by at least 1/(sV), which is impossible.

On the high side the distance to the root is strictly below 1/(2V²).
If the following mediant stayed on the same side its denominator would
be at most 2V, again impossible. Invert the fractions for the low
side. This permits one integer square root and whole continued
fraction steps. Each direction has at most one possible common scale,
recovered by an exact square test. Each power must lift exactly.

At fixed C the two nonnegative coordinates increase together. Search
stops when the next pair already bounds either coordinate of the best
feasible point, or when the mediant equals the root. Hitting a work
limit, the 16,384-step cap or the 1,024-bit direction limit before
closure gives no certificate from this reduction. Native replay
reconstructs the interval search. There is no Lean export.

### Proving an integer projection is complete

```sh
nietslov construct '{"problem":"Model natural x,y; (x^3-27)*(x^3-125)=0; y=x^2+2; maximum 3*y-x"}'
```

A short list of solutions to a subsystem suffices if its size reaches a
proved upper bound. The `complete_projection` identity records the rule,
the coordinate index, and one or two distinct positive values in
increasing order. In the example the expanded polynomial has two sign
changes, and both 3 and 5 are roots. Each fixes y uniquely. The maximum
of the original expression is 76.

The reduction first proves nonnegative integrality of all coordinates.
It searches for a coordinate x that determines every other coordinate
through relations of the form b y^q = f(x), with b and q positive and
f a polynomial with integer coefficients. Each lift uses every power
of x. The result must divide exactly by b and the quotient must be an
exact nonnegative qth power. More than one target term, products
mixing coordinates or extra target coordinates cannot serve as a
unique lift. The original equation remains a filter in every case.
For example, when x(x−3) = 0 and y = x² + x, both (0,0) and (3,12)
must be checked before certifying a maximum. An older certificate
accepting the first point alone fails native replay.

Four rules currently provide bounds on positive solutions.

* `sign_changes` counts changes of sign in a univariate polynomial in x,
  after collecting terms in degree order. Descartes' rule bounds the
  number of positive roots by this count. The current representation
  accepts one or two sign changes.
* `quartic` uses [Akhtari, Theorem 1.1](https://arxiv.org/abs/0903.1742)
  for a X⁴ − b Y² = 1 with a,b positive integers. There are at most two
  positive pairs. The bound is one for b = 1 and nonsquare a > 2. A
  right side of 2 also gives a bound of one for odd positive a,b.
  See [Togbé and Yuan, Lemmas 2.1–2.3](https://web.math.pmf.unizg.hr/glasnik/46.2/46%282%29-04.pdf).
  X and Y may themselves be positive integer powers of the coordinates.
* `diophantine_triple` uses [Dujella, Theorem 1](https://dujella.github.io/pdf/pdeb1.pdf).
  For integral k ≥ 2 at most one positive integer d makes all three
  of (k−1)d+1, (k+1)d+1 and 4kd+1 squares. The pairwise products
  of k−1, k+1, 4k plus one are k², (2k−1)² and (2k+1)². A repeated
  element would require consecutive positive squares. The solver
  recovers d = h x^p for a common positive integer h from the slopes.
  It obtains a candidate by inverting a square, without using the
  closed form of the extension.

* `square_sum` bounds a transformed coordinate t = h x^p with positive
  integers h,p. The engine reconstructs the scale and checks all
  coefficients. The equation must imply t(t+1)(2t+1)/6 = r² y^(2q)
  for a positive rational r and positive integer q. The left side is
  integral, so a rational square here is an integer square. By
  [Watson's square pyramid result](https://mathworld.wolfram.com/CannonballProblem.html)
  at most two positive t qualify. The certificate stores two distinct
  positive **t** values found by search. Replay checks both, then takes
  only exact preimages under h x^p. A missing preimage eliminates just
  that t. The search has to saturate the bound before that filtering.

The probe stops at the caller's work limit or 16,384 candidate indices.
A failed probe cannot establish absence or completeness. Native replay
checks the theorem hypotheses and each submitted root directly. It
also tests x = 0, and x = 1 to cover the possible zero second coordinate
in a quartic. It lifts the candidates, applies every equation and guard,
and recomputes the original objective on all surviving points. The
published bounds are trusted mathematical inputs. There is no Lean
export for these applications.

### Which coordinates can be positive?

```sh
nietslov construct '{"problem":"Model natural a,b,c; a*b+c^2=0; maximum 7*a*b+3*c"}'
```

For up to eight nonnegative integer coordinates the `support` identity
can bound a polynomial by its constant term. In this example a product
and a square are nonnegative, so both vanish. The reduction tests
which sets of positive coordinates are possible. Such a set determines
exactly which monomials vanish. A one-sided sum with a nonzero term
cannot equal zero. Strict, weak and nonzero guards also exclude
incompatible signs. Mixed signs alone cannot exclude a set.

When `fourth_powers` is true the proof also uses
[Fermat's descent, Theorem 3.1](https://kconrad.math.uconn.edu/ross2007/descent.pdf#page=5).
It excludes simultaneous positivity in U⁴ + V⁴ = W². After division by
a common factor the integer coefficients and all variable exponents
must themselves give the indicated powers. This result is a trusted
input to native replay.

For every remaining set, each nonconstant term that could improve
the claimed optimum must vanish. The solver tries the zero-one
representative for attainment and checks the original objective,
equations and guards at an actual point. Failure to find a point
leaves the claim open. This identity has no Lean export.

### Eliminating positive ratios

```sh
nietslov construct '{"problem":"Model positive r,s,t,a,b,c; 2*r*(c+b)=a; s*(c+a)=b; 3*c=(b+a)*t; minimum 6*r+3*s+t"}'
```

For positive coordinates the system can solve for each auxiliary in
`aᵢ tᵢ ∑ⱼ xⱼ = bᵢ xᵢ` with positive integer scales and a sum over distinct
neighbors. It collects repeated terms in a positively weighted objective
and allows an additive constant. The equations, summands and names need
no prescribed order. Each numerator and each auxiliary must occur in
exactly one definition, and the two sets must be disjoint.

Within each component, the directed adjacency matrix A must have
constant row and column sums d. The coefficients after elimination
must also agree. Three arguments can certify ∑ xᵢ/(Ax)ᵢ ≥ n/d.

* When d = 1 the product of the ratios is one, so AM–GM applies.
* Cauchy gives a lower bound of (∑ xᵢ)²/(xᵀAx). The solver checks
  whether the quadratic form (∑ xᵢ)² − (n/d)xᵀAx has nonpositive
  off-diagonal entries. Its symmetric matrix has zero row sums, so
  it is a sum of nonnegative multiples of (xᵢ − xⱼ)².
* For d = 2, the solver can instead recover a cyclic order. Each
  unordered neighbor pair must be exactly the following two vertices.
  The proof must visit every vertex once and close both initial edges.
  This step uses [Ando, Theorem 1.1](https://www.math.s.chiba-u.ac.jp/~ando/Shapiro.pdf)
  for odd lengths 3–23 and even lengths 4–12. The inequality fails
  in general outside those ranges.

The solver sets the sources equal, reconstructs the auxiliaries, and
checks the entire original expression and all constraints. Native replay
repeats these checks and the bound derivation. The identity
`ratio_sum.shapiro` is true exactly when a component depends on the
published theorem. This checks its hypotheses and trusts the theorem.
There is no Lean export for these certificates.

### Certifying determinant extrema

```sh
nietslov describe construct
nietslov construct '{"problem":"Space a,b,c,d,e,f,g,h,j,k,l,m,n,o,p,q in 0..1; maximum det([[a,b,c,d],[e,f,g,h],[j,k,l,m],[n,o,p,q]])"}'
nietslov run determinant-bounds --output volume
```

This maximum is 3. An `extremum` answer with identity `determinant`
gives an actual matrix by variable name. The finite model must have
independent entries with a common binary or sign domain and no other
constraints. Small products that fit the default work allowance keep
the Cartesian search. Existing value-only certificates remain valid.

The engine borders a binary matrix B with ones after replacing its
entries by 1 − 2B. Row subtraction multiplies the absolute determinant
by 2 per original row. Conversely, row and column sign changes normalize
any sign matrix to this form. Swapping two rows gives either orientation.

For a sign matrix X of order n, every row inner product is n minus twice
a Hamming distance. An odd row length allows row signs to force even
distances. At even order, three pairwise distances have even sum and the
first nonzero product of a new row can be made positive. These constraints
preserve at least one ordering and choice of signs for every absolute
determinant. The search chooses a lexicographically maximal lower triangle,
ordering entries by magnitude and then sign. A transposition improving a
prefix rules it out. Future rows cannot have a larger prefix than the
current one.

Row subtraction makes every determinant a multiple of 2^(n−1).
Starting at Hadamard's bound, the search tries these multiples in
descending order. For a leading principal Gram block of determinant D
and adjugate A, appending inner products v gives the new determinant
nD − vᵀAv. Every further extension multiplies it by at most n.
Every remaining row has to pass that test against the same leading block,
so its list of possible prefixes can be shared by all descendants.

For a complete positive definite Gram matrix G, the determinant must be
a square. To establish realizability, search for n sign columns satisfying
Xᵀ adj(G) X = det(G) I. This implies XXᵀ = G. See
[Orrick's work on Gram enumeration](https://arxiv.org/abs/math/0401179)
for related methods. Native replay evaluates the submitted matrix in
its original order, checks its domain and runs a single exclusion search
above its absolute determinant. Search and replay both respect work and
table limits. The existing one-sided bound can survive an interrupted
search when enough work remains. Lean export is unavailable for this path.

### Quadratic bounds on affine faces

```sh
nietslov describe construct | jq '.convex_faces_example' | nietslov agent
nietslov run convex-faces --output faces
```

For real variables with affine equations and closed affine inequalities
gᵢ(x) ≥ 0, minimize a positive definite quadratic or maximize a negative
definite one. The example minimizes u² + v² subject to u + 2v ≥ 8 and
u ≤ 1. Its value is 53/4 at (1, 7/2).

The search starts with the equality constraints. If the stationary
point violates any inequality, it adds the most negative gᵢ as an
equality and solves the restricted problem. A `tangent` certificate
lists the selected inequalities in `weights` as pairs of zero-based
guard indices and nonnegative rational multipliers. The indices
include domain guards in declaration order. Replay solves only
the submitted section, checks all original constraints at the
witness and recomputes every multiplier.

Let f be the objective for a minimum or its negative for a maximum.
Write f(x) = xᵀHx + bᵀx + c. For the proposed witness z, stationarity
gives 2Hz + b as a linear combination of the equality normals and
the selected guard normals. At any feasible x the equality terms
cancel. Each selected gᵢ vanishes at z, so

    f(x) − f(z) = (x−z)ᵀH(x−z) + Σᵢ wᵢ gᵢ(x).

Exact elimination proves H positive definite. Nonnegative wᵢ make
this a global bound, and the witness attains it. Lean checks the
polynomial identity, signs and attainment.

The search follows one sequence of faces. Rescaling inequalities
can change that sequence. It does not backtrack. A singular system,
a wrong multiplier sign or insufficient work yields no proof by this
route. The solver charges for each restricted system and guard scan.
A structural check skips objectives with too few independent quadratic
directions for definiteness.

### Verifying rational tangent bounds in Lean

```sh
nietslov describe construct | jq '.tangent_arithmetic_example' | nietslov agent
nietslov run tangent-arithmetic --output tangent-proofs
```

For a tangent bound, `Certificate::lean_source` first proves the
polynomial identity without using the constraints. For rational
multipliers it takes a common denominator D. Lean checks
`1/d = (D/d) * (1/D)` for each divisor d, then normalizes the
polynomial with one shared inverse. Each equality constraint cancels
its own multiplier term. This preserves identical subexpressions
inside the squares. The final inequality follows from the sign of
each weight and nonnegativity of squares.

The theorem still requires the bound for every admissible assignment
and attainment at the submitted point. The proof limits are unchanged.

### Certifying quadratic extrema on linear subspaces

```sh
nietslov describe construct | jq '.quadratic_sections_example' | nietslov agent
nietslov run quadratic-sections --output sections
```

The example maximizes `(3*b*c)^2` subject to `a+b=0` and
`a^2+b^2+c^2=2`. Substitution gives `2*b^2+c^2=2`. The two nonnegative
summands have product at most one, attained when both equal one.
The optimum is 9/2.

For explicitly real variables, `goal::discover` can project a homogeneous
quadratic objective and a single quadratic normalization onto the kernel
of homogeneous linear equations. It searches for rational endpoints of
the resulting matrix pencil. In the free coordinates, write the objective
as xᵀAx and the normalization as xᵀBx = 1. For a minimum λ, native replay
checks A − λB is positive semidefinite by exact square completion. A
maximum reverses the sign. A zero pivot requires the entire remaining
row to vanish. A rational direction with positive B norm must attain
equality. Replay reconstructs every coordinate from the submitted free
coordinates and checks the full witness. It never needs the candidate
search or an assumption that all eigenvalues are rational.

For the maximum of a squared form with B positive definite, Cauchy's
inequality gives (xᵀAx)² ≤ xᵀAB⁻¹Ax. In this case the upper bound checks
λB − AB⁻¹A. With T = B⁻¹A, equality on a direction v gives T²v = λv.
For λ positive, choose w = ±Tv so vᵀBw ≥ 0. Then v + w/√λ is nonzero
and is an eigenvector of T with eigenvalue ±√λ. Normalizing this
vector attains λ in the **original** squared objective.

The `normalized_extremum` answer contains exact rational strings for
`value`, `direction` and `squared_norm` (the quadratic normalization
evaluated on the direction). Vectors use the original variable names.
Without `companion`, divide the direction by √squared_norm. With
`companion`, add `companion / sqrt(value)` to the direction first and
normalize the resulting vector using the original quadratic equation.
These certificates support native replay. Lean export is unavailable.

Long sums in explicit real equality models can be read as balanced sums
of smaller expressions within the existing polynomial expansion limits.
For affine equalities and a definite quadratic objective, the existing
tangent proof can apply directly, including its Lean export. Budget
exhaustion or a missing rational endpoint leaves the question open.

### Proving bounds from touching quadratic constraints

```sh
nietslov describe construct | jq '.quadratic_contacts_example' | nietslov agent
nietslov run quadratic-contacts --output contacts
```

The example asks for a disk containing three points. The radius is 5
and the center is the origin. All three constraints are tight. With
weights 3/8, 5/16 and 5/16 their sum gives
`t² − 25 ≥ x² + y²`. The requirement `t ≥ 0` removes the negative branch.

For a dense model, `goal::discover` can seek the least coordinate r
through an increasing affine minimum or a decreasing affine maximum.
It recognizes positive multiples of
`(r − aᵢ)² − ‖x − cᵢ‖² ≥ 0` from their coefficients. Here the squared
norm has positive diagonal weights. State the radius restrictions
explicitly. Squaring a distance comparison alone can admit another branch.

Within a common metric the engine tries affinely independent subsets
with at most one more contact than spatial dimensions. Write a trial
center as `c₀ + Σ uᵢ(cᵢ − c₀)` and let `t = r − a₀`. Subtracting the
first contact equation from the others gives

```text
G u = b + t h
Gᵢⱼ = ⟨cᵢ − c₀, cⱼ − c₀⟩
hᵢ = aᵢ − a₀
2 bᵢ = Gᵢᵢ − hᵢ²
```

Factor G once for both right sides. Substitute the resulting affine
coordinates into `uᵀG u = t²`. Rational roots with positive barycentric
weights give candidates. Search charges the subset, linear algebra and
feasibility checks to the work budget. An irrational contact or exhausted
search can leave the question open.

An extremum with `identity: "contacts"` carries the original assignment
and positive multipliers indexed by the model's normalized guard order,
including domain declarations. Native replay skips the subset search.
It checks all constraints at the point (R, X) and verifies that the
selected inequalities vanish there. Their weighted polynomial sum must be

```text
(r − R)(r + R + b) − Σ dⱼ(xⱼ − Xⱼ)²,    dⱼ ≥ 0.
```

The guard sum is nonnegative on every feasible point. A proven lower
bound H on r therefore suffices if `H = R` or `H + R + b > 0`. In the
latter case the second factor is positive, forcing `r ≥ R`. The Lean
export proves the bound over an ordered field and checks an exact rational
assignment against the original model. The packaged experiment uses the
pinned Lean toolchain. Discovery and native replay run without Lean.

### Proving affine bounds by duality

```sh
nietslov describe construct | jq '.affine_duality_example' | nietslov agent
nietslov run affine-duality --output moments
```

The example minimizes a second moment at mean 9/2 on the sites 0 to 11.
Equal mass at 4 and 5 gives 41/2. Every integer site satisfies
`i² ≥ 9i − 20`, so the same number is a lower bound.

For an affine `Model` outside the dense reader, use the same
`goal::discover_with_resources` API with a `minimum`, `maximum` or `find`
query. The factored graph accepts real, positive and nonnegative
coordinates, shared expressions, addition, subtraction and multiplication
by integer literals. The affine search supports equalities and ordered
comparisons. It splits each free real into a difference of two nonnegative
coordinates. Subtract the right expression from the left, add a nonnegative
slack for ≤ or subtract one for ≥, move the constant to the right, and
negate rows with negative right sides. This gives `Ax = b, x ≥ 0`.
Strict constraints are relaxed only for bounding.

An exact two-phase simplex searches for a feasible point and a bound.
For objective `c·x + d`, let `s` be 1 for a maximum or −1 for a minimum.
An extremum with `identity: "linear"` carries a rational example and sparse
`weights` in increasing, zero-based source row order. Native replay
reconstructs the normalized rows and checks
`Aᵀw ≥ s c` and `b·w = s (value − d)` directly. Multiplying the first
inequality by the nonnegative coordinates proves the required bound.
Substitution into the original graph checks attainment including every
strict constraint. This check is independent of the simplex pivots.

For `find`, the engine reuses the feasible basis to optimize the opposite
direction. A `determined` certificate requires matching bounds and a legal
example. Native replay recomputes both bounds. Neither path exports Lean.
An unattained boundary point, unsupported expression or exhausted budget
can leave a goal open even if a different witness exists.

The work allowance covers row construction, matrix cells, scans, pivot
updates, substitution and dual checks. The table allowance covers retained
rational cells in the normalized system and, during optimization, the
dictionary. Variable-length integer payloads and temporary storage are
outside this figure. Replaying a linear extremum needs only the system.

### Certifying inverse-power energy on a sphere

```sh
nietslov describe construct | jq '.energy_example' | nietslov agent
nietslov run spherical-energy --output energies
```

The graph must recover a common positive squared radius R, an aligned
coordinate system in dimension d, and every unordered pair exactly once.
Each nonnegative auxiliary t satisfies `t^s * squared_distance = K` for
a common K > 0 and s equal to one or two. The objective must sum powers
of these variables exactly once with the same effective inverse-distance
exponent k. Coincidence is impossible. After factoring out
`(K/R)^(k/2)`, a pair at normalized inner product u costs
`f(u) = (2−2u)^(−k/2)`.

**Attainment.** Each diagonal block of size m has ones on its diagonal
and off-diagonal entries −1/(m−1). Its eigenvalues are zero once and
m/(m−1) with multiplicity m−1. Orthogonal blocks have zero cross entries.
These data prove realizability whenever the sum of ranks is at most d.

- For n ≤ d+1, the mean inner product is at least −1/(n−1) by the squared
  norm of the sum. Convexity and monotonicity prove one block optimal.
- For n = 2d, interpolate f at −1 and match its value and derivative at
  zero. The quadratic lies below f since the remainder has the sign of
  `f'''(ξ)(u+1)u²`. Its linear and quadratic coefficients are positive.
  The sum of all Gram entries is nonnegative and their squared sum is at
  least n²/d by Cauchy–Schwarz on the eigenvalues. The d blocks of size
  two attain both bounds and all interpolation equalities.

**Two blocks.** For n = d+2 and k = 1, try sizes p = floor(n/2) and
q = n−p. This choice needs a global proof. Every feasible Gram matrix
G has a zero-sum unit vector x in its kernel. For each pair set
`w = C+B(x_i+x_j)+A x_i x_j`. Choose A, B and C by matching w to f'
at the three proposed contact products, using the two-level vector x*
with p entries a = √(q/(np)) and q entries b = −√(p/(nq)). Verify A < 0
and C > 0. Put z = max(w,1/8)^(1/3). Minimizing f(u)−wu on [−1,1)
gives `h(w) = z+w(1/(2z²)−1)`. The kernel equation and
`1ᵀG1 ≥ 0` give the energy lower bound

`H(x) = Σ_{i<j} h(w_ij) − (nC+A)/2`.

The proposed blocks attain equality at x*. It suffices to show
`max(H(x),H(−x)) ≥ H(x*)` for every zero-sum unit x. No classification
of optimal configurations is assumed.

**Global coverage.** Sort x. The ordered cone is generated by the n−1
unit rays having a single step, since the nonnegative successive gaps
give their coefficients before normalization. Bisecting an edge at the
normalized sum of its rays covers the original cone by two cones. A cap
of chord radius r < √2 containing the generators contains each normalized
positive combination. Indeed, if y is the unit center and
`y·v_i ≥ c = 1−r²/2 > 0` for all generators, then for any nonzero
`v = Σ α_i v_i` with α_i ≥ 0, `y·v ≥ c Σ α_i ≥ c ‖v‖`.
Center each trial cap
at the normalized sum y of the current rays. Test both orientations.

Let g be the gradient at y, λ = y·g, and P its projection onto the
orthogonal complement of y and the all-ones vector. For δ = x−y of
length t ≤ r, `y·δ = −t²/2`. Write `D_i=B+A y_i`. The weight changes
are `D_i δ_j + D_j δ_i + A δ_i δ_j`. Their Euclidean norm over unordered
pairs is at most `t(√2 ‖D‖ + |A|r/√2)` by Cauchy–Schwarz and
`Σ_{i<j} δ_i²δ_j² ≤ t⁴/2`. Here `‖D‖²=A²+nB²`. The linear support
applied to the quadratic weight changes costs at most
`|A|(n−1)t²/2` because `|h'| ≤ 1`. The derivative h' is continuous
at w = 1/8. Below it h'' vanishes and above it
`|h''| = w^(−5/3)/3 ≤ 32/3`. Thus h' is 32/3-Lipschitz throughout.
Taylor's inequality gives

`H(x) ≥ H(y) − r‖Pg‖ − (r²/2) max(0, λ + |A|(n−1) + (32/3)(√2 ‖D‖ + |A|r/√2)²)`.

Accept only strict separation from the proposed energy.

**Equality caps.** At x*, g = B1+A x*. For an error δ of length t,
the block sums are s and −s since δ sums to zero.
Consequently `(a−b)s = x*·δ = −t²/2`.
Put `U=B+Aa`, `V=B+Ab` and `ρ=r²/(4(a−b)²)`, so s² ≤ ρt².
At contact h' equals 1/(p−1), 1/(q−1) or zero, respectively, on
within-block and cross pairs. For each block I,
`2 Σ_{i<j in I} δ_i δ_j = s²−‖δ_I‖²`. The first-order support
terms, including the quadratic part of the weight change, therefore
give a gain of at least

`(t²/2)|A|[q/(q−1)−ρ(1/(p−1)+1/(q−1))]`.

For a contact w₀ with endpoint derivatives D,E, bound |h''| by
`M = max(1/8,w₀−r√(D²+E²)−|A|r²/2)^(−5/3)/3`.
Call the three bounds L, N and X for the first block, second block and
cross pairs. Summing the squares of the linear changes within and across
blocks gives the coefficients

```text
P₁ = L U²(p−2) + X q V²
P₂ = N V²(q−2) + X p U²
S  = L U² + N V² − 2XUV
```

Indeed, for a block of size m, summing `(δ_i+δ_j)²` within it gives
`(m−2)‖δ_I‖²+s²`. The cross terms sum to
`qV²‖δ_first‖²+pU²‖δ_second‖²−2UVs²`.
Since both within-block slopes of f lie strictly below f'(0),
`(a−b)U = w_first−w_cross < 0` and
`(a−b)V = w_cross−w_second > 0`. Thus S ≥ 0 and the substitution
`s² ≤ ρt²` preserves an upper bound. Applying the triangle inequality
to the curvature-weighted linear and quadratic changes shows that
the total Taylor loss is at most
`(t²/2)(√(max(P₁,P₂)+Sρ) + |A|r√(max(L,N,X)/2))²`.
Halve r until the gain coefficient strictly exceeds this loss coefficient.
The resulting cap includes equality itself. Reversing the sorted signs
covers the opposite contact.

All bounds use directed dyadic intervals with 36 fractional bits and
integer roots. Ambiguous signs cannot close a region. Work charges
graph recovery, n² for witness preparation and n² per visited cone.
An incomplete cover yields no certificate. Native replay regenerates
the cover, the value and the whole Gram matrix from the original model.
Lean export is unavailable for this graph.

### Certifying bounds on the next moment

```sh
nietslov describe construct | jq '.moment_quadrature_example' | nietslov agent
nietslov run moment-quadrature --output quadrature
```

A real model can describe a probability measure by real sites xᵢ
in a common closed interval [a,b] and nonnegative masses wᵢ.
Specify the total mass one and all raw moments μⱼ = Σ wᵢ xᵢʲ
through degree d−1. Ask for the minimum or maximum of μ_d for
d ≥ 2. Use integral endpoints with a < b. A nonzero integer scale
on each moment sum allows rational data with integral equations.
The reader checks all pairings, powers, intervals and declarations.
The example maximizes the second moment at mean one on [−2,3]
and returns 7.

**Reading the answer.** A `quadrature` answer includes the exact
`value`, two polynomials `nodes` (F) and `numerator` (N) with rational
coefficients in ascending order, and `slots` giving pairs of site and
mass names. Assign the distinct real roots t of F in increasing order
to successive slots. Each has mass N(t)/F′(t). Set any remaining
sites to a with zero mass. For the example F(t) = t² − t − 6 and
N(t) = t, giving sites −2 and 3 with masses 2/5 and 3/5.

**The bound.** Write L for expectation on the supplied moments.
Choose a monic polynomial h from this table.

| Degree | Minimum | Maximum |
|---|---|---|
| Even | 1 | (t−a)(t−b) |
| Odd | t−a | t−b |

Put r = (d − deg h)/2. Discovery solves the r equations
L(tʲ h g) = 0 for 0 ≤ j < r for a monic polynomial g of degree r.
Only moments below degree d enter the linear system. The proposed
node polynomial is F = h g. The monic degree-d polynomial Fg = h g²
is nonnegative for a minimum and nonpositive for a maximum. Its
expectation vanishes for a measure supported on F. Since the lower
moments are fixed, this proves optimality once attainment is checked.

**Attainment.** Replay uses the submitted F directly. It checks the
degree, leading coefficient, required endpoint roots and available
slots. For n = deg F, require the recurrence

    μ_{j+n} = −Σ_{i=0}^{n−1} Fᵢ μ_{j+i}.

It must agree with every supplied moment from degree n onward.
Continue it through degree max(d, 2n−1), including the requested
value. Form Hᵢⱼ = μ_{i+j} and Kᵢⱼ = μ_{i+j+1} for i,j < n.
Exact symmetric elimination must prove H positive definite and
K − aH and bH − K positive semidefinite.

In the basis 1,t,…,tⁿ⁻¹ modulo F, let C multiply by t. The recurrence
gives HC = K, so C is self-adjoint in the H inner product with
spectrum in [a,b]. The constant vector is cyclic, hence all n roots
are distinct and real. Its squared projections onto the eigenspaces
give positive masses summing to μ₀ = 1. Their moments agree through
degree n−1 by construction and thereafter by the recurrence.
Lagrange interpolation gives their explicit values, with

    Nⱼ = Σ_{i=0}^{n−1−j} F_{i+j+1} μᵢ.

Insufficient slots, a singular discovery system, failed positivity
or exhausted work give no conclusion from this method. The proof
uses native verification. Lean export is unavailable for this identity.

### Certifying a least-squares matrix fit

```sh
nietslov describe construct | jq '.rank_approximation_example' | nietslov agent
nietslov run rank-approximation --output fits
```

Ask for the minimum of the sum of squared residuals of AB against
a rectangular integer target T. A and B have independent, unrestricted
real entries, inner dimension k, and at least two rows of A and two
columns of B. The advertised rank-one example returns 25.

Each residual is a dot product minus a constant, in either orientation.
A zero target may be omitted. Within a corner cell the variables of a
row share an incidence list, as do the variables of a column. Follow
the pairings across that row and column to order the factors. Require
distinct coordinates, one occurrence of every cell, and every pairing
in every cell. These checks cover transposition, renaming and reordered
terms. An incomplete rectangle or an inconsistent pairing cannot prove
a bound.

For discovery, pivot on the residual column with greatest squared norm.
Project that direction out of every column and retain the coefficients.
Try the transposed problem if necessary. This rational search may miss
a best fit. The `rank_fit` identity carries the chosen orientation and
an assignment to the original variables. Replay checks the original
loss and a global bound independently of pivot selection.

Let G = TTᵀ. A competing product has column space of dimension at
most k. For the orthogonal projection Q onto that space, its squared
loss is at least tr(G) − tr(QG). If λ ≥ 0 and R and R + λI − G
are positive semidefinite, then

    tr(QG) ≤ tr(QR) + λ tr(Q) ≤ tr(R) + kλ.

For a submitted fit Z = AB, a zero loss is already optimal. Otherwise
require the columns of A to be nonzero and mutually orthogonal. Set
D = AᵀA and H = BBᵀ. A trial λ uses each diagonal entry minus
the sum of absolute off-diagonal entries in the same row of HD,
taking the minimum of these row differences. Exact symmetric
elimination checks H − λD⁻¹ and R + λI − G, where

    R = A(H − λD⁻¹)Aᵀ = ZZᵀ − λAD⁻¹Aᵀ.

The first check proves R positive semidefinite. Since AD⁻¹Aᵀ has
trace k, the resulting lower bound is tr(G) − tr(ZZᵀ). The submitted
loss must equal this bound. A negative trial, failed matrix check
or work stop gives no conclusion from this orientation. Native
verification is available. Lean export is unavailable for this identity.

### Certifying symmetric cubic extrema

```sh
nietslov describe construct | jq '.cubic_moments_example' | nietslov agent
nietslov run cubic-moments --output cubics
```

The factored reader groups signed products by their sorted triples of
variables. Multiplicities and integer coefficients must agree across
the entire polynomial. The two reductions below infer the coordinates
from a real model. The example uses four centered variables with sum
of squares 12 and returns 576.

**Centered spectra.** The `centered_trace` identity bounds the square
of a sum of cubes under a zero sum and a prescribed positive integral
sum of squares s. It also applies to the square of the trace of the
cube of a real symmetric matrix A. In this case the two constraints
specify tr(A) and the squared Frobenius norm. The diagonal is read
from the linear row. The norm counts each off-diagonal variable twice.
In tr(A³) the terms containing the square of such a variable identify
its two endpoints. Replay requires the complete set of distinct edges,
each diagonal cube once, each incident product three times and each
triangle six times.

By orthogonal diagonalization, the eigenvalues have the prescribed
sum and sum of squares. Every feasible spectrum occurs on a diagonal
matrix. The centered sphere is compact and the gradients of the two
constraints are independent since s is positive. At each extremum
of the unsquared sum of cubes, every entry solves the same quadratic
3x² = a + bx. With multiplicities k and n−k the squared sum of cubes is

    s³ (n − 2k)² / (n k (n − k)).

This is greatest when k(n−k) is smallest, at k=1 or n−1. Multiplying
(n−1, −1, …, −1) by √(s/(n(n−1))) attains it. The two-dimensional
case has value zero.

**Square coordinates.** The `cubic_support` identity substitutes
zᵢ = xᵢ² and restores a final coordinate fixed at one. Up to a constant
offset, the result must be a symmetric homogeneous cubic. The reader
checks all three monomial orbits, with exponents (3), (2,1) and
(1,1,1). The coefficient of the pure cubes fixes the constant offset.

To check the sign on the nonnegative orthant, normalize the coordinate
sum to one. Choose a minimizer or maximizer with fewest positive
coordinates. Holding two of them at fixed sum leaves a symmetric
cubic affine in their product. If they differ, the product can move
in either direction. At an extremum the affine function must then be
constant, so moving one coordinate to zero contradicts minimal support.
Consequently all positive entries are equal. By homogeneity, for each
support size k it suffices to check k ones and the remaining zeros.
A bound requires the correct sign at every size and equality at some
size. Permuting one of those ones onto the fixed coordinate gives an
example, checked against the original expression.

Replay reconstructs the identities and their canonical examples
exactly. Incomplete orbits, insufficient work and failed attainment
give no conclusion from the reduction. Both identities currently
support native verification only.

### Certifying bounds on polynomial coefficients

```sh
nietslov describe construct | jq '.coefficient_bounds_example' | nietslov agent
nietslov run coefficient-bounds --output coefficients
```

Consider a vector polynomial P(t) with coefficient vectors c₀ through
cₙ. Prescribing its squared length F(t) gives 2n+1 equations. Each
coefficient fₛ of F is the sum of cᵢ·cⱼ over i+j=s. The objective
is the maximum squared length of one coefficient vector cₖ. Enter
the equations as real `Model` constraints with both copies of each
off-diagonal product. The example maximizes the squared length of
the linear coefficient and returns 36.

The factored reader needs no names or ordering conventions. An
endpoint row contains only squares. Its pairing with degree j has
j+1 terms per component. This recovers the positions up to reversal.
The engine checks every row, product multiplicity and target term
against the recovered convolution. It requires at least two real
components, the complete system, nonnegative integer right hand
sides and no additional restrictions.

For discovery, split the even part of F into a square scale and
factors a²+b²t² with positive integral a,b. The search first tries
the slope implied by a repeated factor. Otherwise it tests divisors
of the endpoint square roots under the work budget. The real and
imaginary parts of the product of a+ibt give a candidate. The
engine solves for a supporting form that vanishes on both lists
of coefficients. Missing factors, a failed inequality or exhausted
work yield no conclusion from this method.

A `hankel` identity carries an attaining example and rational
multipliers in `weights`, indexed by the original rows. Replay
substitutes the example into the original expression graph and
checks the bound independently of factor search. Write yₛ for the
multiplier of the equation at degree s. Form Hᵢⱼ = yᵢ₊ⱼ. For X
the Gram matrix of the coefficient vectors,

    Σ yₛ fₛ − ‖cₖ‖² = tr((H − eₖ eₖᵀ) X).

Exact symmetric elimination must prove H − eₖ eₖᵀ positive
semidefinite. The trace is then nonnegative. The weighted value
must equal the submitted value, and the example must attain it.
Rotated examples may therefore verify. This identity has native
verification only.

### Certifying bounds by Gram projections

```sh
nietslov describe construct | jq '.gram_projections_example' | nietslov agent
nietslov run gram-projections --output projections
```

Every answer includes a symmetric normalized Gram matrix G with
unit diagonal. The shared check is G² = (n/r)G, where n is the
number of points and r is a positive integer no larger than the
available dimension d. Its only possible eigenvalues are 0 and n/r.
The trace is n, so G is positive semidefinite of rank r. Entries
can be rational or signed square roots of positive rationals. For
exact products the engine groups radicals whose ratio is rational.
Multiplying each group by its first radical turns its sum into
integers after clearing the common denominator.

The engine recovers axes from complete coordinate matchings.
Coordinates of the same point must remain distinct after following
every matching. Native replay reconstructs the full bound and the
canonical witness. The existing separation, energy and volume
certificates keep their own checks. Lean export is unavailable for
these Gram bounds.

**Sum of squared distances.** Require the same positive integer
upper bound L on every pair's squared distance and exactly the
same terms in the objective. For n ≥ 3 the coordinates of each
point occur in a unique set of comparison rows. Order points by
their first declared coordinate. With centered Gram matrix C,
trace T and r = min(d, n−1), the sum of squared distances D over
unordered pairs is nT. Expanding D² and using zero row sums gives

    L nT ≥ Σ D² = n Σ Cᵢᵢ² + T² + 2 tr(C²) ≥ 2(1 + 1/r)T².

The last step uses Cauchy–Schwarz on the diagonal and on the
nonzero eigenvalues. The upper bound Ln²r/(2(r+1)) follows,
including T = 0. When r+1 divides n, repeat every vertex of a
regular simplex equally often. The centered Gram is LrG/(2(r+1)).
Distances squared are 0 or L.

**Sum of squared inner products.** Take n points with common
positive integer squared norm R in norm-equation order. Require
each diagonal once and every unordered pair twice. Cauchy–Schwarz
on the eigenvalues gives a minimum of (nR)²/r for r = min(d,n).
For n ≤ d take orthonormal directions. For n ≥ 2r build a matrix
of unit columns with orthogonal rows of squared norm n/r. Fill
each row with coordinate columns. A remaining fraction t uses two
columns with entries √(t/2) in this row and ±√(1−t/2) in the next.
Cross terms cancel, the next row has sufficient capacity and the
last row has integral capacity. For r < n < 2r use the complementary
projection of a construction with n−r rows. The Gram identity
checks equality in the bound.

**Square of a signed sum of inner products.** Each unordered edge
contributes one entire inner product with a consistent sign. For the
symmetric signed adjacency matrix A with m edges, let D be the
diagonal of A² as a diagonal matrix. Require positive degrees,
constant product h of the endpoint degrees on each edge,
A³ = λA for λ > 0, and (A²)ᵢⱼ = 0 on every edge.

Then D⁻¹ᐟ² A D⁻¹ᐟ² = A/√h has operator norm √(λ/h). Applied
to the coordinate columns weighted by D¹ᐟ², this bounds the absolute
signed sum by mR√(λ/h), since the degree sum is 2m. The candidate
G = D⁻¹ᐟ² (A² + √λ A) D⁻¹ᐟ² has entries ±√(λ/h) on edges.
The engine requires the projection identity at integral rank m/λ
before certifying the squared bound.

### Certifying volume bounds on a sphere

```sh
nietslov describe construct | jq '.gram_volumes_example' | nietslov agent
nietslov run gram-volumes --output volumes
```

The example maximizes the squared area of a triangle on the unit
circle. The result is 27/16. The same `gram_extremum` certificate
used for separation gives the value and the matrix of inner products
divided by the common squared radius R, in norm-equation order.

The engine recovers n points in d real coordinates from disjoint norm
equations with the same positive integer R. A maximum may have a positive
integer divisor. The factored reader budgets each matrix row separately
within the existing size and nesting limits. The engine requires a single
consistent assignment of coordinates to axes across all entries, including
any constraint on the sum. Extra restrictions invalidate this reduction.

**Gram determinant.** For n ≤ d, the matrix G must contain every
pairwise inner product. An optional equation specifies the squared
norm H of the sum of the points as a nonnegative integer. In an
orthonormal basis starting with the normalized all-ones vector,
the first diagonal entry is q = H/n. The remaining entries on the
diagonal sum to nR − q. Hadamard's inequality for positive semidefinite
matrices and the arithmetic-geometric mean inequality give

    det G ≤ q ((nR − q)/(n − 1))^(n − 1).

The matrix with diagonal R and constant off-diagonal
(H − nR)/(n(n − 1)) has eigenvalues q and (nR − q)/(n − 1)
with multiplicities one and n − 1. Both are nonnegative for
0 ≤ H ≤ n²R. It therefore exists in dimension d, satisfies the sum
equation and attains equality. With no sum equation, Hadamard gives
Rⁿ directly, attained by orthogonal vectors with H = nR.

**Squared edge determinant.** For n = d + 1, each row subtracts the
same vertex from a different vertex. Write E for the d by n matrix
of these differences acting on point indices. Its row space is the
orthogonal complement of ones. Since EEᵀ = I + 11ᵀ has determinant n,
det(EGEᵀ) equals n times the determinant of the compression of G to
that space. This compression is positive semidefinite with trace
nR − H/n ≤ nR. Its eigenvalues give the bound n(nR/d)ᵈ for the
squared determinant. The preceding constant-entry matrix with H = 0
has rank d and attains it. Division by (d!)² gives squared simplex volume.

Native replay recovers the axes, rebuilds the bound and attaining
matrix and checks both against the certificate. These bounds have
no Lean exporter.

### Certifying optimal separation on a sphere

```sh
nietslov describe construct
nietslov construct '{"problem":"Model real a,b,c,d,t; a^2+b^2=1; c^2+d^2=1; (a-c)^2+(b-d)^2>=t; maximum t"}'
nietslov run spherical-distances --output distances
```

The example puts two points on a unit circle. The largest possible squared
separation is 4. A `gram_extremum` answer contains the exact `value` and
the normalized matrix `gram` of inner products in norm-equation order.
For squared radius R and normalized inner product u, squared distance is
2R(1 − u). This representation determines the configuration up to an
orthogonal transformation. It also covers witnesses requiring radicals.

The model must have n disjoint groups of d real coordinates with the same
positive integer squared radius. Every pair must supply a sum of squared
differences bounding the same target from above. Terms can be reordered
and subtractions reversed. Edges to the first point label each axis.
Other edges must agree and use each coordinate exactly once. A missing
pair, an extra restriction or a mismatched axis invalidates this reduction.
The target can be positive, nonnegative or real and can have a zero
lower bound. Small dense models can fall back to the factored search
after an unsuccessful direct attempt.

For n ≤ d + 1 the squared norm of the sum of the unit vectors shows
that some inner product is at least −1/(n−1). The centered simplex
attains equality. For d + 1 < n ≤ 2d an affine dependence splits into
equal convex combinations on disjoint supports. Taking their inner
product shows that some pair has nonnegative inner product. Signed
coordinate vectors attain zero as the largest off-diagonal entry.

For n = d(d + 1) the search tries a fourth-degree bound. Write
s = 1/√(d + 2), F(u) = (u + 1)(u + s)²(u − s), and let Mₖ sum
the k-th powers of all ordered unit inner products, including the
diagonal. Mₖ is the squared norm of the sum of the k-fold tensor powers.
Cauchy–Schwarz against the identity gives M₂ ≥ n²/d. Contracting two
indices of the cubic tensor gives M₃ ≥ M₁/d. The sum of the three
pairings of four indices has squared norm 3d(d + 2) and inner product
3n with the fourth tensor sum, so M₄ ≥ 3n²/(d(d + 2)). Consequently

    Σ F(u) = M₄ + (1+s)(M₃ − s²M₁) + (s−s²)M₂ − s³n²
           ≥ 2(1+s)n²/(d(d+2)) = n F(1).

If every off-diagonal u were below s, all those terms would be
nonpositive. Equality would force every such u to be −1 or −s,
contradicting the affine-dependence argument. This is a special case
of [polynomial bounds on spheres](https://arxiv.org/abs/math/0607446).

To attain the bound, the engine searches for m = n/2 lines. It tries
symmetric sign matrices S with zero diagonal and first row positive
off the diagonal. It checks S² = (m−1)I + (m/d−2)√(d+2) S exactly.
Then H = I + sS satisfies H² = (m/d)H. Symmetry and trace m give a
positive semidefinite matrix of rank d. Taking both signs of each vector
gives the full Gram matrix with largest off-diagonal entry s. The answer
uses the positive root in strings such as `1/sqrt(5)`. Native replay
checks the recorded signs, the full matrix and the exact value without
enumerating alternatives. An exhausted search or missing construction
leaves the maximum open. These certificates have no Lean export.

### Composing exact searches and one-sided deductions

```sh
nietslov run composable-search --output search
nietslov describe construct
nietslov construct '{"problem":"Count 1/a+1/b+1/c+1/d=1 over positive integers"}'
nietslov construct '{"problem":"Space a,b,c,d,e,f,g,h,j in [-1,1]; minimum (a*b+c*d+e*f)^2+(g*h+j)^2","budget":128}' > open.json
jq '{certificate:.partial}' open.json | nietslov verify -
```

The Rust entry points are `goal::discover_with_resources`,
`Certificate::verify_with_resources` and `PartialBound::verify`. A partial
bound has schema `nietslov/bound/v1`. Its native replay checks the steps
against the original model and returns `scope: "bound"`. An unknown has
no answer and no completed certificate. The optional `partial` field
can hold a rigorous inequality without establishing attainment. The CLI
and agent accept the same JSON requests.

- For ordered natural coordinates with distinct differences, the engine
  tries windows of consecutive lags. The sum of t distinct positive
  integers is at least t(t+1)/2. At lag j the sum telescopes to j times
  the span less the distances of the first and last j points to their
  respective endpoints. The 2(j−1) nonzero omitted distances are distinct
  too. Replay checks the indicated window and all required comparisons.
- Parity propagates through the expression graph. An even power of an odd
  integer is at least one. Lower bounds add even when summands share axes.
- Hadamard's inequality bounds a determinant by the product of row norms.
  The alternative bordering places −1 in a new first row and column and
  replaces every old entry x by 2x−1. Subtraction of the first row from
  all others recovers 2A. Divide the resulting bound by 2 to the order of A.
- A fixed maximum gives a difference of two Cartesian counts. When the
  guards compare an injective positional encoding against a complete
  permutation group, at most one assignment per orbit survives. Replay
  checks closure and averages the fixed counts using the cycle counts.
  Other constraints can still exclude entire orbits.

### Attaining a polynomial bound

A `capacity` identity records the first equality of a partition. From the
nonnegative coordinates, recover two crossing partitions with one variable
in every intersection. Suppose n row sums equal s and column j sums to
dⱼs, with dⱼ positive integers summing to n. Check that the objective
selects one variable from every row and exactly dⱼ from column j.
Distinctness and the multinomial count establish that every selection
appears exactly once.

Replace column j by dⱼ copies divided by dⱼs. The resulting square array
has all margins one. The product of its row linear forms is stable since
each form has positive real part on the open right half-plane. Weighted
AM–GM gives capacity at least one, attained at the all-ones vector.
[Gurvits' coefficient inequality](https://arxiv.org/abs/0711.3496)
gives the product of ((k−1)/k)^(k−1) for k from n down to 2 as a lower
bound on the multilinear coefficient. Undoing the copies multiplies this
by sⁿ times the product of dⱼ^dⱼ/dⱼ!. The candidate xᵢⱼ = sdⱼ/n
must attain that bound under the original constraints.

A `spectral` identity records a block width. The verifier reshapes the
slots of squared norms into square blocks and expands their alternating
products AB−BA. It matches the target's bilinear squares, including signs,
cancellations and multiplicities, against a submultiset of these entries.
Extra squares in the dominating form are nonnegative.

For a shared squared norm R, a rational equality example can exist even
when a sparse pair requires irrational entries. In two blocks try the
symmetric corners `[[t,t],[t,-t]]` and `[[t,-t],[-t,-t]]`, with all other
entries zero and t² = R/8. The corners are perpendicular and traceless,
their total squared norm is 8t² and the squared norm of their commutator
is 32t⁴. Only an exact rational t is tried. The search substitutes each
candidate into the original problem, checking repeated coordinates,
all constraints and the actual objective. The bound proof stays the
same. Small dense problems can retry the factored representation when
a sum of squared bilinear forms was expanded away.

For two blocks with individual squared norms r and s the bound is 2rs.
For fixed A the linear operator B ↦ (AB−BA)ᵀ is skew-adjoint for the
Frobenius inner product. A nonzero top singular value thus has at least
two singular directions. With A = UΣVᵀ, write C = VᵀBV and D = UᵀBU.
Choose a maximizing direction with C₁₁−D₁₁ = 0. For every other pair
(i,j), (σᵢCᵢⱼ−σⱼDᵢⱼ)² ≤ r(Cᵢⱼ²+Dᵢⱼ²), since the two selected squared
singular values sum to at most r, including when i=j>1. Summing proves
the bound. See [Lu and Wenzel](https://lu.math.uci.edu/pdfs/publications/2016-2020/52.pdf).

For symmetric blocks of total squared norm R, the bound is R²/2.
Orthogonal mixing preserves the sum of squared alternating products and
diagonalizes the blocks' Gram matrix. Drop zero blocks and normalize the
rest to orthonormal directions with weights tᵢ summing to one after
dividing by R. Maximize the weighted pair sum F over that simplex.
Every positive coordinate has derivative 2F at a maximum. Diagonalize
the direction of largest weight t, with eigenvalues λ of squared norm one.
The sum of positive excesses of (λᵢ−λⱼ)² over one, i<j, is at most one.
Indeed, for e pairs above one, each connected component has at most e+1
vertices. Completing each component to a clique bounds its sum of squared
differences by its size times the sum of squares there. Summing gives
at most e+1. Subtract e. By orthonormality the other directions contribute
at most t times that excess in total, so 2F ≤ (1−t)+t. Rescale by R².
See [Lu's symmetric matrix inequality](https://lu.math.uci.edu/pdfs/publications/other-papers/0711.3510.pdf).

The search tries supports of single terms and pairs of terms. Both
identities require exact substitution into the original expression graph.
The native verifier checks the selected orientation or width without
repeating the choice search. These identities and partial bounds have
no Lean exporter.

### Quadratic extrema on a weighted simplex

```sh
nietslov construct '{"problem":"Model nonnegative x,y,z; x+y+z=1; maximum 4*x*y+x+3"}'
nietslov run simplex-bounds --output simplex
nietslov verify --verifier lean - < simplex/certificate0.json
```

The public `construct` operation and Rust `goal::discover` return an
`extremum` with identity `simplex_squares` when a stationary point on
an edge beats all vertices, satisfies every original restriction and
admits a global proof. The example gives 73/16 at (5/8, 3/8, 0).

One affine equation must normalize all the nonnegative coordinates
to a weighted sum of one with strictly positive weights. The objective
may contain quadratic, linear and constant terms. A weighted sum of
squares and a polynomial with nonnegative coefficients prove the gap
on the entire simplex. If that decomposition fails, other strategies
can still run within the remaining budget.

### Discovering what is fixed before naming a target

```sh
nietslov construct '{"problem":"Model real a,b,c; a+b+c=9; a>=3; b+c>=6; observables"}'
nietslov construct '{"problem":"Model real a,b,c; a+b+c=9; a>=3; b+c>=6; find a*(b+c)"}'
nietslov run observable-basis --output basis
nietslov verify --verifier lean - < basis/certificate0.json
```

The first request discovers a = 3 and b + c = 6. The second proves
a(b + c) = 18. Neither b nor c has an individual value. In Rust, use
`goal::discover` with the same text and inspect `Answer::Observables`.

* Each `basis` entry is a pair of a coefficient vector and an exact
  value, in `variables` order. Here they are `[["1","0","0"],"3"]`
  and `[["0","1","1"],"6"]`. All fixed linear combinations are
  linear combinations of these rows, including when the basis is empty.
* `free_columns` gives zero-based coordinate indices. Here it is `[2]`.
  `points` starts with a feasible assignment. Each subsequent assignment
  increases one free coordinate while keeping the other free coordinates
  unchanged. Here (3,6,0) and (3,5,1) show the remaining freedom.
  The original inequalities still restrict the allowed values.
* Use real variables with affine equations and strict or weak linear
  inequalities. An inconsistent model, an unsupported domain or a missing
  proof yields `unknown`. An empty basis on a feasible model is a result.

The `observables` plan proves containment by equality elimination and
certified zero upper bounds on nonnegative expressions. The independent
feasible displacements prove that no linear relation is missing. Native
replay reconstructs the basis and witnesses. Lean checks the equalities
and the witnesses against the original constraints.

For a polynomial `find` left open after matching bounds, the default search
can use the same elimination in the remaining budget. It substitutes the
dependent coordinates into the polynomial and requires an exact constant
with an admissible assignment. It never extrapolates from sample values.
The direct strategy skips this fallback.

### Graph measures

In a closed `goal.measure`, use one of the following domains with the
listed constraints. See `cut_example` under `describe manifest`.

| Domain | Conditions | Result |
| --- | --- | --- |
| `{"edge_sets":G}` | `"acyclic"` | All forests, including isolated vertices |
| `{"edge_sets":G}` | `{"degree":2}` and `"connected"` | Undirected spanning cycles, counted as edge sets |
| `{"edge_sets":G}` | `{"degree":2}` and `"acyclic"` | Spanning path families with prescribed external half-edges |
| `{"paths":G}` | `"simple"` and `{"endpoints":[a,b]}` | Simple paths between distinct sites |
| `{"colorings":{"graph":G,"colors":q}}` | `"proper"` | Labeled proper colorings |
| `{"orientations":G}` | `"acyclic"` | Acyclic orientations |
| `{"vertex_sets":G}` | `"probability":{"connected_sides":["west","east"]}` | Probability of a path between opposite sides under uniform site subsets |

Graphs are simple. Specify `{"vertices":n,"edges":[[i,j],...]}`
with one-based endpoints, or `{"grid":[rows,cols]}` with one-based
sites. A list of absolute coordinate differences `absolute_steps`
can replace unit grid adjacency. Explicit vertex lists use sites
`[1,i]`. The triangular lattice on triples summing to s is
`{"compositions":{"parts":3,"total":s},"adjacency":{"l1":2}}`.
For path families on a grid, `boundary` specifies a starting half-edge
`"clockwise_from":[[row,col],"side"]` and a nonempty binary pattern
`repeat` around the perimeter, visiting both half-edges at each corner.
Use north, east, south or west. Side events use the ordinary unit grid.
The probability field goes on the measure. No quotient applies here.

Each cut keeps only the component labels, equalities or paired ends
required by later vertices. The representation needs at most 21 lanes,
one more than the maximum edge span in the scan order. Proper colorings
use inclusion-exclusion on incident edges. Acyclic orientations use
Stanley's identity `(-1)^n P(-1)` for the chromatic polynomial P.
Finite-width arithmetic is modular with a strict bound on the final
integer derived from the domain. Larger counts use arbitrary precision.
For `{"tilings":{"box":[r,c],"tiles":[[1,1],[1,2]],"permutations":true}}`
the solver joins two half-board transfers on matching edge masks.
Undeclared predicates, width limits and resource stops yield no proof.
Native replay repeats the exact count. Lean export is unavailable.

### Character measures

Place the following objects under `goal.measure`. Inspect the complete
schema and `character_example` under `describe manifest`. Only closed
declarations are accepted.

* `multiplicity` takes `of` and an array `in_tensor` of complex Specht
  modules written as `{"specht":[...]}` with nonincreasing positive
  parts of the same total. Native replay recomputes the character
  inner product by Murnaghan–Nakayama. The compact bead diagram holds
  64 positions. Checked intermediate character overflow stops the proof.
* `dimension.invariants` takes a `tensor_power`, `free_lie` or nested
  `homogeneous_functions` object with `degree` and `of`. Start from
  `{"standard":{"sl":r}}` over the complex numbers. Use a single Lie
  or tensor power or up to two polynomial functors. Alternating the
  weights projects onto determinant powers. Lie weights use the
  multigraded Witt formula.
* Tensor powers also accept `{"irreducible":{"group":G,"dimension":D}}`
  for a finite simple Dynkin type such as `"B3"`. Dimension must
  identify a unique highest weight for the simply connected group.
  The Weyl dimension formula bounds that search. After enumerating
  its orbit, a remainder of at most the rank must be at weight zero.
  Every other orbit spans the ambient space and has zero barycenter.
  Larger unresolved remainders produce no proof. The two tensor
  halves are decomposed using the Weyl alternant and paired by duality.
* A domain `{"grassmannian":[r,n]}` accepts a list of independent
  `{"general_flag":partition}` conditions on complex r-planes in
  dimension n. Partitions fit in the rectangle with r rows and n−r
  columns. Require at least the full codimension. Littlewood–Richardson
  multiplication and complementary partitions give the intersection.
* For `{"words":{"alphabet":{"transpositions":n},"length":k}}`, specify
  one `{"product":{"cycles":[...]}}` with disjoint cycles on 1 through n.
  Omitted letters are fixed. The optional `"transitive"` constraint
  requires one orbit. Cut and join count ordered products equal to
  the particular target. Component subtraction keeps cycles labeled.
* On `{"permutations":n}`, `probability.all` accepts
  `longest_increasing_at_most` and `longest_decreasing_at_most`.
  Robinson–Schensted and the hook formula count both restrictions
  simultaneously under the uniform law.

All counts are exact. Resource exhaustion gives no certificate.
These routes support native replay only.

### Enumerative measures

These are closed `goal.measure` declarations. See
`enumeration_example` under `describe manifest`. The following
theorem-based methods are implemented over exact integers and
rationals. Native replay reconstructs the calculation. The mathematical
theorems are assumptions of the methods and have no Lean proof here.

* `domain.ideals.product` is a list of one to three nonnegative
  chain lengths. The optional constraint `"symmetric"` requires
  invariance under all coordinate permutations on equal axes.
  Counting uses MacMahon's box product and
  [Stembridge's theorem](https://www.sciencedirect.com/science/article/pii/S0001870885710237).
* `domain.cellular_maps` declares a positive number of `edges`,
  `genus` and `orientable:true`. Specify `constraints:["connected"]`
  and `quotient:["orientation_preserving"]`. Loops and parallel
  edges are allowed. The computation combines the
  [Carrell–Chapuy recurrence](https://arxiv.org/abs/1402.6300) with
  [cyclic quotients](https://www.mathnet.ru/PresentFiles/7556/nedela.pdf#page=37).
  A reversed edge produces a half-edge. Convolution over cyclic
  residues counts branch assignments satisfying Riemann–Hurwitz.
  Divisor inversion enforces surjectivity.
* `domain.curves` specifies `projective_space` of dimension at
  least two, `degree` and `genus:0`. Require `"irreducible"` with
  `general_points` or `general_linear_spaces` giving a `codimension`
  of at least two and a `count`. General complex incidences must
  give expected dimension zero. Genus-zero reconstruction uses the
  two splittings of the four-pointed line and the divisor equation.
  Equal conditions remain labeled throughout the recursion.
* `dimension.cohomology` with `field:"Q"` and
  `space.stable_curves` containing `genus:0` and at least three
  labeled `marked` points requests total Betti number of the compact
  space. The [stable tree decomposition](https://people.math.harvard.edu/~ctm/papers/home/text/papers/euler/euler.pdf)
  uses the Euler characteristic of each open stratum and the
  vanishing of odd cohomology.
* `coefficients.given.gromov_witten` specifies the dimension of
  `projective_space`, the degrees of the `hypersurfaces`, `genus:0`
  and `marks:0`. The intersection must be a smooth Calabi–Yau
  threefold. `coefficients.divisor_convolution.power` gives p in
  `N(d) = sum(k | d, k^p a(d/k))`. The result is a at the positive
  `coefficients.index`. The genus-zero mirror theorem supplies the
  Yukawa series. The change to flat coordinates is triangular, followed
  by Möbius inversion. The invariant alone makes no assertion about
  the number of embedded curves.

### Large uniform spherical families

For real vector families exceeding the coordinate model's width the
compiler can preserve the pair law directly. Inspect
`spherical_example` under `describe manifest`. Declare one family
with a common positive squared norm, one equation per vector, and a
complete unordered pair binder. Reversing the index inequality or the
arguments of a symmetric form preserves its meaning. An upper bound
on inner products and a lower bound on squared distances describe the
same restriction after normalization. Strict endpoints are preserved.

Supported objectives are minimum sums of reciprocal positive integer
powers of squared distances, maximum products of squared distances,
minimum maximum squared inner product and maximum frequency of a
specified inner product. The search generates finite reflection
orbits and signed incidence constructions. Unsuccessful search proves
nothing. The exact `gram_extremum` witness gives normalized inner
products in declared order. Entries can involve `sqrt(5)`.

For coherence, the trace inequality on the Gram matrix gives the lower
bound. For a distribution, a sign-certified zonal polynomial forces
discrete support and the vanishing moments determine multiplicities.
For potentials, the solver checks the [sharp configuration
theorem](https://arxiv.org/abs/math/0607446) or solves an exact
nonnegative system for a polynomial minorant. The latter factors
the gap into endpoint and double interior roots times a nonnegative
Bernstein polynomial. Its remaining zonal coefficients must be
nonnegative and carried by vanishing moments. The affine optimizer
and this search share the same rational phase-one dictionary.
The addition theorem and the sharp configuration theorem are
mathematical assumptions. Native verification regenerates the bound
and matrix. There is no Lean export for these proofs.

### Finite transfers

The `measure` goal can count a set by keeping only information needed to
extend a partial object. These declarations describe the entire object.
The native verifier rebuilds each transition from the bound input.

* `domain.permutations` orders labels 1 through n, for n up to 128
  (one bit per label). Each constraint binds three increasing positions
  with `forall`, for example `"s<t<u"`. Its `require` is an affine
  disequality in `p(s)`, `p(t)` and `p(u)`. Clearing denominators
  must leave signed 64-bit coefficients. Multiple constraints intersect.
  Deleting either endpoint of a label interval preserves validity.
  Intersect both projected graphs of possible prefixes and check
  every triple containing both omitted labels at the middle insertion.
  Any remaining path from empty to full satisfies every condition.
  Intervals share one graph when all equations are translation invariant.
* `domain.tilings` also accepts three integral box dimensions, a single
  unit-cross-section bar and `permutations: true`. For nonunit bars
  the median side must be the bar length. In a layer, transverse bars in
  orthogonal directions intersect. A blocked row excludes the crossing
  direction until the layer is clear. Group equal residual lengths,
  choose the horizontal rows with binomial multiplicities and accept only
  a clear final boundary.
* A `domain.product` of two identical
  `{"perfect_matchings":{"subsets":{"of":n,"size":2}}}` factors on
  1 through n admits `"noncrossing_each"` and optionally
  `"connected_union"` in `constraints`. Each factor is drawn on its
  own side of the line. A balanced bracket word records which exposed
  endpoints are linked. The connected case forbids any early loop.
  The current representation supports 1 through 62 sites and uses
  at most four choices per site with exact 128-bit multiplicities.

### Maximum selections

For a binary family with a sum objective and forbidden triples,
Nietslov can derive a bound on each translated subinterval. This
requires equality of the restrictions obtained by removing either
endpoint and shifting the labels. Adding a label increases the optimum
by at most one. Every improvement uses both endpoints. Prior optima
give minimum spans for every smaller number of chosen points. Search
enforces those spans and excludes each completion of a forbidden pair.
It checks the attaining assignment against every original row.

For a cyclic group use `goal.measure` with
`domain.vertex_sets.cayley`, a positive `cyclic` order, and
`differences` given by a list of residues or `"nonzero_squares"`.
The relation must be symmetric and loop-free. Request `maximum:"size"`
with `constraints:["clique"]` or `constraints:["independent"]`.
Translation fixes the first vertex. Unit multipliers must preserve the
complete difference set before they can identify second vertices. On
each remaining common neighborhood, independent color classes bound
every prefix of the branching order. Native replay reconstructs the
bound and checks attainment. See `cyclic_example` in the research build.

### Rectangular covering systems

Minimum binary selections admit a further reduction when their rows
give exactly the closed neighborhoods of a rectangular array along the
two axes and the two diagonals. The compiler checks all rows after
collecting signed terms, including the integer threshold. The objective
must be the sum of all variables. Only verified systems can exceed the
ordinary 256-axis frontier limit. Two boundary tokens per row and
column, with the corners counted once, must fit in a 128-bit set.

On an h by w array, k choices leave at least h−k empty rows and w−k
empty columns. If both counts are at least two, the outside rectangle of
empty lines has at least 2(h+w−2k)−4 intersections on its boundary.
Each chosen site reaches at most four through its diagonals. At equality
all selected rows and columns are distinct and every diagonal hit is
required. For each possible outside rectangle, each internal row can
use its two boundary tokens together by placing a point, or separately
by diagonal hits. The same holds for columns. Each outside line must
receive a point. Exact cover enumerates the remaining possibilities
and checks every interior site. Reflection about either axis preserves
the entire incidence system, so only one orientation is required.

A placement search can establish attainment. Failed moves never
establish impossibility. When needed, complete branching on an uncovered
site must finish before raising the bound. The original constraints and
objective are evaluated again on the final placement. Resource
exhaustion yields no certificate.

### Overlapping rectangular partitions

With the same finite alphabet in every cell, pairwise inequalities and
`count` can describe a full square of side n with one occurrence of
each symbol per row, column and rectangular block. The Latin rectangle
reader supports up to nine symbols. The two block side lengths must
multiply to n. To validate the decomposition, intersect closed
neighborhoods, recover the axes from singleton intersections, and
verify the complete partition product and every adjacency. Neither
cell labels nor alphabet order determine the geometry.

After transposition if needed, a block has r rows and c columns with
r ≥ c. In a band of r rows, each block partitions the alphabet among
its columns. The existing Latin rectangle matching recursion counts
the row arrangements. Normalize one partition by relabeling symbols.
Within its stabilizer, swapping symbols inside parts, swapping parts,
and permuting the other blocks preserve the number of completions.
Sum orbits with their exact sizes and restore the ordered columns.
For two or three bands, the last column sets are forced once the
preceding bands have been chosen. Native replay repeats the count.

### Normalized lattice volume

Request `{"volume":"normalized_lattice"}` on nonnegative real variables
with complete equal row and column sums. The two positive integral
margins may differ. The coefficient reader recovers two partitions of
the coordinates, with each pair meeting once, and checks their totals.
Equations may be reordered and rescaled. The coordinate order and
choice of matrix or indexed declaration are immaterial. Each side
has length 2 through 16, subject to polynomial, table and work limits.
Partial counts require a proved 128-bit bound. An unsupported width
or incomplete calculation yields no certificate.

The output assigns volume one to a unimodular simplex in the induced
affine lattice. The dimension is (h−1)(w−1). Divide both margins by
their common factor to obtain primitive margins w/g and h/g, where
g = gcd(h,w). The incidence matrix is totally unimodular. Ehrhart
reciprocity converts negative dilations into counts of positive tables.
Subtracting the all-ones matrix lowers the dilation by g. This supplies
the other half of the samples for a full finite difference of order
equal to the dimension. Finally restore the common scale to that power.

Each additional row is a product of prefix sums on the column totals,
restricted to the required total degree. An adjacent prefix operation
applied to equal coordinates has binomial multiplicities. Store one
entry per sorted tuple and update in descending rank. Complementary
totals join the two halves with the number of distinct permutations
of that tuple. Native verification recomputes the count and difference.
The geometric theorems are assumptions. There is no Lean export.

### Finite ideals in products of chains

In `goal.measure`, use `domain.ideals.product` with one to four
`"natural"` entries and a single constraint `{"size":n}` for an
unsigned byte n. An ideal contains every point coordinatewise below
each of its points. Coordinates are labelled. The empty ideal counts
once. This complements finite boxes with a symmetry constraint.

The second slice B has at most half the prescribed size. For each B,
the first slice contains B and every later slice lies inside it.
Count these two independent parts by excess above their lower bounds.
Apply the same cut to the first slice, where the first row contains the
union of two floors. The product of the three series gives the number
of completions at the required degree. Sorting the bounding lengths
of B saves repeated work. Only distinct permutations of lengths are
restored, so a tie never assumes that the shape itself is symmetric.
This uses the interior-slice idea of [Bal](https://arxiv.org/abs/2611.34737).
Native replay recomputes the slices. Insufficient work, table space
or integer width stops the count without a certificate.

### Partitions of simple edges

A measure with `domain.partitions` accepts a complete pair set
`{"subsets":{"of":6,"size":2}}` or a graph with `vertices` and
one-based `edges`. Specify one condition, either
`{"every_part":{"degree":1}}` (all vertices present in every matching)
or `{"every_part":{"clique":3}}` (each part is a triangle).
Vertices retain their labels and there is no ordering of the parts.
For families of three-element subsets, a
`{"codegree":{"order":2,"value":1}}` constraint says that every pair
appears exactly once. It compiles to the same triangle partition.

The part covering a fixed edge is unique. For triangles all the parts
at a vertex biject with ways to pair its neighbors along available edges.
Remove the resulting parts and recurse on the residual graph. Twin
vertices give equal continuations by transposition. Equal fingerprints
only select candidates for an exact isomorphism check. Only a complete
adjacency-preserving bijection permits reuse. The implementation uses
16-bit vertex sets and checked 128-bit counts. Native replay repeats
the decomposition, with no Lean export.

### Forbidden subsequences

For `domain.permutations` from zero through 63, a constraint of the
form `{"avoids":[8,1,6]}` excludes every subsequence whose entries
have the indicated relative order. The ranks are distinct integers
and need not be consecutive. All exclusions apply simultaneously.

Monotone exclusions constrain the two extremal dimensions of a
tableau. Other exclusions can be checked on each appended element.
For a rise followed by an inversion above the rise and then a new
maximum, reversal and order duality give equivalent counts. This
family has a smaller representation based on
[Conway, Guttmann and Zinn-Justin](https://arxiv.org/abs/1709.01248).

Maintain the chosen values in consecutive blocks below the largest
unchosen value. Track the earliest block ending a rise of each
required length. Appending a value improves only the first minimum
ending at or above its gap. The other minima move with their blocks.
If the value is above a completed rise, the gaps between that minimum
and this value become unavailable until all larger values are used.
Choosing there earlier would force the forbidden subsequence. These
intervals nest because the minimum can only decrease.

One link ends at each block. At an exposed gap the two sides of an
insertion can either join an adjacent block or leave a gap. A left
join removes the adjacent link. A right join moves the neighboring
openings to the threshold, because all these gaps must wait until
the intervening larger values are gone. At the high end a right join
discards the new maximum. Each completed sequence of joins determines
all gap lengths uniquely in reverse. Rank the balanced words by ballot
numbers and the ordered minima by binomial coefficients. Sum exact
multiplicities between consecutive layers. Unsupported widths,
overflow and resource stops return no certificate. Replay is native.

### Closed chains across a symmetric cut

For a degree-two connected edge set the graph itself can admit a
shorter interface than a sweep by edge span. The split requires an
involutive symmetry exchanging equal halves, each containing an
interior vertex, and at most sixteen terminals per half. It verifies
that symmetry on every edge. Each half fits in a 32-bit mask. The
crossing edges must split into independent components packable in
two groups of at most eight terminals per side. Retain the sweep for
other graphs and when the two sides of the separator together fit
in a single packed cut. To amortize a dense degree index, the planner
uses connected halves where every terminal touches the interior and
the mean crossing degree exceeds two. These criteria only select the
algorithm. Both algorithms count exactly the same spanning cycles.

The restriction of a spanning cycle to either half is a path cover.
An interior vertex has degree two. Each boundary vertex needs zero,
one or two crossing edges. A path between degree-one vertices matters
only through its endpoints. Count those pairings with multiplicity,
rejecting a cycle wholly within a half or the crossing edges. This
uses the path structure idea in [McKay](https://users.cecs.anu.edu.au/~bdm/papers/knights.pdf).

For each residual degree vector, join path ends alternately by fixed
paths and free links. Starting at the least terminal forces the first
path and avoids counting the reversed traversal twice. Store the
number of compatible completions for every link matching. On each
compatible crossing, contract the other half. A premature cycle
contributes zero. The remaining pairing indexes the table. The two
halves can exchange roles. A second simultaneous reflection is used
only if it also preserves every edge. Restore the exact orbit sizes.

Native verification repeats the calculation. The workers share the
work budget and retain separate tables charged against one memory
limit. There is no Lean export for the split.
