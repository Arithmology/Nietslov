# What the simulations establish

[Findings](README.md) · [Interactive experiment](experiment.html) · [Reproduction record](replay.json)

## 1. Two identical parts

Let Tᵧ(x) be the change in a part currently in x when its partner is in y. This is a finite lookup table with arbitrary state names. In the first model one of two parts updates at each step. An X update sends (x,y) to (Tᵧ(x),y). A Y update sends it to (x,Tₓ(y)). In the second model both changes occur together using the old pair.

Two partner states have the same **immediate effect** if their maps are identical. In the four-state example and the reconstructed seven-state table, distinct effects give different outputs at every common receiver state. Recognizing an effect does not identify which underlying state produced it.

A contact sequence acts through successive updates. A part retains the result of earlier contacts in its physical state. This supplies sequential combination and can lose information about the individual contacts. The model has no facility for constructing arbitrary conjunctions of independent observations.

## 2. A search using only physically possible histories

[Access search](access.py) · [Counts and examples](access.json) · [Independent search](unclocked.py)

First consider the case where the directed graph of pairs under X and Y updates is strongly connected. Below we remove that condition. Choose X or Y independently with fixed positive probabilities. From every start there is then a finite path to any chosen pair followed by any finite order of updates. Finitely many starts give a uniform positive lower bound on success in a bounded window. The probability of missing the event in every window tends to zero. Repeating this argument gives almost sure recurrence. The model supplies the scheduling process. Neither part controls it.

For a history of X, record the successive partner states when X updates. Compare two realizable histories having the same recorded word. Ask if they agree on whether X finished where it started, even if they started at different values of X. This is a test applied outside the system.

### Why the search covers all four-state tables

There are 4¹⁶ labeled tables. Keep Y fixed and let X update repeatedly. A finite map has a cycle. After the cycle length in updates, a state on that cycle returns to itself. Every other starting state can experience the same word. It too must return. Consequently the map is a permutation, and all its cycles have equal length by choosing a shortest cycle. This leaves the identity, three pairs of disjoint transpositions and six four-cycles. Only 10⁴ tables remain.

For each table, test connectivity, then compare two copies with starts a and b. Begin with every common value of Y, as the first received state must coincide. Either copy may advance its own Y independently. Advance both X states together only when their Y values coincide. A reachable quadruple in which exactly one X has returned is a certificate of failure. Exhaustion of this finite comparison graph checks words of every length. This procedure imposes no commutation or numerical structure.

| States | Tables after repeated-contact test | Strongly connected | Consistent returns | Multiple effects with at least one alias | Matched timing probe |
|---:|---:|---:|---:|---:|---:|
| 2 | 4 | 1 | 1 | 0 | 0 |
| 3 | 27 | 8 | 8 | 6 | 0 |
| 4 | 10,000 | 5,952 | 192 | 186 | 156 |

[A second calculation](crosscheck.py) enumerates all 256 individual maps, explicitly checks reachability from every pair, and collapses arbitrary partner updates into sets of possible next contacts. Breadth-first comparison finds a shortest disagreement of two contacts in 5,712 tables and three contacts in 48. The other 192 pass at all lengths. A four-state map excluded by the repeated-contact test already fails within three contacts, because its shortest cycle has length at most three unless it is a four-cycle. Thus for strongly connected four-state systems checking only words of length at most three suffices. These lengths count receiver updates, with arbitrarily many partner updates allowed in between. [Quotienting by all 24 renamings](crosscheck.json) gives 11 distinct rules, eight with the probe.

The last two columns further restrict the consistent cases. The probe requires two different partners with the same effect and the same initial X. XYX must leave X with different immediate effects in the two runs. YXX must leave precisely the same X state. The absence of this pattern for two and three states concerns this test only.

Every one of the 192 passing four-state tables has commuting effects. We checked this **after** testing returns, then generated the transformations obtainable by repeating contacts. Every transformation set has four elements and includes a four-cycle. All its actions are powers of that cycle, so they compose by adding their exponents modulo four. Naming an origin and direction is a convention.

### Removing the access condition

For this test every pair counts as a possible initial condition, even if some pairs cannot be reached from others. The repeated-contact argument still applies since Y can stay fixed during a finite run of X updates from any starting pair. Each type of update is now a permutation on pairs. Every step can be reversed by applying that same type of update enough times. Consequently each connected component is closed and strongly connected.

