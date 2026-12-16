# How the interpretations were obtained

[Findings](README.md) · [Interactive experiment](experiment.html) · [Evidence index](replay.json)

All inputs are synthetic. The behavior and assembly probes were implemented in a simulator. There was no hardware experiment.

## 1. What the learner sees

The starting population is the [previous four-state replacement experiment](https://github.com/mikkokotila/nietslov/tree/85e70681a557e82bcc941707020d36b4a8ba9738/compression). Its 64 examples are frozen in [examples.json](examples.json). Before removing field labels, the experimenter replaces each distinct pair of field and symbol by an opaque token. Thus two equal-looking entries from different fields have different identities. We supply the ability to recognize a particular setting across examples. This is stronger than seeing eight unlabeled repeated values from a common four-symbol alphabet. Order within each bag is erased.

[worlds.py](worlds.py) builds the blinded data and the two probes. [space.py](space.py) receives only sets of tokens. [learn.py](learn.py) receives these sets and functions returning individual yes or no answers. The physical key appears in the [audit](evaluation.json) for verification. The scoring oracle works from the local rules and tests the actual joint states. It never uses the learner's predicted list. For clarity the two capabilities are distinct.

- **Assembly.** Can two settings be installed together before any requirement on behavior? In the apparatus this holds precisely when they occupy distinct slots. The learner receives a bit, without the two slot names.
- **Behavior.** Does this complete candidate assemble, settle uniquely at either held input, and admit no global rest in the previous three-cell ring? The learner does not receive separate answers to those questions. Here the two unchanged neighbors have the original update rows (1,2,2,0) and (0,0,3,0). Each cell sends the high bit of its state. We check all four isolated starts and all 64 joint states as needed. This is an exact property oracle for this finite model, stronger than observing a short trajectory.

The behavior routine has no access to the assembly results. Both work from the same raw observations. All predictions concern tokens that appeared at least once. Four of the physical table settings never appear in working machines. The observed vocabulary cannot disclose their names or even their existence.

**If common identities disappear.** Suppose the only input is a bare set of example IDs, each with eight distinct symbols that cannot be recognized again. Every permutation of examples preserves these observations. A deterministic equivalence relation on examples that respects all such renamings has just two possibilities. Either it relates no distinct pair or, by mapping any related pair to any other distinct pair, it relates every pair. A machine can return the whole family of alternative partitions, but the data cannot select one intermediate partition without more structure. This is a symmetry argument for this input model, not an impossibility theorem about all machine discovery.

## 2. Derive a space of questions

Write A for the binary incidence matrix of the examples, one column per distinct token. Subtract the first row from all the others to form D. The initial hypothesis about an observation is that every token contributes some nonnegative quantity. The machine initially knows neither the weights nor the total.

All nonnegative conserved measurements are exactly the cone of vectors w with Dw = 0 and w ≥ 0. Because each token occurs, every nonzero w in this cone has a strictly positive common total. Normalize that total to one when comparing measurements. This leaves an entire convex set of interpretations.

We use rational elimination and an implementation of the [double description method](https://www.researchgate.net/publication/220800640_Double_description_method_revisited). First express the nullspace in free coordinates and impose positivity on those coordinates. For the next coordinate keep all nonnegative rays, and pair a positive ray p with a negative ray q to add pⱼq − qⱼp on the boundary. These vectors generate the intersection, since negative contributions in any feasible combination can be matched to positive ones. Retain the rays of minimal nonempty support among the constrained coordinates. Those coordinates include the free coordinates, so the projection is injective. A ray with a strictly smaller feasible support inside its support is decomposable by subtracting a small multiple of the smaller vector. Conversely a decomposition of a minimal support into distinct directions would give a still smaller support by subtraction. Integer scaling and rational rank checks avoid numerical thresholds.

For the loop the nullspace dimension was ten. There are twelve extreme rays. Each is a binary indicator with common total one. A support of this kind describes a question whose possible answers are tokens. Every record answers the question exactly once. Several questions can share tokens. Related mathematical structures occur in the [test-space formulation of probabilistic models](https://pmc.ncbi.nlm.nih.gov/articles/PMC7512742/). No physical interpretation from that literature is assumed.

A complete grouping here is a partition of the observed tokens into exact-one questions. The machine solves another incidence problem, requiring each token to belong to exactly one selected question. This operational definition identifies what counts as an interpretation in the grouping experiment. It does not enumerate every possible semantics. Milfoil independently checked that no exact-one questions or groupings were omitted. It also recovered all 40 normalized ray weights across the three experiments from their inferred supports. [Observations](observations.json) · [Questions and groups](learned.json) · [Solver records](space-checks.json)

## 3. Distinguish the groupings

All four loop groupings have eight questions. Their numbers of unrestricted answer combinations are 11,664, 15,552, 15,552 and 20,736, computed by multiplying the numbers of alternatives in each question. The actual grouping of the observed tokens is the largest of the four by this measure. These counts ignore cross-question constraints. They are neither code lengths nor counts of working machines.

The twelve laws hold on every one of the 1,024 working machines and span the full ten-dimensional space already inferred from 64 examples. Adding the remaining positive examples therefore cannot change the conserved space. All four partitions survive.

We give each surviving grouping equal prior probability and each binary probe equal cost. These are comparison conventions. Milfoil's investigate operation ranks all discriminating pairs by expected information per probe. It considers 32, then 16. The selected questions each yield one bit. The first affirmative answer leaves groupings B and D. The second leaves D. Two binary answers are necessary in the worst case to resolve four alternatives. Assembly interventions can produce combinations excluded from every working example. That is why they add information. [Probe requests, rankings and answers](probes.json)

## 4. Infer what can vary independently

The dual calculation also has a constructive direction. Enumerate all binary rows satisfying the twelve learned totals. There are 2,916. Two explicit extrapolation assumptions guide the next stage.

1. Unseen working machines respect the observed conservation laws on this vocabulary.
2. There is a nontrivial split into two independently selectable parts. The algorithm tries every possible split consistent with the laws. A real product of more than two factors would also admit binary splits.

To see why the search is complete under these assumptions, consider any nonnegative conserved weight on a true product. Hold one part fixed and vary the other. The total contributed by the varying part must be constant. Consequently a ray crossing the split would decompose into two conserved nonnegative weights. An extreme ray cannot cross. Joining tokens in each extreme support produces six inseparable blocks. There are (2⁶ − 2)/2 = 31 possible cuts.

The learner recombines observed fragments across each cut. A rejected recombination rules out every cut across which that candidate was formed from two observed records. Probe order is a heuristic chosen during exploration. It favors candidates that test many cuts and contain previously unseen pairs, then triples, of otherwise frequent symbols. This prioritization does anticipate low-order interactions. It does not affect the soundness of any rejection or impose a maximum order on later refinement. Four rejections suffice on the main sample. [certify.py](certify.py) verifies the source fragments for each rejected cut and asks Milfoil whether any competing cut survives.

The remaining split has 54 possible parts on each side under the additive laws. The sample contains 28 different parts on one side and 26 on the other. Holding the opposite part at a known working setting requires (54 − 28) + (54 − 26) = 54 further trials. Ten succeed. There are now 32 confirmed parts on each side. Their product predicts 1,024 complete records. [experiment.py](experiment.py) freezes those predictions before comparing them to the reference population. Of 1,024 working records, 64 were supplied, ten were found directly in the trials, and 950 were inferred. [Predictions](predicted.json) · [Outcomes](evaluation.json)

The 32 other sample seeds and token permutations all recovered the exact full family. The median number of behavior trials was 58.5. These are repeat runs on the same population. The sample size and scoring heuristic were explored before replication. No information-theoretic minimum is claimed for the behavior trial count. [Replication records](replicas.json)

**A genuine limit.** Take the predicted population and delete the untested machine listed in the counterexample field of evaluation.json. Every observation and probe in the transcript still has the same answer. The modified population violates the independent product assumption. More generally, 2,794 candidates in the additive space were never queried or observed. Without additional structure any subset of these can be labeled working consistently with the binary transcript.

## 5. Discover the required interaction order

[refine.py](refine.py) uses the positively observed local parts, the split and the probe transcript. It does not use a hidden truth table to fit the exclusions. For each remaining local failure, start with single tokens. Look for fragments present in a failure and absent from every confirmed positive part. Remove the failures they explain. Increase fragment size and repeat until none remain. This is a supplied operation for constructing new observations, with no supplied terminal size.

The procedure finds ten pairs and eight triples. Every proper subset of each forbidden fragment occurs in a working example. Each fragment has at least one private rejection that satisfies the other 17 exclusions. Thus the list is irredundant. It is not a claim about the shortest formula in every mathematical language.

**A stronger lower bound.** There are four rejected parts on each side that survive every pair exclusion. For each of these eight, Milfoil found seven accepted parts with coefficients +1 or −1 reproducing every moment up to degree two, including the constant one. For example, fix symbol 6. Choose one member of each of the pairs (0,4), (5,24), (7,10). The choice (0,5,7) fails. The other seven work. For a polynomial P of degree at most two in the token indicators, the third mixed difference on this cube vanishes. Calling the failing corner 000 gives

~~~text
P(000) = P(100) + P(010) + P(001)
       − P(110) − P(101) − P(011) + P(111).
~~~

For a full record take the product of the signed combinations on each side, using a unit coefficient for a part that already works. The factors' coefficients each sum to one. All constant terms, individual symbols, same-side pairs and cross-side pairs are reproduced. The resulting signed combination uses only working machines. Thus *every* quadratic equality valid on all working machines also holds on all 272 residual errors. The eight explicit triple indicators show that cubic equalities suffice. A linear inequality such as x₀ + x₅ + x₇ ≤ 2 can express an exclusion too. The degree bound is for polynomial equalities in the original binary indicators. [Joint observations](joint.json) · [Rational witnesses](degree-checks.json)

## 6. Unrelated populations

We removed the meanings of all tokens by permutation and used the same cone and binary enumeration. No independence search or behavior queries were used in these controls.

- **Permutations.** Each token secretly means one item at one position. Forty-eight sampled permutations of six items yield twelve exact-one questions and two partitions, by item and by position. The learned equations generate exactly all 720 permutations.
- **Pairings.** Each token secretly means one edge between eight objects. Thirty-two perfect matchings yield sixteen extreme rays. Eight are incidence indicators for the edges meeting one object. Eight put weight one third on the 21 edges avoiding one object. Every matching uses three such edges. The eight unit questions overlap and have no disjoint cover of all 28 symbols. They nevertheless recover all 105 perfect matchings.

These examples show what the supplied representation can express and where a disjoint list of variables is too restrictive. They do not establish completeness for arbitrary types of data.

## Reproduction

The local run used Python 3.13, SymPy 1.14.0, Milfoil 0.1.0.dev42 and Z3 5.5.0. In a copy of this folder with the same Python packages, run

~~~sh
python3 experiment.py
python3 certify.py
python3 refine.py
python3 replicate.py
python3 panel.py
python3 replay.py
~~~

[The replay](replay.json) reproduced 60 Milfoil solver records exactly. Twelve propositions were supported. The 48 deliberately negative existence claims yielded 40 measurement witnesses and eight signed interpolation witnesses. [lib.py](lib.py) checks every solver assignment using rational arithmetic. The two main Milfoil investigation rankings were also replayed exactly. The reconstruction search, induction, enumeration and proof of the degree bound are separate from solver evidence. External references were consulted on 16 December 2026.

The separate Milfoil chat inquiry encountered a dependency path error. After restarting it with the installed runtime, the worker stopped after five minutes without provider activity. It returned no completed answer. All reported Milfoil results above come from the standalone solver and investigation interfaces.
