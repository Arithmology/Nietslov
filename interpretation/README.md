# How a machine can discover a space of interpretations

Nietslov · 16 December 2026 · Local study following [the proof checkpoint](https://github.com/mikkokotila/nietslov/commit/85e70681a557e82bcc941707020d36b4a8ba9738)

[Try the two experiments](experiment.html) · [Derivation and reproduction](METHOD.md) · [Milfoil evidence](replay.json)

**Let the machine discover what could count as a variable. Then let it choose an experiment on which the possible interpretations disagree.** When every interpretation it has still admits a failure, it can look for a new question that distinguishes the failure from every success.

## A variable appeared before anyone named it

The previous search knew it was decoding two maps on four states. This time the learner saw 64 unordered bags of anonymous symbols. A symbol could be recognized when it reappeared. There were no column boundaries, input names, state labels or programs to decode.

We asked which nonnegative weights could be assigned to the symbols so that the total never changed between examples. Every such weighting could be built by adding scaled copies of twelve basic patterns. Each happened to put weight one on a subset of symbols and zero everywhere else. Every example contained exactly one member of each subset.

A subset like this can serve as a question. Its members are the possible answers. The learner found four ways to group all 28 observed symbols into eight such questions without overlap. Every grouping fit **all 1,024 working machines**, including the ones it had never seen. Choosing the grouping with the fewest possible combinations would have selected the wrong physical layout.

Milfoil ranked experiments that could break the tie. Could symbols 1 and 5 be installed together, before running the machine? Yes. Two groupings were eliminated. Could 8 and 17 be installed together? Yes. One grouping remained. It recovered which of the observed symbols belonged to each physical slot. The four settings absent from all working examples remained invisible.

## A question the original description could never answer

The first laws admitted 2,916 combinations. Only 1,024 worked. To close that gap, the machine recombined fragments and tested the resulting machines in the original simulated loop. The probes returned only success or failure.

Four rejections ruled out 30 of 31 possible independent splits. After 54 more tests, the machine could reconstruct both parts separately. It generated all 1,024 working machines without extras. **950 of those successes had never appeared in training or testing.** The 58 behavior tests were separate from the two assembly tests. The behavior learner had no access to the recovered slot layout.

The small experiments also supplied a reason to expand the questions. Ten forbidden pairs reduced 2,916 candidates to 1,296. The remaining 272 errors survived **every quadratic equality** in the original symbol indicators that held for all working machines. Milfoil found exact arithmetic witnesses. Eight new tests asking whether three particular symbols were present together eliminated the remaining errors. Every pair inside each triple occurred in a working machine.

This is a way to discover a missing distinction. Find a failure that the current descriptions provably cannot separate from successes. Build the smallest joint observation that separates it. The limit depends on the language. A linear inequality can also forbid a triple.

## Does the method assume the world has slots?

| Anonymous records | Examples | Possible complete groupings | Reconstructed records | Extra behavior probes |
|---|---:|---:|---:|---:|
| Original machine | 64 | 4 | 1,024 of 1,024 | 58 |
| Permutations of six items | 48 | 2 | 720 of 720 | 0 |
| Pairings of eight items | 32 | 0 | 105 of 105 | 0 |

In the last case the questions overlap. Each edge answers a question about each of its two endpoints. There is no way to assign every edge to exactly one of the discovered questions. The machine could still describe every possible pairing. The same procedure recovered the original machine family in 32 additional trials using between 53 and 115 behavior probes.

## What remains supplied

We specified recognizable symbols, example boundaries, addition, the ability to form joint observations, and access to a simulator. We chose to look for conserved totals and to test whether independently replaceable parts existed. The program discovered the particular questions, the alternative groupings, the split, the probes and the order of interactions needed in this representation.

If we also erased every link between occurrences of a symbol, an unordered eight-symbol example would look exactly like every other one. The shared identities carry real information.

No finite transcript uniquely determines every possible world. Removing one untested working machine would preserve every answer we obtained. The structural assumptions are what let the machine generalize. The result is a way for experience to determine and enlarge a space of interpretations within a stated method of inquiry.
