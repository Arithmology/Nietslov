# An interaction law from reversible transfers

[Findings](README.md) · [Interactive example](experiment.html) · [Milfoil evidence index](replay.json)

## 1. What would count as recovery?

In the earlier [table](prior.json), T[x,y] is the new state of the part in x when paired with y. Remove the startup label H. A nontrivial entry T[x,y] = z belongs to a cycle of entries T[y,z] = x and T[z,x] = y. The three reversed entries leave the first state unchanged. A change of one part hands the next opportunity to its partner. Four edge-disjoint triples encode four records.

We separated three tests.

1. Does a process starting from empty links form four balanced circuits of different material types?
2. Do perturbations of the process itself reproduce the response table?
3. Does the unperturbed process execute the directed cycles indefinitely?

The first two occur. The third faces a symmetry obstruction at equilibrium. The earlier table is used for comparison downstream. No simulator reads it.

## 2. Local physical assumptions

Take n sites with one undirected link per pair. Fix q distinguishable types. Each site holds 0, 1 or 2 units of each type, initially 1. All links start empty. Sending a unit of type h from i to j requires a nonempty source, available destination capacity and either a vacant link or a trace of type h pointing from j to i. An empty link records i → j of type h. The reverse transfer erases this trace. The wall of a bin, the type identity and the trace are assumptions.

Each bin has m internal states at occupancy 1 and one at occupancies 0 and 2. For every allowed transfer, each choice of final internal states of the two affected bins is a separate unit-rate transition. Unaffected bins keep their states. Every such microscopic transition has a unit-rate reverse. Marks carry no further behavior, so the exact total rate given source occupancy s and target occupancy t is

    r(s,t) = m ^ ([s = 2] + [t = 0]).

The [simulator](marks.hpp) uses this projection. There is one unit-rate baseline opportunity per ordered pair and type. Extra opportunities give a legal 2 → 0 transfer m² − 1 more channels, and a 2 → 1 or 1 → 0 transfer m − 1 more. Invalid proposals do nothing. The race samples competing rates without needing elapsed time. The central list in the simulator is an optimization for sampling local rates. No site needs global knowledge. We sample just before the winning baseline opportunities, whose total rate is constant. These epochs are a simulation budget and can miss brief events.

## 3. Exact stationary weight

For each type, inventory at a site equals one plus incoming traces minus outgoing traces. There are D full bins and D empty bins in total. The number of compatible microscopic states is m^(nq − 2D), so a trace pattern has weight m^(−2D) relative to empty links. This also follows by multiplying the transfer rates by their source weights in each direction.

Every legal trace pattern can return to empty. In an unbalanced type, follow a directed path from a deficient site to a surplus site, choosing a shortest such path over all endpoints. A path exists by summing imbalances over the vertices reachable from a deficiency. Internal vertices are balanced by minimality. Reverse its edges from the surplus end. A remaining balanced component decomposes into directed cycles. Undo a cycle in reverse traversal order, temporarily creating a deficiency and a surplus. All moves stay within capacity. The reverse construction reaches the original pattern. Thus the finite projected process is connected.

[Exact enumeration](local_count.py) groups the 32,768 edge subsets on six sites into 156 classes under renaming. For one type it counts each admissible orientation by surplus. For an occupied set, choose the block containing its least edge, then partition the remaining links recursively into nonempty type blocks. Multiply by the falling factorial (q)ₖ for k distinct types. With d = m² the computation uses integer weights d^(occupied links − D) and rescales once. The result is the exact sum Z of the relative weights.

The [independent cross-check](validation.json) enumerated 39,894 legal states and 352,848 directed moves for n in {3,4} and q in {1,2,3}. It verified reachability, both local rate identities, the balanced and fixed-imbalance counters, and the weighted totals at m in {1,3,4}.

## 4. Why triangles dominate

Write E = n(n−1)/2. Let a count nonempty types balanced everywhere and b count the remaining nonempty types. Each unbalanced type contributes at least one full bin, so D ≥ b. A nonempty balanced type contains a cycle. Opposite traces cannot share a link. Thus 3a + b ≤ E. The union of the balanced types has even degree at every site. At n = 6 this allows at most 12 links and at n = 7 at most 21. Hence a ≤ 4 or a ≤ 7 respectively. Equality forces all these types to be directed triangles. The unused three links on six sites form a perfect matching.

At fixed n there are only finitely many patterns up to type names. Each has weight (q)₍ₐ₊ᵦ₎ m^(−2D). If m / q^α tends to one, its leading power of q is

    a + b − 2αD ≤ a + (1 − 2α)b.

For 0 ≤ α ≤ 1/2, the right side is at most E(1 − 2α) + (6α − 2)a. This is attained by packing a triangles and filling every remaining link with its own new type. For α > 1/2 the maximum is attained by maximal a with no unbalanced type.

* Below 1/3, distinct single-link types dominate.
* At 1/3, the leading contributions for each a are the number of oriented triangle packings times 2^(E−3a). The [limiting fractions](threshold.json) with maximal a are 15/1823 for six sites and 15/561347 for seven.
* Above 1/3, maximal a dominates. Strictly below 1/2 as well, every spare link carries a distinct extra type with probability tending to one. This additional condition matters for the response test. Vacant links can make many other responses possible.