[The unrestricted comparison](crosscheck.json) checks all 10,000 candidates. Another 8,664 fail on two received contacts, 72 on three and 1,264 pass at every length. A pair of matching windows exists in 588 rules. In 120 all such pairs require changing components, which the running machine cannot do. In **468** at least one pair of windows lies within a single component. Starting there, independent positive scheduling realizes both windows repeatedly with probability one. In 420 of those 468 the maps commute. In 372 their compositions act transitively on the four local states and form a cyclic group of order four. The arithmetic describes the full local action table. A given component need not realize every imaginable input word. These are counts of labeled tables, without a probability model for the origin of a table.

### Why a scale can arise, and where this argument stops

The independent search starts with commuting maps and full access instead. The image of each map is nonempty and preserved by all the others by commutation. Full access on pairs implies every local state can be taken to any other by a sequence of maps. Hence each image is the entire local set. On a finite set the maps are permutations. Their compositions form an abelian group because each inverse is a positive power. From an arbitrary origin every state can be reached. Two transformations that agree at the origin agree at every state by commuting them past the path from the origin. This gives a bijection between states and transformations. Transporting composition through this bijection gives addition. The enumeration of (4!)⁴ permutation tables finds exactly the same 192, with 156 passing the timing probe.

Full access and consistent returns need not imply commutation at larger sizes. The [six-state example](access.json) takes the six orderings of three objects as states. Its actions are left multiplications by three permutations. A word fixing any one ordering must multiply by the identity. All returns therefore transfer. The pair graph is strongly connected and the probe succeeds, yet the actions of 0 and 1 in opposite orders differ. It is an existence example. We did not search for the smallest such exception.

## 3. A repeating system that needs no randomly chosen order

[History generator](contacts.py) · [Elimination](transport.cpp) · [Completions](complete.py) · [Independent solver](direct.py)

The seven-state study began with an exploratory search for numerical patterns. We then fixed a narrow family and enumerated it in several ways. The counts measure logical possibilities in that family. They give no estimate of spontaneous frequency.

Both parts update simultaneously. Restrict to a simple 18-step cycle whose second half exchanges the partners in the first half. The first nine pairs are distinct as unordered pairs, with different states on either side. Require two windows

    (x,a) → (q,a) → (r,c)
    (x,b) → (q,b) → (r,d)

with seven distinct roles and different first-part destinations one step later. The windows are tagged. Place the first at position 0. The second begins in positions 3 through 6 modulo 9 with two orientations. Fill the three remaining positions with ordered choices of three of 15 unused pairs and choose each orientation. This gives 4 × 2 × 15 × 14 × 13 × 8 = 174,720 histories. Of these, 152,672 have different destinations. Neither the enumeration nor the return test uses numerical coordinates for the states.

### Transfer of a local return

Here we use a **stronger** condition than in section 2. If the incoming word on a segment of the cycle restores the local state, applying that same word to any starting state must restore it too, even if that pairing never occurs autonomously. This is an assumption about the table outside the observed history.

Every map belongs to the identity product given by the full cycle, so all are permutations. For any two local states x and z, every segment from x to z has the same transformation P(x,z). To see this, take the transformation from a fixed starting phase to each occurrence of a state. It is independent of the occurrence because the intervening segment is a return. Then P(x,z) is the transformation for z composed with the inverse of that for x.

The [first pass](transport.py) merges changes caused by the same partner. Equal changes have equal inverses, and combining equal changes in the same order gives equal composites. If the same change would send a single starting state to two different destinations, reject the history. This leaves [16 tagged histories](transport.json). The next pass fills in their partial permutations, enforcing inverses and P(y,z) after P(x,y) equal to P(x,z). It branches on missing entries and checks every observed return on every start. [A direct Z3 calculation](direct.json) independently enumerates the solutions for those 16 using only the observed transitions and the word constraints, with no permutation assumption.

Four tagged histories survive, two after identifying rotations and renamings. Each has one completion. Both generate seven transformations, hence a cyclic group of prime order. Both begin with aliased partner states. In one, the final two receiver states have the same immediate effect. In the other, the distinction changes the receiver's next effect. Only the latter is used in the [interactive reconstruction](experiment.html). The former could still reveal information later.

### A short proof for the interactive example

[Reconstructed table](stable.json) · [Return words and counts](returns.json) · [Enumeration and proof inputs](returns.py)

Write a word in the order contacts arrive. The 18 recurring entries alone permit 7³¹ deterministic tables. There are also 57 partitions of the seven partner names consistent with assigning one action per block on observed inputs, allowing two blocks to coincide where the data are incomplete. The history does not identify the global effects unaided.

