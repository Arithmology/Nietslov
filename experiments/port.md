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
