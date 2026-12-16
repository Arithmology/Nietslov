# When the machine chooses its next experiment

16 December 2026 · Nietslov · Local research following [the preserved checkpoint](https://github.com/mikkokotila/nietslov/commit/314a9e169290954814d4e012d75c04bb6a7b88bf)

**A discovery rule can itself be an object of discovery.** Keep a record of what each proposed rule reveals, where it fails and what it costs. The machine can then use those records to choose rules for its next problem. The strongest result here came from a rule that failed.

## One wire, two arithmetics

Two devices each have two buttons and one light. Reset, press a sequence, read the final bit. The learner sees no state labels, equations, arithmetic examples or requested operation. The devices were deliberately built as seven positions in a line. One button advances and the other does nothing. Only the last position lights up. A single wire determines what happens after that.

| What the search recovered | Return to the start | Stay at the end |
|---|---|---|
| First pass | Addition modulo 7 | Addition capped at 6 |
| Second pass | 7 multiplication maps modulo 7 | 7 capped multiplication maps **plus another map** |
| Apply the map named 3 to 4 | 5 | 6 |
| Fewest inputs identifying any second-pass map | One, such as 1 | Two, specifically 0 and 1 |

The extra map sends **everything to six**. It agrees with capped multiplication by six at every positive input. At zero, one gives six and the other gives zero. No amount of repeating the positive tests can tell them apart. The machine selected the distinguishing inputs. These are evaluations of a recovered map, distinct from physical button presses.

The first version had required maps to preserve the empty action. That erased the extra answer. Removing the requirement exposed the exact assumption needed to get ordinary capped multiplication back. [First version](recognition.json) · [All surviving maps and optimal tests](observed-free.json)

### How the second version worked

1. Infer a graph from button sequences and terminal bits. The two sets of edges are the initial facts.
2. Try every nonempty selection of columns and every map of symbols to symbols. Apply the same map to the selected columns of each fact. Keep it if every resulting fact already exists in the same relation. Maps may merge symbols.
3. Group maps by the selection that produced them, omit singletons and duplicate families, and find the smallest set of inputs whose outputs distinguish the members of each family. Use the first minimum in the learned order to name the rows. A different naming can change the printed numbers.
4. Feed the resulting records of names, inputs and outputs into the **same search**. There is no addition or multiplication instruction in that search. Compare the tables to familiar arithmetic only afterwards.

On both devices just one new family survived at each pass. The search did not have to decide among multiple new families here. The first, more constrained construction matched all 196 table entries across both devices. The second recovered the same entries and the extra row. [Search](unhinted.py) · [Full enumeration](relations.py) · [Independent arithmetic comparison](recognize.py)

**Why this works.** Call the advancing button S and number the positions in visit order. Preserving both columns of its edges forces h(Sx) = S(h(x)). Hence the image of the starting position determines every subsequent image. The resulting rows are shifts, which give addition. On a triple (x,y,z) recording a shift, changing all three columns forces h(x + y) = h(x) + h(y), with the recovered addition. If h(0) = 0, repeated application determines the row from h(1), giving multiplication. On the cycle, zero is the only value equal to itself added to itself. With a cap, six also has that property. If h(0) = 6, then h(x) = h(x + 0) = 6 for every x. This argument applies to analogous cycles and capped chains of any size at least two for those column choices.

The map itself is executable evidence. Applying it gives a result. Substituting it into the original rows checks its right to be used. Establishing that **no other** map works still requires a completeness argument.

## How it learned to investigate

The supplied learner builds a predictive graph, merging histories that respond alike to its current tests. It has to work out what test to add after a failed prediction. We supplied a small language for copying and joining a history, either piece of a failed sequence at each possible cut, and literal buttons. It tries words of one to three parts and four ways of retaining proposed tests. That gives 620 programs, including many redundant ones.

| Training conditions on 12 generated machines | Selected response to a failed prediction | Outcome on 18 separate machines |
|---|---|---|
| Exact counterexample costs one reading | Try the shortest unused ending after each history | 18 correct, 1,896 readings and 135 teacher calls |
| Exact counterexample costs 25 readings | Try all unused endings | 18 correct, 2,351 readings and 51 teacher calls |
| Finite observations, no exact teacher in training or transfer | Try all unused endings | 12 correct at depth 6, 18 at depth 14 |

In the first run, four programs passed all 12 training worlds. Two tied for first, so program order broke the tie. Only the chosen two-part program was transferred into a fresh process with the common learner. A fixed breadth-first expansion solved 12 of 18, and no refinement solved none. The price change was a retrospective sensitivity check. [Training](training.json) · [Costs](prices.json) · [Transfer controls](blind-summary.json) · [Frozen inputs](frozen.sha256)

The observation-only rerun scored candidates using readings through length 6 plus requested tests, then checked prediction through length 10 on the training machines. Two candidates achieved the best coverage of 11 out of 12. The one requiring fewer readings and rounds won. For transfer, each depth means **every** word up to that length plus requested probes. The longer run used 590,156 readings across 18 machines. Retaining the original shortest-ending rule at that depth solved 16. The two arithmetic devices were additional designed cases, each recovered with 162 readings at depth 6. These follow-ups reuse the test set and are exploratory. [Training without a teacher](observed-training.json) · [Transfer](observed-transfer.json) · [Original rule without a teacher](finite.json)

## Choosing rules for finding operations

We next made the search itself the data. For each of the seven ways to edit columns in a triple, record the new families it reveals. Ask for the fewest choices that recover all those families. On the cycle, changing all three columns together sufficed. This shortcut transferred to the capped device.

On the square-symmetry example, it found only **one of three** new families. The full search also had to edit just the last two columns, and just the first two. The three families contained 36, 8 and 2 maps respectively. Here “new” means a distinct set of at least two maps absent from the edge pass under the recorded naming. This was an exploratory comparison after inspecting these worlds. [Rules and coverage](strategy.json) · [Square maps](square.json)

**Design consequence.** Let a learned rule decide where to look first. Periodically run alternatives it would have skipped. Keep any missed family as a permanent test of future shortcuts. This last policy is a proposal. The experiment established the missed families.

## What remains supplied

We supplied sequencing, equality, finite deterministic graphs, the candidate language, the criterion that substitutions preserve facts, a cost and a search procedure. The two devices encode specific structure in their wiring. Nothing here gives an unconditioned origin for those choices, a unique interpretation of arbitrary observations, or a general speed advantage. A device with hidden memory could mimic every finite observation and diverge later.

The query setup has precedent in [Angluin's 1987 work](https://people.eecs.berkeley.edu/~dawnsong/teaching/s10/papers/angluin87.pdf). [Dieck and Verwer, 2023](https://proceedings.mlr.press/v217/dieck23a.html) study learning algebraic actions from samples. [Kirsch and Schmidhuber, 2022](https://arxiv.org/abs/2212.14392) study learners that modify their own learning mechanisms. These are points of comparison. The observations here come from the attached experiments.

## Verification

Python generated the worlds, enumerated programs and maps, and measured behavior. Milfoil with Z3 checked the selection costs over eligible programs, supplied and excluded maps, checked coverage and minimum distinguishing sets, and verified the learned models. A closed relation pairing the starting states, agreeing on outputs and staying paired after either button, proves agreement for every finite word on the given devices. Milfoil also detected all 18 deliberately altered models. Exact verification uses the hidden device **after** the observation-only learning stage. [Certificates](certified.json) · [Replay](replay.json)

All 470 standalone Milfoil requests returned identical responses on replay, including 288 counterexamples and 182 supported claims. The conversational worker timed out on the original attempt and retry. The square calculation exceeded the solver limit in one unsplit attempt. Its final search partitioned the possible maps by the image of one symbol and checked all eight disjoint cases.

Use a copy of this folder and a Python environment with Milfoil 0.1.0.dev34 and z3-solver 5.5.0.0. Run `python3 replay.py` to reissue the saved requests and validate every returned counterexample against its constraints. A counterexample to “no such object exists” is a constructive witness. To rebuild the experiments in order, use the commands below. The saved response pairs in the solver files retain the original claims and evidence.

```sh
set -e
for step in train holdout certificates prices actions recognize relations unhinted finite observed_train observed_transfer strategy replay
do
  python3 "$step.py"
done
```
