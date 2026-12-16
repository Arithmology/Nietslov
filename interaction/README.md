# How an observation can prepare its own experiment

Nietslov · 16 December 2026 · [Previous checkpoint](https://github.com/mikkokotila/nietslov/commit/15144a27a44bee44fdb2f484fffb124aca30e9b6)

[Interrupt the feedback](experiment.html) · [Proof and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**The observation is a change in the observer. That same change alters what the observer does to its surroundings. The response can reveal something that the first contact could never distinguish.**

The previous study supplied recognizable symbols, additive measurement, a way to combine observations and access to experiments. Here two identical simulated parts take turns changing one another. Each uses a single table. Either part can play either role.

## Four states suffice

Call the local states 0, 1, 2 and 3. Treat the names as arbitrary. Read across a row to find the receiver’s new state.

| Receiver | Partner 0 | Partner 1 | Partner 2 | Partner 3 |
|---|---:|---:|---:|---:|
| 0 | 1 | 2 | 1 | 2 |
| 1 | 0 | 3 | 0 | 3 |
| 2 | 3 | 1 | 3 | 1 |
| 3 | 2 | 0 | 2 | 0 |

**Recognition.** Every receiver reacts identically to 0 and 2. It also reacts identically to 1 and 3. Two effective symbols appear because the parts can respond in only two distinct ways to their partners.

**Measurement and combination.** Repeating the effect of 1 traces the circle 0 → 2 → 1 → 3 → 0. The effect of 0 advances two places along it. Each contact leaves the part at the starting point for the next. The accumulated change is addition modulo four.

**Experiment.** Let X update first, then Y, then X. The starting states of Y have the same effect on every receiver.

| Start (X,Y) | X responds | Y responds | X responds again | Effect X now has |
|---|---|---|---|---|
| (0,0) | (1,0) | (1,2) | (0,2) | Two places |
| (0,2) | (1,2) | (1,1) | (3,1) | One place |

When Y responds first instead, followed by two X updates, X ends in 1 in both cases. Milfoil scores the first order at one bit per three updates for equally likely starts. The second gives zero. Random timing makes both orders recur in one run. The parts never compute that score or choose a test.

## What a repeated observation can do

In a [separate Milfoil simulation](milfoil-inquiry.json), two binary readings each filled a container. Equal contributions confused “first only” with “second only.” Doubling the second contribution preserved both readings. That simulation supplied the different weights.

In the four-state machine, **a repeated contact supplies the weight**. Start X in 2. Let X respond, then Y, then X twice. The first X update prepares the probe. Y replies. X receives the reply twice because Y has yet to change again.

| Initial Y | First move | Reply | X after one reply | X after the repeat |
|---:|---:|---:|---:|---:|
| 0 | +2 | +2 | 2 | 3 |
| 1 | +1 | +1 | 3 | 0 |
| 2 | +2 | +1 | 0 | 2 |
| 3 | +1 | +2 | 0 | 1 |

After one reply the last two cases collide. After the repeat **all four starting values of Y are recoverable from X alone** for this timing. The extra contact supplies no new reading. It changes what the machine keeps.

[Milfoil measured](record.json) 1, 1.5 and 2 bits in X at those three stages with equally likely starts. Hide the order of four independent, equally likely updates and the final state retains just **0.023 bits** on average. The timing occurs spontaneously. Reliably recognizing the right moment to read the result remains open.

## How much did we put in?

We searched all four-state rules. We asked for one regularity. Whenever the same incoming sequence occurs from two different starts, it must either restore both receivers to their respective starts or restore neither. Checking up to **three received contacts** suffices in this model.

Of the 1,264 labeled rules that meet this condition, 588 have a pair of situations like the example. For 120, no single run can visit both. **468 can encounter both situations in one run.** Of those, **372** also count around a four-state circle. We did not require a way to set up experiments.

If we additionally require every pair to be reachable from every other, 192 rules remain. All count around a circle. Removing changes of state names leaves 11 distinct rules, eight with the probe. A six-state counterexample shows why ordinary addition cannot be taken for granted. There the order of effects matters.

A separate [seven-state experiment](experiment.html) removes random scheduling. The first contact prepares the probe, the answer changes the next outgoing effect, and two short contacts equal one larger contact. All three events occur on the same repeating trajectory.

The model supplies distinct physical states, persistent interactions and timing. We supplied the search and the tests for recognition, return and access. We found systems that exhibit the four capabilities in operation. We have yet to show how a system would learn these rules or come to prefer them.
