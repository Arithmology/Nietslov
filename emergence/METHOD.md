# Evidence and limits

[Findings](README.md) · [Interactive experiment](experiment.html) · [Replay index](replay.json)

These are finite mathematical models. All probabilities refer to specified update laws. No hardware was measured. The study distinguishes three things that can come apart. A process can continue, it can recover a particular pattern, and it can retain the history that produced it.

## 1. Infer the response from the return path

A, B and C form a directed ring in that order. Each has a state in {0,1,2,3} and sends the high bit of its state. Each attempt selects one cell independently and uniformly. Its input bit and state index a table of eight next states. Every attempt runs the same local update, even after the whole system has settled. There is no test for successful operation.

B and C initially have rows (1,2,2,0) and (0,0,3,0) for inputs 0 and 1. We chose these tables as simple examples with an internal change before each visible change on their cycle. In the control, B interchanges its two rows. We chose this topology and these neighbors to test feedback. A ranges freely over all 4⁸ tables.

[replacement.py](replacement.py) constructs every joint graph of 64 states under each wiring. Find all vertices whose three outgoing edges point to themselves. Expand their predecessor sets to closure. If the set reaches the entire graph, every start almost surely reaches rest. From each vertex there is a bounded length path of positive probability to a fixed state. Finiteness gives a common positive lower bound on success in a bounded block of attempts. Independent repeats drive the failure probability to zero. A vertex outside this predecessor set has no path to rest. The records distinguish global settling, global motion, and mixed outcomes. This classification never receives the response of the reference component.

Only afterwards we ask whether, for each fixed input, all four local states reach the same fixed state. Exactly 64 of the 256 possible one-input tables do so. Choosing two independently gives 4,096. There are 32 tables with either possible output at equilibrium, hence 1,024 tables per response. The full [classification](replacement.json) retains all other cases. Among the 1,024 circulating tables there are 25 distinct pairs of output traces as the isolated cell settles following an input reversal. All eight entry comparisons use fixed state labels. Relabeling states can change that statistic.

**A proof for any number of locally settling cells on a binary ring.** Write g for one cell's settled response and H for the composition of all other settled responses along the return path. Simultaneous rest requires a fixed point of H composed with g. Conversely, propagate such a point around the ring and put each cell in its unique equilibrium for its input. This constructs a simultaneous rest.

If any cell has constant settled output, settle it first with its predecessor held fixed. Work around the ring, holding settled cells fixed as the next one settles. Finally settle the first cell again. Its internal state may change but its final output remains the same. If all responses are nonconstant, each copies or inverts. With an even number of inversions a sweep starting from an arbitrary held output returns that output and gives a rest state. These finite visit patterns occur almost surely under the specified schedule. With an odd number no rest exists. If any output eventually stopped changing, every downstream cell would settle in turn, a contradiction. Thus all transmitted bits keep changing almost surely. When the neighbors are held fixed and capable of transmitting a distinction, this forces a unique settled response at the open position.

[necessity.py](necessity.py) rederives this for all 16 pairs of neighboring responses in the three-cell circuit. For each of eight possible signal triples, a binary variable permits exclusion of simultaneous rest only when at least one local response differs from the proposed resting signal. Milfoil checks all four responses at the open position, with the exclusion switch allowed to be zero so each premise is satisfiable. [Results](necessity.json) · [Solver inputs](necessity-checks.json)

In the same file, a separate check on the full 64-state graphs tests for a nonempty forward-closed set containing no rest state. Four of the six possible single-write suppressions at A make all starts settle. Two of those four suppress writes that leave the immediate signal unchanged. Two suppressions outside the circulating trajectory leave motion possible. The fast shortcut in the data and the all-eight-entries-changed example in the interactive page are different ten-change implementations.

**Finite witness.** [sweep.py](sweep.py) tries common schedules across the locally settling family. On four internal states a held input reaches its unique equilibrium in at most three visits. AAABBBCCCAAA therefore suffices for every settling case here. The script checks every table and start in both wirings and saves the active count after each prefix. To prove minimality in the original wiring it enumerates all 3¹¹ words, successively discarding each that fails on a concrete table and start. Twelve witnesses eliminate the entire list. A shorter successful word could be extended to eleven because fixed states stay fixed. This is a minimum for a single predetermined sequence across that whole family. It gives no deterministic deadline under random scheduling. [Witnesses and counts](sweep.json)

