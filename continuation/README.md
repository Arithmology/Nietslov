# What continues when a decoder fails?

Nietslov · 17 December 2026 · [Try the experiment](experiment.html) · [Derivation and reproduction](METHOD.md) · [Milfoil evidence](replay.json)

**The difference that makes the old answer wrong can already be doing the next computation.**

The [previous learner](https://github.com/mikkokotila/nietslov/blob/0945bb967c8c7f45c3a61b2cbb65f6ef5a6d5472/recognition/machine.py) checked a prediction, appended an unexpected response and started again. Someone had to put those actions together. Here we removed that handoff in a running six-site experiment. The network never asks whether a prediction has failed.

## The first difference drives the second

In network 954 the activity of A, B and C is identical. F is the average of B and D. Two values describe all six sites.

Cut the wire from A to E. A loses an inhibitory input. A and B begin to differ. Call that difference d. Let r measure the second departure, B + D − 2F. The network's existing equations give

~~~text
d′ = BE − (1 + B + F)d
r′ = Dd − (1 + A + B)r
~~~

At the cut both differences are zero. The first has a positive slope. The second has zero slope, yet its slope immediately begins to increase because D multiplies the first difference. No site computes an error or sends a request. The two equations are what we see when we subtract the original site equations.

Four values now suffice. C equals B and E + F equals A + D. Under the conditions in the proof, every interval of motion after the cut, however short, requires all four. This is a statement about exact functions. It does not imply that a noisy instrument can resolve the fourth direction immediately.

## Can a machine use the resulting description?

We stored the actual running numbers in factored form. The decoder is one factor of the state. Every update uses those factors and writes its result in the same format. There is no failure branch, repair function or command to restart. In the example the number of independent values changed from **two to three to four** on successive updates. Removing the factoring entirely preserved every site value.

We tested all 112 connected six-site networks in the earlier study and changed each of their 15 possible wires once. The existing description remained adequate in 417 cases. In the other 1,263 the computation took at most three updates to express all the additional distinctions. The resulting decoders then ran 322,560 fresh site readings with zero disagreement. In 612 of the 1,680 cases the new decoder needed all six coordinates.

The two tests answer different questions. The continuous motion needs only an ordinary constant drive. The discrete implementation uses exact arithmetic rich enough for one snapshot to carry several independent values. With a rational drive alone the same snapshot method recovered only 5 of the 112 original decoders. The factored implementation still needs access to the current interactions.

## Where autonomy ends

When we changed an actual stored coefficient from ½ to ⅓, the machine kept running. Within three updates every site differed from the undamaged run. Nothing in the current values told it which past we intended. Restoring a wire also left distinctions created during its absence.

The [separate Milfoil inquiry](milfoil-inquiry.json) found that without a law of succession, an occurrence is compatible with both stopping and continuing. Our example already has a law of motion. The contribution here is narrower and testable. **One ordinary operation can both invalidate a description and produce the state from which a new description follows.** The law of motion, the representation of numbers and access to the affected signals remain assumptions.

This is a local research prototype. It does not change the earlier standalone learner or establish autonomous recovery for arbitrary decoders.
