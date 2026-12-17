# API reference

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
that many states have finished. In-flight states can finish as the stack
unwinds. Enumeration and graph construction can require exponential space.

```sh
nietslov factor '{"rows":[[1,2],[3,6]],"queries":[[0,1]]}'
echo '{"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]}' | nietslov agent
```