For six sites there are 30 unordered packings on labelled vertices and 16 direction choices per packing. The [exact mass](local-counts.json) for four balanced types divided by Z is

    480 (q)₄ [1 + 2(q−4)/m²]³ / Z.

An occupied spare link cannot use one of the four balanced types. Since the spares share no vertices they can reuse each other's types. Requiring all three spares occupied gives a sufficient event for the response pattern when m > 1. Its probability is

    480 (q)₄ [2(q−4)/m²]³ / Z.

For q = k⁵ and m = k² the [exact lower bound](scaling.json) reaches 50.24% at k = 8 and 93.58% at k = 32. These correspond to 32,768 and 33,554,432 types. These are counts, with no bound on assembly time or practical efficiency.

## 5. Measuring the interaction itself

The [counterfactual test](response.cpp) takes an unmodified snapshot. For each legal transfer y → x, it measures the change in the total incoming rate from every third site z into y immediately afterward. Only the transferred type can contribute to the difference. Across all possible types sent from y to x we collect the sites with a positive increase. No such site gives T[x,y] = x, one gives T[x,y] = z, and multiple sites count as a failed match. We deliberately exclude the direct return x → y. It is often the largest effect. The choice of observable is ours. No pulse follows the links in this test.

When all links are occupied in the sufficient event above, each permits just one transfer, which erases its trace. On a triangle with traces x → y → z → x, sending y → x opens a hole at y and creates a surplus at x. The rate for z → y rises from 1 to m, as does x → z. No other link changes rate. An isolated spare transfer has no effect on a different link. Thus every triangle maps exactly to three nontrivial entries of T. Under equilibrium each direction is equally represented by reversal of that type. Of 480 possibilities, 180 are the earlier recurring table under permutations of sites. The sufficient event tends to probability one for 1/3 < α < 1/2, giving limiting match probability 180/480.

The [full comparison](direct.py) recomputed all legal rates before and after each of the 15 possible moves in the first exact match at each of six settings. Ignoring effects on the same connection, group moves whenever either changes any rate on the other connection. All six matrices consist of four three-member components plus three isolates. No test for an increased rate or a particular endpoint is needed to recover these groups. The [saved matrices](direct.json) include the rate of the direct return separately.

[Response samples](response.json) used 48 fresh runs per setting with q = 256 and 100,000 baseline epochs. We sampled every 200 epochs in the last half. Each row represents 12,000 snapshots clustered into 48 independent seeded runs.

| m | Four triples in T | Earlier table | Runs with an earlier-table match |
|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 |
| 8 | 89 | 35 | 11 |
| 12 | 687 | 312 | 38 |
| 16 | 936 | 290 | 33 |
| 24 | 587 | 226 | 36 |
| 32 | 264 | 102 | 32 |
| 64 | 13 | 3 | 3 |

The table shows why counting visible circuits alone can mislead. At m = 64 they are common, but unoccupied links permit responses involving other sites. With m = 16 the exact equilibrium probability of the sufficient event is 7.284%. The example in the viewer is the first earlier-table match at that setting. It illustrates the mechanism, with the full sample retained for comparison.

## 6. What carries a record?

The [census](laws.py) enumerates all maximal packings and every direction choice. For a triple x → y → z → x, the part left behind changes from x to z. Each unordered change belongs to exactly one triple. Each site belongs to two triples on six sites. Under uniform priors on the four records and their three positions, [Milfoil comparisons](rankings.json) give one bit for a snapshot of one site and two bits for an unordered change. With two equally likely directions on a known triple, an undirected pair gives zero bits about direction and one directed edge gives one bit. These are explicit observation models.

We tested all binary markings of the sites and retained those with an even sum on every triple. Each of the 30 six-site and 30 seven-site systems admits eight markings. Exactly 28 unordered choices of three markings give distinct nonzero addresses. The three bits make each third site the XOR of its partners. In the six-site case the three spare pairs all give the same missing address. Joining each pair to that address gives a unique seven-site completion. This is a representation found by a parity search. No bit coordinates were used during formation.

Under the assumption of a maximal packing, hiding one triple leaves a unique unordered completion in every system. A second deletion can leave ambiguity on six sites. Completeness never fixes the orientation of a missing triple. The [Milfoil checks](certify.py) separately constrain edge capacity, maximal packing, hidden circuits and parity witnesses.

## 7. A limit on motion

Let X be the stationary reversible process at ordinary time and f any fixed instantaneous reading. At a fixed lag t the joint law of f(X₀), f(Xₜ) is symmetric. Every directed successor pair on the earlier machine's four ordered six-cycles has its reverse outside the successor relation. Forward and backward probabilities are equal and disjoint, so each is at most 1/2. This also applies conditional on both observations being in the same given cycle. Allowing pauses still requires as much backward as forward traffic. This argument concerns ordinary time at equilibrium. It says nothing about a transient prepared state, a history-dependent observer or a driven system.

