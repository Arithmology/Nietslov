# Nietslov numerical representations

How one count becomes a coordinate system that can be read both ways.

[README](../README.md) · [Documentation](README.md) · [Guide](guide.md) · [Reference](reference.md)

## A number you can use in reverse

**Research finding · 16 December 2026 · Milfoil**

A machine can answer “How many settings work?” by constructing a coordinate system in which **every address is a solution and every solution has exactly one address**. Its dimensions give the count. The forward map constructs a solution. The inverse locates it. This one-to-one correspondence is a constructive proof of the count.

The research question is whether a machine can discover such representations from the model and the operations its consumers need. I derived one mapping by hand. Given the search space, Milfoil found another that uses a different operation.

### The experiment

Milfoil’s resonance example has two adjustments, each with 1,000,001 positions. The grid contains 1,000,002,000,001 pairs. Milfoil already groups identical inputs into 2,000,001 model evaluations. The question here is which pairs reach a steady-state amplitude of at least 0.5 m.

| Input | Milfoil sweep | Exact mathematical count | Shape of the solution set |
|---|---:|---:|---:|
| [Original](../evidence/resonance.yaml) | 34,982,535 | 34,982,535 | 999,501 × 35 |
| [Boundary experiment](../evidence/variant.yaml) | 28,985,529 | 30,984,531 | 999,501 × 31 |