1. Single-contact returns force A and F to act as the identity.
2. EB and BG restore their starting states. If these returns transfer, E and G both act as the inverse of B.
3. GGC returns, so C acts as two B contacts. The observed entries give B(F) = D, B(D) = A and B(A) = C. Since C sends A to G, B sends C to G. Since C sends G to E, two more B steps from G reach E. The intermediate state must be the unused letter B, by bijectivity. The last edge closes the circle.
4. Up to length four this still leaves 7⁴ = 2,401 ways to fill the four unseen entries for D. CADFD returns. Therefore D squared equals B to the power −2. Any such D commutes with its square, a seven-cycle. A permutation commuting with a seven-cycle is determined by where it sends one point, and is a power of that cycle. Hence D is B to the power −1. Exactly one table remains.

The program enumerates these possibilities directly. Two Milfoil checks independently constrain the permutation matrices of B and D using the observed entries and the square relations. They rule out changing even one of the seven entries in either matrix under these assumptions.

The circle is F → D → A → C → G → B → E → F. A and F advance zero, B advances one, C advances two and D, E and G retreat one. Both BB and C from F occur during ordinary motion. The two paths agree on the receiver's final state, while their partner states differ.

## 4. Control experiments and information

[Likelihoods and Milfoil scores](information.json) · [Calculation](information.py)

Two phases of the same 18-step cycle give the following windows. The first letter in each pair is the part whose observations we track.

    AE → DE → FB → DB
    AG → DG → FC → AC

A leaves its partner unchanged. E and G both turn A into D. D turns the partners into B and C respectively while the first part reaches F in both cases. The next update leaves it in D or A. Those two states act differently on every possible receiver. This is a causal test by feedback with no assigned experimenter.

Holding the outgoing signal at A for the second step erases the difference on step three. Holding it at A permanently keeps the partners at E and G. As their immediate effects agree everywhere, the first part follows identical histories forever by induction. These controls are imposed by the investigator.

We score each possible second outgoing signal at equal cost of one probe, reading either the receiver's state or its outgoing effect on step three. The two initial phases each occur once per cycle, so conditioning on these two phases at a uniformly sampled time gives equal prior weights. The noiseless table supplies the likelihoods. B, D, E and G each yield one bit per probe in both readouts. A, C and F yield zero. With initial probabilities 0.25 or 0.1 for E the informative choices yield 0.8113 or 0.4690 bits respectively. All rankings have no likelihood conflict. In the other seven-state solution, the natural probe gives one bit in the state and zero in the immediate effect with equal priors.

For the four-state example, the two starts have equal weights by experimental design. Each order costs three individual updates. In both readouts XYX yields 1/3 bit per update and YXX gives zero. These are conditional comparisons. There is no assumed uniform stationary distribution and no allowance for waiting until a specified order occurs. No ranking is used by the running parts.

### A reversible record made by receiving the reply twice

The separate [Milfoil inquiry](milfoil-inquiry.json) contains 12 simulation findings, evidence, limitations and the original claim envelopes. Its relay example separates four hypothetical frequencies with two sampling rates. In a lossless store, two binary readings X and Y contributing 1 and 2 litres give X + 2Y litres. The four levels can be distinguished for an absolute readout error strictly below half a litre. Equal weights merge the two mixed cases. This construction presupposes a relay, clocks, an actuator and a storage law. Its models of stability, control and decision value provide sufficient examples under supplied assumptions. The combined apparatus has no empirical validation.

[An independent search](record.py) checks every order of one through four updates from each local start in the example of section 2. Of 120 start-and-order choices, just one maps all four possible partner states to distinct final receiver states. From X = 2 the order is XYXX. Each input changes X by one or two steps on the recovered circle. If a and b are the first and second moves, the final displacement is a + 2b modulo four. The four values are distinct. With one fewer X update the displacement is a + b, so the two mixed cases collide. This is a local encoding of two observations. The repeated observation has no additional conditional information given a full external transcript.

The final [information comparison](record.json) uses one window per test. Uniformly sampled pairs form a stationary distribution because both individual updates permute the pair space. Condition on X starting in 2. Y is then uniform. For X, XYX and XYXX the final X alone contains 1, 1.5 and 2 bits respectively about the original Y. If the receiver reads only its own final state after four updates, with the schedule independently fair and hidden, averaging the likelihoods over the 16 schedules gives 0.02279845813 bits. These are different observation conditions. The system has no supplied boundary detector, reset or ability to demand an order. The four conditional records cannot be treated as an always available memory.

