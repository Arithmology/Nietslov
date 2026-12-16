# Derivation, disproofs and replay

[Overview](README.md) · [Run the example](experiment.html) · [Evidence index](replay.json)

## 1. What was hidden

[source.py](source.py) rebuilds the source population from the [previous local tables](https://github.com/mikkokotila/nietslov/blob/5b062ad753ae8feec138a0424b6774080dd26855/emergence/replacement.py). The three cells A, B and C form a ring. State 0 or 1 sends zero, state 2 or 3 sends one. A visit replaces one cell's state using its own current state and its predecessor's transmitted bit. The two fixed neighbors each have rows (1,2,2,0) and (0,0,3,0). Their eventual response to a held bit is its inverse.

For each possible replacement A, the reference computation checks unique convergence of each of its two four-state maps in isolation and absence of a joint fixed state over all 64 starts. Exactly 1,024 tables qualify. With each cell visited infinitely often, if one signal became constant the next cell would eventually settle, then the next, contradicting absence of rest. Thus each signal changes infinitely often. This is a property of the specified feedback loop.

We sampled 64 distinct qualifying tables and blinded their columns and alphabets. The initial seed 20261216 was used in exploratory development, so the more useful robustness check is the separate series of 32 seeds. [infer.py](infer.py) reads only [examples.json](examples.json). It imports no source or evaluation code. Each record has eight fields of four possible symbols. Group membership and the permutations that encode each field are unknown. The search knows the alphabet size and assumes two maps on four positions. It does not infer a physical meaning for a position or a unique correspondence between the two maps' state names.

## 2. What the search learned

For each of 70 choices of four fields and 24⁴ independent renamings, interpret a record as a map from the four positions to themselves. Follow each orbit. Its signature is the sorted multiset of lengths of distinct cycles, including fixed points. Keep a decoding exactly when that signature is constant across the sample. No particular signature is specified. Sorting the fields fixes an otherwise arbitrary convention for naming the four positions.

For the initial 64 records, just two candidate decodings survived out of 23,224,320. Their field groups were disjoint. Both signatures were (1). In each factor only two positions ever appeared on a cycle. The extrapolation rule admits every map with the inferred signature and recurrent positions among those observed, and allows all pairings between factors. This last step is an inductive assumption. The sample alone contained 28 and 26 distinct component maps. Recombination of just those would have generated only 728 tables.

After freezing [the predictions](predicted.json), [verify.py](verify.py) unblinds them and compares their full set to the independent graph computation. The decoded positions also match the hidden states up to the field naming convention. Reversing one neighbor's input leaves the encoding unchanged but gives every machine two joint fixed states. [Learned structure](inferred.json) · [Audit](verification.json)

[replicate.py](replicate.py) uses 32 fresh sample seeds and 32 fresh independent codebooks. Sample sizes are nested within each seed. It abstains unless exactly one unordered disjoint pair of decodings survives. The outcome is exact only when the extrapolated family equals the entire reference set.

| Examples | Exact | Ambiguous | Wrong unique answer |
|---:|---:|---:|---:|
| 16 | 3 | 29 | 0 |
| 32 | 23 | 9 | 0 |
| 64 | 32 | 0 | 0 |
| 128 | 32 | 0 | 0 |

[All trials](replicas.json). These are repetitions from the same synthetic population. They give no guarantee for unrelated data, contaminated examples or alternative hypothesis classes.

## 3. Recovering a proof from the freedom to construct

For one held input, a product of independent choices is a nonempty set of destinations Dᵢ for each state i. A static map can select any one destination from each set. Call the product sound if *every* such selection converges from all starts to one allowed fixed point. [boxes.py](boxes.py) tries all 15⁴ products per factor on the inferred data. Each factor has 158 sound products, of which 12 are maximal under inclusion.

Only after finding the maximal products did we ask Milfoil for integer levels 0 through 3 that strictly decrease on every allowed change. No particular order or endpoint was supplied to this stage. In every case the resulting order alone reconstructs the original product exactly. The root stays put, every other position may move to any earlier position. [Maximal products](boxes.json) · [Order witnesses](orders-checks.json)

### Why the equivalence holds for any finite size

1. **Every sound product has a common root.** If two different self-loops are available, independence lets one choose both in one map. If no self-loop is available no map can settle. The unique possible root can have no alternative destination, since choosing it would remove the last possible fixed point.
2. **All other edges form an acyclic graph.** A directed cycle of length greater than one could be selected in a single map, contradicting convergence.
3. **An order is enough.** Place the root first, then repeatedly place a state whose possible successors are all already placed. Acyclicity ensures progress. Each allowed change now lowers position, even for an adaptive sequence of maps. Conversely, any product obeying this order is sound. A maximal one includes every earlier destination, since adding a missing earlier destination cannot break descent.

This proves equivalence between sound independent construction, existence of one common decreasing order, and convergence to one common allowed root under arbitrary switching of the available moves. A held input is essential for the local convergence bound.

For n states and a allowed roots there are a(n−1)! maximal products, one for each order. Each has (n−1)! static maps. The map that always goes back exactly one place forces the entire order. Each order therefore has a private witness. Taking both inputs together gives 144 required products of 36 machines each, with overlaps. Every smaller sound product extends to a maximal one, so even allowing smaller products cannot reduce this minimum. Milfoil also checked the cover bound and supplied a cover of size 144. This minimum applies only to independent per-entry choices. [Cover evidence](cover-checks.json)

### A test that would have defeated the claim

[flow.py](flow.py) sends one unit of arbitrary nonnegative mass along a time-expanded graph. Conservation allows arbitrary splitting between choices. A single legal path is a special case. For each of the 12 distinct orders, Milfoil certified concentration at the root after three steps and exhibited a failure at two. Adding any one of the nine prohibited transitions to each order allowed failure at step three. We also constructed a bad static selection for all 108 additions. [Results](flow.json) · [Requests and witnesses](flow-checks.json)

Of 240 unordered pairs of different maps with the same root in one factor, 126 share an order. The other 114 can fail under switching. The two maps in the [interactive example](experiment.html) have rows (1,2,2,2) and (2,0,2,2) at input zero. Use the original input-one row. Start the ring at (0,2,0), visit A then B then C repeatedly, and alternate the first two maps at visits to A. The six-visit trajectory returns to its start with all three visible bits unchanged throughout. The shared-order result is related to [common Lyapunov functions for switched systems](https://liberzon.csl.illinois.edu/research/survey.pdf#page=2).

## 4. Two different forms of compression

**An exact construction.** The arrows of a converging map with the root loop removed form a labeled tree directed toward its root. Choose the root, then encode the undirected tree by a [Prüfer sequence](https://math.mit.edu/~apost/courses/18.212_2021/lectures/18212_lecture19.pdf#page=3). Reattach each smallest available leaf and orient the recovered tree toward the root. This is a known encoding supplied for the comparison. The learner did not invent it.

There are a n^(n−2) maps with a allowed roots. For n = 4, a = 2, one root bit plus two two-bit tree labels give five bits per input, ten per full machine. Every ten-bit word decodes to a valid machine. Fewer fixed-width bits cannot name 1,024 machines. This excludes the common decoder, group assignment and symbol keys. Changing one of the ten bits always gives a different valid machine. Validity does not authenticate intent. In the scrambled sixteen-bit raw format, 5,632 of 16,384 single-bit edits happened to remain valid. This last figure depends on labeling.

[codec.py](codec.py) independently compared the tree code, the union of all order products and direct convergence tests for every single-input map at sizes two through six. At six states, each input has 3,888 valid maps out of 46,656. Their Cartesian product gives 15,116,544 machines. Counts for whole machines above size four use factorization. [Round trips and counts](codec.json)

**A guarantee shared by many computations.** One order retains only the directions necessary for descent. Consequently it can generate fresh choices without decoding a fixed table. This is a finite example of a proof with computational content. The broader idea of reading proofs as programs has a long history, including the [Curry–Howard correspondence](https://homepages.inf.ed.ac.uk/wadler/papers/propositions-as-types/propositions-as-types.pdf). No universal identification of proof with compression follows from this experiment.

## 5. Skip the computation

Number the states in the recovered order starting at zero. At each synchronous round let row zero copy itself and let every other row i read only rows j < i from the previous round. Its weights can be arbitrary real numbers summing to one. The matrices may change each round.

After t rounds all rows through rank t equal the initial root value. This follows by induction since every new row through rank t + 1 reads only values already equal to that root, and the coefficients sum to one. Thus any product of n−1 of these matrices equals the same rank-one operator that broadcasts the root. The implementation of this result is the function shortcut in [numeric.py](numeric.py). The order suffices to select the result. The weights and all intermediate vectors can be discarded if only this final output is needed and the support and sum guarantees are trusted.

The same argument permits nonlinear updates that preserve a constant input vector. The numerical checks covered the affine case. SymPy expanded products with nine independent weight variables for each of the twelve four-state orders and one representative order per size from five to eight. We also compared 1,200 exact rational computations with the shortcut. One backward edge permitted an oscillation. In a separate binary64 counterexample the coefficients (2⁵⁴, 1, −2⁵⁴) sum to one exactly. Evaluating left to right on three ones gives zero after rounding. No floating-point equivalence or wall-clock speedup is claimed. [Examples and failures](numeric.json)

## Reproduction

Use a copy of this directory with Python 3.13, NumPy 2.4.6, SymPy 1.14.0, Milfoil 0.1.0.dev41 and Z3 5.5.0. The HTML is self-contained.

~~~sh
python3 source.py
python3 infer.py
python3 replicate.py
python3 boxes.py
python3 flow.py
python3 verify.py
python3 codec.py
python3 numeric.py
python3 replay.py
~~~

[Replay](replay.json) reproduced all 158 standalone Milfoil evidence records exactly. Thirteen propositions were supported and 145 were refuted. These include deliberate requests for constructive witnesses, such as refuting that all descending ranks must be zero, and actual failures of weakened guarantees. [lib.py](lib.py) checks every returned assignment against the rational assumptions and negated target. Enumeration, induction, symbolic matrix algebra and the interpretation of the results are separate from solver evidence. All data are synthetic. Sources linked above were consulted on 16 December 2026.