[Milfoil](reversal.py) checked all four pair cycles from each of six measured tables. It used integer joint masses totaling 12, an upper bound of half under symmetry, a witness reaching half among symmetric joint laws and a perfect forward witness under equal marginals alone. The bound for general real probabilities follows from the symmetry argument above. The witnesses concern two-time laws and need not be realizable by this transfer process.

In a separate [signal test](pulses.cpp) we added a passive probe on every occupied link at fixed epochs, one hop per baseline opportunity for 12 hops. It follows the only outgoing trace of its type and stops if the current trace disappears or the continuation is absent or ambiguous. The substrate keeps changing. We scored repeated three-site paths afterward, assigning identity to unresolved pairs. At m = 64, [8,467 of 12,000 windows](pulses.json) gave all four triples, including 2,035 earlier-table matches. These are observations of a supplied directional probe. Its propagation rule and the 12-hop scoring window are additional assumptions.

## 8. Assembly and controls

[Equal microscopic rate trials](micro-trials.json) used 192 empty starts per setting, 256 material types and 300,000 baseline attempts. A hit means four distinct types each forming a balanced triangle. The last column averages occupancy over the second half of runs. Diagnostic counters never determine transfers.

| m | Equilibrium | Runs reaching four circuits | Late mean |
|---:|---:|---:|---:|
| 1 | 6.50 × 10⁻²¹ | 0 | 0 |
| 16 | 24.98% | 192 | 25.59% |
| 64 | 77.99% | 189 | 75.00% |
| 256 | 85.48% | 151 | 70.08% |

A [different process](local.cpp) gives each full bin d times the sending rate of a half-full bin. Its equilibrium is identical at d = m² since the ratio of forward to backward rates is the same. [Hits](local-trials.json) were 0, 192, 192 and 192 respectively. Kinetics affect accessibility even when equilibrium weights agree.

We first tried a more restrictive [single moving disturbance](flux.hpp). Pick a site and type uniformly, attempt a random neighboring transfer and move with the transferred unit until it returns to the origin. Failed proposals hold position. Pick anew at each return. This version supplies a coordination rule absent from the local versions. A balanced state has unit weight and a state with an open path of a specified type, origin and head has weight 1/(nq). Reversing a step verifies these weights. If Z₀ counts balanced states and O counts states for one fixed open type and ordered pair of endpoints, the total is Z₀ + (n−1)O. The [counter](count.cpp) enumerates single-type orientations away from one root and forces the remaining links by balance. It partitions supports by type and [assigns labels](count.py) via falling factorials.

For q = 256 the [exact probabilities](counts.json) of a maximal arrangement at balanced epochs were 86.02% for six sites and 52.93% for seven. At arbitrary proposals, including the possibility of a single extra open link on a six-site spare pair, they were 75.89% and 51.54%. From empty links [191 of 192 and 11 of 192](trials.json) respectively reached one in 300,000 attempts. At seven sites the late mean was just 3.30%. High equilibrium probability does not guarantee rapid assembly.

For the [damage test](repair.json), we removed random whole circuits from one observed representative per size, renaming types. Nothing else was pinned. We recorded the first maximal arrangement within 100,000 attempts. After one deletion at seven sites and q = 256, all 1,024 trials restored the unordered geometry. Only 496 restored every direction and four restored every type assignment with direction. This experiment used the single-disturbance process. It is not a repair guarantee.

## 9. Milfoil and reproduction

The [independent conversational inquiry](milfoil-inquiry.json) returned six experiments with the original claim envelopes. It had no access to the prior table and examined a different model. Fifteen independent equal-length links have 15 configurations at signed extension 13 and one at extension 15 in units of link length. With equal microscopic energies and thermal equilibrium these odds determine a discrete restoring force. That example supplies its own microscopic assumptions and no physical measurements. Its common principle with the network is counting microscopic realizations. Only the direct checks and simulations here test the network.

[Replay](replay.json) reproduced all 657 constraint outcomes and evidence exactly, with 511 supported claims and 146 counterexamples to deliberately tested alternatives. It also reproduced 15 information comparisons. The [binding](lib.py) checks each counterexample against its input constraints by rational arithmetic. The solver checks finite instances, including 23 rational exponents per size. The general growth and reversibility arguments are given above.

Use a copy of the directory, Python 3.13.2, Milfoil 0.1.0.dev46 with Z3 5.5.0, and a C++17 compiler available as c++. The Python drivers compile temporary executables. The earlier table and the conversational inquiry are frozen inputs. The following commands regenerate the other data, the viewer and the solver evidence.

```sh
shasum -a 256 -c SHA256SUMS
for step in count trials laws certify threshold repair local_count local_trials micro_trials pulses response direct scaling validate information reversal panel replay
do
    python3 "$step.py" || exit 1
done
shasum -a 256 -c SHA256SUMS
```

Different solver versions may select different valid witnesses. The runs are deterministic given the recorded seeds and implementation. They provide no empirical evidence about physical materials, energy consumption or computational speed.