## 5. Real-valued measurement and alternative completions

[History census](census.json) · [Numerical audit](audit.json) · [Sampled completions](construction.json)

A separate analysis asks when a real-valued scale h separating all states can satisfy

    h(Tᵧ(x)) − h(x) = g(y)

on the recurring contacts. Here additivity is an explicit hypothesis. Among the 152,672 separated histories, 29,198 pass the necessary test that a given partner cannot send two distinct receivers to the same state. Exact linear algebra leaves 116 with a nonconstant solution. Milfoil verifies a forced equality of distinct levels in 114. Only two tagged histories separate every state. Both give the interactive cycle up to renaming and phase.

In the opposite direction [the orbit search](orbits.cpp) drops the prescribed probe, keeping simultaneous updates, the halfway exchange, full local state coverage and the additive hypothesis. It enumerates distinct unordered pairs, names states by first appearance and identifies rotations including the halfway exchange. For each partner equate every change to its first observed change. After setting one level to zero, there are at most six unknowns. Each equation is a difference of two differences, with Euclidean norm at most √8. Every square minor, including after adding a pairwise equality, has magnitude at most (√8)⁶ = 512 by the product of row norms. Working modulo the prime 1009 therefore preserves ranks and every forced equality. If no pair is forced equal, an injective labeling exists because finitely many proper linear subspaces cannot cover a real vector space.

[The driver](census.py) checks every retained orbit with rational nullspaces. It separately enumerates equally spaced scales by branching on displacements at their first use. [Small exhaustive checks](validation.json) use no rank pruning and include 100 renamings of the completed device.

| Number of states | Longest admissible cycle | Inequivalent longest cycles |
|---:|---:|---:|
| 3 | 4 | 1 |
| 4 | 6 | 2 |
| 5 | 10 | 1 |
| 6 | 12 | 9 |
| 7 | 18 | 3 |

All three longest seven-state cycles have a unique scale up to translation and nonzero rescaling. Only one has equally spaced levels. On that orbit Milfoil recovers each of 18 omitted destinations from the other 17 equations, with F and D fixed at 0 and 1. Independent implications check the omitted equations without the anchors. This measures redundancy within the selected cycle. The missing entries outside the cycle are a different problem.

A real-valued offset valid on every contact of any finite table must vanish. With one partner held fixed, the receiver eventually cycles. Summing a constant change around this cycle gives zero. In the reconstructed table the global law is modular. There are also completions with no such global law.

[One alternative table](device.json) was selected for attraction to the recurring cycle. It copies the effect groups into unobserved contexts, uses 15 fixed receiver-by-effect entries and randomly completes the remaining 13 while keeping the four replies distinct at each receiver. Of 5,000 completions with seed 1, 140 attract all 42 unequal starts to that cycle. Sample 88, indexed from zero, takes at most two updates. Equal starts stay equal forever, a direct consequence of symmetry. The real scale fails on 14 of its 31 off-cycle contacts. With one-at-a-time updates there is one recurrent class of 39 pairs and nine violations in it. The table reconstructed from returns draws just 22 of 49 starts to the 18-cycle under simultaneous updates. The two tables agree on every recurring contact of that cycle. They demonstrate the cost of inferring beyond the observations.

## 6. Reproduction

The saved run used Python 3.13.2, Milfoil 0.1.0.dev44, NumPy 2.4.6, SymPy 1.14.0, Z3 5.5.0 and a C++17 compiler. Reproduce in a copy of this directory with these packages available. Check the original manifest before regenerating files.

```sh
shasum -a 256 -c SHA256SUMS
for step in census contacts device readout unclocked certify validate returns transport complete direct access crosscheck information record panel replay
do
    python3 "$step.py" || exit 1
done
```

[Replay](replay.py) reissues the exact Milfoil requests. All 219 mathematical checks returned the same evidence, including 201 supported conclusions and 18 counterexamples to deliberately false zero-effect claims. The latter supply explicit reconstructions. [The common checker](lib.py) evaluates each witness against the constraints using exact fractions. All 21 information comparisons replayed identically. The separate 12-experiment inquiry is included unmodified and is outside this replay count. Other solver versions may select different witnesses. The enumerations, causal controls and interpretation are separate from the solver checks.

[Return checks](return-checks.json) · [Scale checks](scale-checks.json) · [Four- and seven-state reachability](unclocked-checks.json) · [Six-state reachability](access-checks.json) · [Replay summary](replay.json)