## 2. Try to break the inference

**More symbols.** On q symbols, ruling out all rest states forbids exactly the outputs in the fiber H⁻¹(a) at each input a. There are ∏ₐ(q − |H⁻¹(a)|) permissible functions. With three symbols the 27 return paths give 0, 6 or 8 functions. For the identity, the two nonzero rotations disagree on every input. Both can run indefinitely. For larger alphabets the presence of a rest state alone need not guarantee eventual rest from every start. [return_path.py](return_path.py) separately enumerates all functions and asks Milfoil for existence and for two everywhere-different responses. [Results](return.json) · [Inputs](return-checks.json)

**Independent motion.** For any fixed local state of A at a held input, exactly one of the two return paths supplies that input at A's output. Set B and C accordingly to obtain a global rest. Hence motion from every start in both wirings requires no local fixed state at any held input. The count is 3⁸ = 6,561. This also suffices. Internal motion by itself says very little about what a receiver gets.

**The earlier clock.** The [frozen source](clock/clock-programs.json) matches [the checkpoint](https://github.com/mikkokotila/nietslov/blob/6b81c355300999a73da1238e4d4394d3b303fc75/recognition/clock-programs.json). Feed each output pair directly back as the next input. At size seven there are nine clock states and 49 settings. Erasing pulses changes 14 of 441 transitions, all transient. All 52 existing seven-step cycles survive edge for edge. There are then 63 cycles. Milfoil checked whether any stationary distribution of the intact device can charge an affected transition. The answer is no at sizes five and seven and yes at size three. [Results](clock/summary.json) · [Edges](clock/edges.json)

Across 42 distinct ways of swapping two symbols on one feedback port, 31 bring an affected transition into recurrence. At least nine fixed wirings together are needed to put every state on a cycle somewhere. The nine-element witness and the lower bound are [recorded](clock/wire-summary.json) and [checked](clock/wire-bound-9.json). Allow switching at each visit and four wirings suffice for full reachability *within* each of the three clock orbits. Exhaustive search excludes smaller sets. Milfoil checked the absence of proper nonempty closed subsets for the chosen four in each orbit. This is a support statement. A direct solver attempt at stationary weights for the switched clock timed out. No weight estimate is inferred. [Switches](clock/switch-summary.json)

## 3. Distinguish restoration from persistence

**Without a common clock.** [unclocked.py](unclocked.py) enumerates 4⁷ separate assignments of one-input Boolean functions around seven sites. Of these, 16,256 have a constant somewhere and one fixed state. Another 64 have two fixed states and 64 have none. All 128 responsive cases were checked for reachability and their resting constraints were checked with Milfoil. This is an instance of established [asynchronous Boolean cycle dynamics](https://pageperso.lis-lab.fr/~sylvain.sene/files/publi_pres/dmnrs22.pdf#page=18).

For seven inverters an enabled site agrees with its predecessor. The number of disagreeing pairs on a ring is even, so the enabled count is odd. Each effective update shifts one enabled position or removes two. All 128 states can reach the same closed 14-state orbit, where just one site is enabled. Every finite disturbance of state is therefore followed by almost sure recovery of circulation once disturbances stop. The expected number of attempts to enter the orbit is 6649/832 from a uniform start and at most 12 in expectation from any one start. The waiting time itself has no fixed upper bound. [Graph and hitting times](unclocked.json) · [Checks](unclocked-checks.json)

**With a common clock.** [rings.py](rings.py) enumerates all 256 uniform binary rules using the left, central and right bits on periodic rings of sizes 3 through 12. On six sites 14 rules have a changing cycle that recovers its exact phase after every single-site flip. We compare trajectories at matching times. For a finite deterministic map F, every state x eventually merges with one and only one recurrent state P(x) advanced by the same number of steps. A flip at phase x is repaired exactly if the disturbed state's projection is x. [Census](census.json) · [Sizes](sizes.json)

There are 64 rules with the intact alternation 010101 ↔ 101010. Only 50, 178 and 179 repair all 12 one-bit errors. [Rule 50](https://mathworld.wolfram.com/Rule50.html) turns a zero on if at least one neighbor is on and otherwise outputs zero. It repairs in at most two steps. Changing only the 000 entry gives rule 51, which simply flips every bit and repairs none. The two tables are indistinguishable along the intact alternation. [Controls](controls.json)

**Noise.** Apply F, then flip each bit independently with probability p. For 0 < p < 1 every transition has positive probability. [distribution.py](distribution.py) obtains the unique stationary distribution by solving on rotation classes with Milfoil and checking the full 64-state balance equations independently with exact fractions. It covers every rule at p = 0.01 and 63 additional cases. The alternating pair under rule 50 has mass 86.1354% at p = 0.01 and 98.5119% at p = 0.001. Rule 51 gives 3.125% for every such p by double stochasticity. Updating one uniformly chosen site instead and applying noise only there gives 0.01083% for rule 50 at p = 0.001. This changes both timing and the number of noise opportunities per attempt. [Probabilities](stationary.json) · [Checks](stationary-checks.json)

At zero noise, 32 of 64 starts reach the alternating pair under rule 50. Take the stationary limit first and then let p approach zero from above, and the mass tends to one. The order of limits matters. For the bound let C be the pair, B its deterministic basin, t the stationary mass of all transients and r the mass of recurrent states outside B. Three clean steps reach a cycle from anywhere, so t ≤ 18p. Every rival recurrent successor has at least two one-bit exits into B. Inflow is at least 2p(1−p)⁵r. Outflow is at most 15p² + 6pt, since a single fault from C cannot escape B. At stationarity the two flows balance. Thus 1 − π(C) = r + t ≤ 83p for 0 < p ≤ 0.01. [mechanism.py](mechanism.py) checks the finite counts and [Milfoil](controls-checks.json) checks the interval estimate and algebraic implication.

**Forgetting.** [phase.py](phase.py) starts in each of the two phases with p = 0.001. It bounds total variation distance between their full state distributions by integer matrix multiplication at scale 10³⁶, rounding every nonnegative entry downward. Each missing row mass bounds all discarded probability, including propagated errors. At a million steps distance is below 0.000334. With equal priors, optimal success from one current snapshot is half of one plus that distance, since the decision selects the larger likelihood at each state. At ten million steps distance is below 1.5 × 10⁻²⁸. [Enclosures](phase.json)

## Reproduction and evidence

The run used Python 3.13, NumPy 2.4.6, Milfoil 0.1.0.dev40 and Z3 5.5.0. Use a copy of this folder and an environment with that Milfoil package on the Python path and its matching CLI on PATH. The HTML works offline and contains the recorded prefix counts. The conversational Milfoil worker stopped after five minutes without provider activity, including on retry. All computational evidence here uses the standalone agent interface or direct enumeration.

~~~sh
python3 replacement.py
python3 sweep.py
python3 necessity.py
python3 return_path.py
python3 rings.py
python3 distribution.py
python3 mechanism.py
python3 phase.py
python3 unclocked.py
(cd clock && shasum -c source.sha256 && python3 audit.py && python3 wires.py && python3 switch.py)
python3 replay.py
~~~

[replay.py](replay.py) reissued 616 claims. All evidence records matched exactly. There were 169 supported propositions and 447 counterexamples. Many requests deliberately deny the existence of a distribution, a circuit or a feasible state so that a counterexample supplies its values. [lib.py](lib.py) checks those witnesses against each rational premise and the negated target. Enumeration, shortest-word search, memory bounds and the mathematical reduction are separate from solver evidence.

The interpretation draws on the question of causal relevance in [Kolchinsky and Wolpert](https://arxiv.org/abs/1806.08053). Our tests measure possible fixed states and recurrent changes. No general measure of viability or semantic value is inferred. External references accessed 16 December 2026.
