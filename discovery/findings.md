# Let the relation determine what to remember

**Milfoil research note · 16 December 2026**

Start with a relation, its domain and the questions the machine must answer. In these experiments the questions were membership, exact count and access to a solution by its number.

For a partial input **p**, let **C(p)** be the set of all remaining choices that finish it successfully. Merge two partial inputs exactly when they have the same C. If their sets differ, one completion must work for one and fail for the other. That completion is a concrete reason the machine has to preserve a distinction.

This rule gives the machine a way to discover its own states. We supplied a binary encoding, generic search rules and exact arithmetic. The machine discovered which distinctions matter. We gave it no geometry, solution count, example solutions or target number of states.

## What emerged from the resonance equation

The [input](resonance.json) was the same forced oscillator with two controls, the inclusive 0.5 m threshold and integer bounds. The source relation retains the square root and division. The experimental Python procedure checks signs before clearing them. It uses Milfoil to bound partial expressions. It shares identical remaining polynomials and merges branches with identical accepted completions.

* **One representation was a [165-node graph](main/0/graph.json).** Reading the most significant bits of the two controls alternately, the first 20 bits admit 1,048,576 prefixes. Just [four distinct cases remain](main/0/layers.json). The widest layer needs 11 cases. Four bits of changing state suffice for membership given the step number and compiled tables. This excludes the tables, counting data and input storage.
* **A second procedure [discovered the coordinate](projection/index.json) j − i.** It looked for translations that leave the polynomial unchanged. Milfoil found that changing both inputs together preserves it. Exact algebra recovered 485 ≤ j − i ≤ 515 and produced 31 indexed progressions. When the tick sizes changed to 2 and 3 µN/m the procedure recovered 3j − 2i. On a quartic it recovered two disjoint ranges. A perturbation destroyed the symmetry and the graph still worked.
* **Both give 30,984,531 valid settings.** The [numerical sweep](reference/sweep.receipt.json) replayed identically with 28,985,529 hits in 2,000,001 calls. The [exact audit](main/0/audit.json) accounts for all valid settings. Both threshold diagonals matter.

For every possible pair of states at each layer the machine found a [distinguishing completion](main/0/separators.json). Milfoil checked all 252 distinct full inputs used in the 534 comparisons against the original domain and exact threshold. This proves that a deterministic reader using this bit order cannot merge any more states at a given layer. Different representations and input orders can have different costs.

## What scaled, and what failed

The [scale test](scale/summary.json) held the model and physical range fixed. Only the tick spacing changed. The graph was built using the first bit order. The [independent audit](scale/audit.json) checked all accepted paths by their extrema and total count.

| Tick in N/m | Approximate grid size | Decision nodes | Milfoil interval calls |
|---|---:|---:|---:|
| 10⁻⁶ | 10¹² | 165 | 294 |
| 10⁻⁹ | 10¹⁸ | 309 | 502 |
| 10⁻¹² | 10²⁴ | 450 | 716 |
| 10⁻¹⁸ | 10³⁶ | 737 | 1,170 |

The [full search](main/0/summary.json) at 10⁻⁶ tried four orders, exhausted the budget on two, and used 4,649 interval calls overall. Expanding the polynomial obscured cancellations. The first order then took 39,568 calls to produce the [identical graph](expanded-result.json). A compact result does not guarantee cheap discovery.

**Blind test.** A separate agent supplied eight unnamed relations and sealed answer sets. The procedure was frozen before I inspected the relations. Seven passed unchanged. A product of 38 factors exceeded an arbitrary intermediate bound in my wrapper. I changed how it reads Milfoil’s exact enclosure and reran that case with the first order. [All 113,911 inputs and all 46,580 valid addresses](validation.json) matched exhaustive enumeration after the repair. That last case took 46,170 interval calls for only 1,728 inputs.

## Beyond a fixed grid

For **3x + 5y = 7z**, consuming one low bit per variable produced [14 live states](linear/automaton.json). No carry states, growth rates or period were supplied. Exact matrix algebra discovered a [count formula](linear/count.json) with a correction repeating every 12 bit widths. Milfoil verified 168 local implications. An [independent recurrence check](linear/verification.json) establishes the formula for every unsigned width. A separate lattice count matched widths 0 through 128.

These probes use established [decision diagrams](https://www.cs.cmu.edu/~bryant/pubdir/ieeetc86.pdf), [formula derivatives](https://link.springer.com/chapter/10.1007/978-3-031-65627-9_3), [ranking and unranking](https://arxiv.org/abs/1210.6415) and [polynomial variable reduction](https://arxiv.org/abs/math/0507531). The open engineering question is how to choose among them early enough to save more work than discovery costs. Equivalence to the input relation still needs checking. The experiments establish no general speedup or claim about the physical system.

[Reproduction guide and limits](reproduce.md)
