# Porting Nietslov to Rust

The reference is [b7bfe33](https://github.com/mikkokotila/nietslov/commit/b7bfe33646c97b009ab81f08837c12c80da109cc).
Before removing the previous solver, we ran all 18 experiments with the
Rust implementation. We compared the installed CLI runs outside the two
checkouts. All 18 result files matched byte for byte. Across the 428
generated files and 63 additional inputs and sources, 482 matched byte for
byte. Only the elapsed times in nine discovery reports changed.

The first run of `emergence` stopped when the external Z3 check of waiting
time returned inconclusive. An unchanged rerun completed and all 35 files
matched. The [earlier controls](parity.md) retain their counterexamples
and inconclusive findings. Matching evidence does not establish those claims.

To repeat, use the [comparison procedure](parity.md#repeat-the-comparison)
with the reference above in the archive command. Install Rust first. The
comparator checks the evidence set and the source digests as well as the
results. We also compared 1,712 generated calls to the 12 solver operations
and checked 250 matrices, 1,000 query vectors and 500 small polynomial domains
against independent elimination or direct enumeration.

## Can decisions outgrow the call stack?

Run `nietslov run depth`. For each bit width n the domain is zero through
2ⁿ − 2 inclusive. A constant positive test leaves exactly one excluded bit
pattern. The graph must count 2ⁿ − 1 points, invert four addresses including
the last, and reject the excluded point. The Rust traversal uses an explicit
stack. It passed at 64, 512, 1,024, 2,048 and 4,096 bits. The Python solver
raised `RecursionError` on the last three at the default recursion limit.

## What belongs in the repeated work?

Run `nietslov run reuse`. The control enumerates the 128 × 128 box directly
and counts 467 points with |3x − 2y| ≤ 5. The graph must agree on the count
and invert the same 32 addresses whether prepared once or rebuilt every
time. The experiment also reconstructs a 24 × 12 matrix over the rationals
and modulo 2⁶¹ − 1, checks all 1,024 ways of choosing one column per pair,
and rejects a contradictory component independent of 24 binary choices.

The implementation shares repeated subexpressions, computes denominators
and branch counts once, and evaluates integer intervals in reusable space.
A trace converts the endpoints back to exact fractions. Elimination skips
zero entries. The finite solver separates disconnected constraints before
search. The relation solver checks independent components for feasibility
before enumerating combinations. Explicitly requesting all solutions still
costs at least the size of the output.

We compared [the first Rust port](https://github.com/mikkokotila/nietslov/commit/33801241b001d1fa99cbc49cfc09934ed9d15ab0)
with the optimized implementation on an Apple M1 Max using Rust 1.100.0
in release mode. These are local medians over four runs of seven samples
per build, alternating which build ran first. Each sample is divided by
the reported repetition count. Timing is diagnostic and depends on load.

| Work per repetition | First Rust port | Optimized | Speedup |
| --- | ---: | ---: | ---: |
| 32 queries, rebuild for each | 46.478 ms | 7.788 ms | 5.97× |
| 32 queries, graph prepared once | 8.539 µs | 5.991 µs | 1.43× |
| Rational factorization | 1.717 ms | 1.265 ms | 1.36× |
| Modular factorization | 150.270 µs | 123.660 µs | 1.22× |
| All supports, ten independent pairs | 510.472 µs | 85.792 µs | 5.95× |

To compare the same workloads, run `cargo run --locked --release -- run reuse`
in both revisions. Use the raw `samples_ns` arrays. The additional correctness
controls run outside the timed regions.