I changed the force to 12.5 µN and damping to 20 µN·s/m to put two entire diagonals exactly on the threshold. Treating the specified decimals as exact, the [steady-state oscillator equation](https://openstax.org/books/university-physics-volume-1/pages/15-6-forced-oscillations) reduces to

```
i, j      = increase and decrease in ticks of 1 µN/m, each from 0 to 1,000,000
d         = j − i
amplitude = 12.5 / √((500 − d)² + 20²) metres
pass      ⇔ (500 − d)² ≤ 225
          ⇔ 485 ≤ d ≤ 515
```

At differences 485 and 515 the floating-point calculation produced 0.4999999999988208 m. Both qualify at exactly 0.5 m. Their lengths are 999,516 and 999,486, accounting for the entire 1,999,002 difference. The [33-point boundary run](../evidence/boundary.receipt.json) retains both. Milfoil labels sweep results as numerical predictions. Exact grid coverage alone gives no guarantee about mathematical equality.

### The construction

Let M be the maximum tick, C the centre of the allowed difference band and w its half-width. Require integer parameters with 0 ≤ w ≤ min(C, M − C). Put H = M − C + 1. Here M = 1,000,000, C = 500, w = 15.

Each address has a row r from 0 through H − 1 and an offset s from −w through w. Map it to the controls as follows.

| Condition | Increase i | Decrease j |
|---|---:|---:|
| r + s < H | r | r + C + s |
| r + s ≥ H | r + s | r + C |

When a row would run past the grid, exchange the two coordinates before adding C to the second. The exchange moves the excess into the short rows on the opposite side. For example, the last address (999500, 15) gives (999515, 1000000), right on the missed boundary.

The inverse is (i, j − C − i) if i < H, and (j − C, i − j + C) otherwise. Every valid pair returns to one address. **The number of addresses is H × (2w + 1).** A uniform choice of address also samples the valid settings uniformly, without rejection. For a fixed increase, the valid decreases run from i + C − w through min(M, i + C + w), with an empty range if the lower end exceeds M.

Milfoil’s [exact interval checks](../evidence/margins.result.json) cover both bands, both excluded regions and the two ties. [Z3 checked](../evidence/bijection.result.json) 32 implications for both directions and both branches, with M, C and w symbolic. Removing the exchange produces an out-of-grid pair even at M = 3. As a separate cross-check, I exhaustively compared the map with direct enumeration for all 6,391 admissible parameter triples up to M = 40.

### Can a machine find the map?

I supplied the rectangular address space above and four ways to split it into pieces. For each piece Milfoil’s Z3 backend could choose any two integer affine expressions in r, s, C and M. I supplied no target coordinates. The constraints required different addresses to land on different valid pairs in four small grids with (M, C, w) equal to (2, 1, 1), (3, 1, 1), (3, 2, 1) and (4, 2, 2). The largest had 25 control pairs. The four contained just 36 addresses in total.

**The solver found a different construction.** Write the tentative pair as (x, y) = (r, r + C + s). If y ≤ M, keep it. Otherwise apply the following half-turn.

```
(x, y)  →  (2H − 1 − x, 2M + 1 − y)
```

The same half-turn takes a valid pair with x ≥ H back to its tentative position. Applying it twice restores the input. Reading r = x and s = y − x − C then recovers the address. For the last address the machine chose (999501, 999986). Both its answer and the first construction land exactly on the inclusive threshold.

The [search result](../evidence/discovery/reflect.result.json) supplies the coefficients. I substituted them into [32 symbolic checks](../evidence/discovery/reflection.result.json) covering the bounds and inverse in both directions. All were supported. Shifting the reflection by one tick produced an invalid setting. I also [checked 1,155,539 addresses](../evidence/discovery/audit.json) on all 6,391 admissible grids up to M = 40 against direct enumeration.

This is a constrained synthesis experiment. It recovered a usable numerical representation with an inverse from a few small instances. Its generality comes from the subsequent symbolic checks. The solver was given the reduction to an integer band, the rectangle dimensions and candidate branch conditions.

### Where the map breaks

[Two counterexamples](../evidence/discovery/clipping.result.json) show why the width restriction matters. At M = 4, C = 0 and w = 1, address (0, −1) would generate a negative control. At M = 4, C = 4 and w = 2, valid controls (2, 4) would have a negative row.

The same map works in pieces. Clip the desired difference range to [−M, M]. Split at zero, placing zero on the nonnegative side. Exchange the controls to turn the negative part positive. In each nonempty part with an even number of diagonals, separate the last diagonal. Each remaining range has an integer centre and an admissible width. A singleton has width zero. This uses at most four disjoint rectangles. Their sizes add, and a rectangle index becomes part of the address.

[Milfoil checked 15 conditions](../evidence/discovery/pieces.result.json) on the split and sign change. An independent exhaustive comparison matched all [8,365 cases](../evidence/discovery/composition.json) with 0 ≤ M ≤ 20 and integer limits −M − 2 ≤ L ≤ U ≤ M + 2. At M = 4, ranges [−1, 1] and [2, 6] recover 13 and 6 solutions respectively.

### What must survive a change of representation?

| Test | Replayed numerical result | What settles the exact question |
|---|---|---|
| [54 fair independent coin flips](../evidence/flips.receipt.json) | Probability of any head was 1.0 individually and 0.9999999999999999 in 18 triples. | The all-tails string has mass 2⁻⁵⁴ under either grouping. [Both exact checks](../evidence/flips-tests.result.json) reject certainty. |
| [Two independent two-edge paths](../evidence/diamond.receipt.json) | 5,000 of 10,001 settings met a 7/16 connectivity threshold. | 1 − (1 − p²)² ≥ 7/16 exactly when p ≥ 1/2. That gives 5,001 grid settings. [Sharing an edge](../evidence/diamond-tests.result.json) changes the value at 1/2 to 3/8 and invalidates the reduction. |
| [1,000 independent draws](../evidence/certainty.receipt.json) | 964 of 1,001 settings rounded to certainty. | (1 − p)¹⁰⁰⁰ vanishes only at p = 1. [The checks](../evidence/certainty-tests.result.json) establish the sign of the base on the grid. |

The principle also applies to an operator. For positive weights, let W = Σwᵢ and yᵢ = wᵢ(xᵢ − Σwⱼxⱼ/W). The sum of the outputs is identically zero in exact arithmetic. A representation storing only the weights has no independent denominator to corrupt. At weights (1, 2, 3), [Milfoil found a conservation failure](../evidence/center.result.json) when the denominator was allowed to be 5. This structured operator is an instance of [Kron reduction](https://arxiv.org/abs/1102.2950).

### What remains open

[Functional enumeration](https://www.cs.tufts.edu/comp/150FP/archive/jonas-duregard/feat.pdf), [integer set manipulation](https://libisl.sourceforge.io/) and [knowledge compilation](https://arxiv.org/abs/1106.1819) supply established ingredients. The proposed machine would take a relation and the required observations, search for a smaller representation, and accept a transformation only when it preserves those observations. If it cannot establish that correspondence, it must retain the unresolved part.

Here the count and direct access take a fixed number of integer operations once the representation is known. The full amplitude and phase surface is a different output. The model, the interpretation of inputs and the rules that establish equivalence still require trust. Automatic discovery of the reduction from the original equations and a general timing advantage remain open.

**Next test**

Give the machine unseen variations in force, damping, grid spacing and bounds, including unequal tick sizes. Require it to derive the representation or decline, preserve exact ties and invert every address. Compare total discovery, checking and query time against a direct analytical solver and a sweep.

### Reproduction record

The [six experiments and six initial solver plans](../evidence/index.json) use Milfoil 0.1.0.dev25+b599080.0550b4d with Python 3.13.2, corresponding to checkout [b599080](https://github.com/autonomio/Milfoil/commit/b5990805b0d85fe86ac059d523c9e0405aa5bd1f). Every experiment replayed byte-for-byte in that runtime. The 69 solver outcomes repeated identically with 62 supported claims and seven counterexamples to deliberately challenged claims. These cover the encoded propositions only. The reduction from the supplied model to those propositions is given above.

Run these from the evidence directory. Exact replay requires the matching runtime. In another version, rerun the source manifest and compare results.

```sh
milfoil profile variant.yaml
milfoil run variant.yaml > new-receipt.json
milfoil replay variant.receipt.json
milfoil agent < margins.json
milfoil agent < bijection.json
```

The [mapping search](../evidence/discovery/reflect.json) and [symbolic verification](../evidence/discovery/reflection.json) ran separately on Milfoil 0.1.0.dev25+636e454.8bdfb23 at [636e454](https://github.com/autonomio/Milfoil/commit/636e45435527f0026c4ad511f6e23a655b051450). Both repeated identically. The clipping and decomposition checks also repeated identically in this second runtime. The search asks for coefficients satisfying the constraints by using a fixed false target. Its counterexample is the desired assignment. Terms A and B refer to r + s < H and r + s ≥ H. Distinctness compares (M + 1)i + j for each pair of addresses on a grid.

The [exploratory search](../evidence/discovery/search.result.json) also tried a single formula, a split at positive offset and a split at the last row. The first yielded inconsistent constraints and two attempts timed out. [Adding sums over each coordinate](../evidence/discovery/moments.result.json) yielded inconsistent constraints for these three alternatives and timed out on the diagonal split. The successful diagonal search omitted these sums. Timeouts give no conclusion.

The separate Milfoil chat worker timed out on the original request and on retry. The findings here come from the installed experiment and solver commands, with the indicated independent checks.
