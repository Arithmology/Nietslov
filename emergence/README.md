# When the loop supplies its own requirement

Nietslov · 16 December 2026 · Local study following [the recognition checkpoint](https://github.com/mikkokotila/nietslov/commit/6b81c355300999a73da1238e4d4394d3b303fc75)

[Try the loop and the full population](experiment.html) · [Proof, controls and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**An interaction can produce the conditions for the next interaction.** In a closed loop, changing what one component eventually does can make it possible for every component to come to rest. The consequence that keeps returning can then be determined by the connections themselves. No component needs to remember the original machine or compare itself with a specification.

There is a limit to this answer. We can derive what continuing interaction requires. We have no derivation of why a machine should prefer continuing to stopping.

## Let every replacement run

Three cells pass a bit around a ring. Each has four internal states. A visit to one cell updates its state from its current state and its incoming bit. We ran every one of the 65,536 possible update tables for cell A from all 64 joint states, under two wirings. We classified long-run behavior first. No table received a score, a reference answer or instructions to repair anything.

In 4,096 of the tables, each held input eventually brings the cell to one definite internal state regardless of its start. This is the family where we can isolate what the connections cause. The other cells have this property too.

| A’s eventual response | Tables | Keep moving with original wiring | Keep moving after reversing B’s input |
|---|---:|---:|---:|
| Always 0 | 1,024 | 0 | 0 |
| Copy | 1,024 | 0 | 1,024 |
| Invert | 1,024 | 1,024 | 0 |
| Always 1 | 1,024 | 0 | 0 |

All 4,096 machines can keep receiving visits forever. With independent uniform visits, every actual change after some finite time occurs in the 1,024 that share a single response. **One can read the requirement off the activity that remains.** We did not remove the other machines.

There is a finite demonstration. Visit A three times, B three times, C three times and A three times. From any start, all 196,608 incompatible table and state pairs are now at rest. All 65,536 compatible pairs can still change. No sequence of eleven visits suffices. Random visits eventually contain this particular sequence with probability one. [All counts](replacement.json) · [Shortest sequence and witnesses](sweep.json)

## The surrounding circuit writes the constraint

Let a cell settle to output g(a) under input a. Let H carry its output back through the rest of the settled loop. A completely quiet configuration exists exactly when some a satisfies

**H(g(a)) = a.**

In the original wiring H returns the bit unchanged. To rule out rest for every start, g must therefore invert it. Reverse one connection and g must copy it. Milfoil recovered both answers from the possible resting configurations without receiving a reference table. [Checks](necessity.json)

That argument forces much less than preserving every interaction. Of the 1,024 alternatives in the first loop, 81 differ from the original in all eight entries under the same state labels. Some produce extra pulses. A particular replacement shortens the cycle from twelve changes to ten. Conversely, preventing a single internal change that leaves the immediate output untouched can bring the entire loop to rest.

## Where the result breaks

- **Three signals.** If the return path is the identity, adding one or subtracting one modulo three both preclude rest. They disagree everywhere. [All two- and three-signal return paths](return.json)
- **An independent oscillator.** Of the full 65,536 tables, 6,561 keep changing in both wirings from every start. Every one lacks any fixed internal state at either held input. The surrounding circuit can no longer explain the persistence.
- **The previous clock.** Erasing every pulse in the seven-symbol device left all 52 original cycles intact under direct feedback. Its response changed from 77 starts. Continued operation alone does not compel preservation of the pulse. [Clock audit](clock/summary.json)
- **Memory.** A separate six-site system spends 98.51% of its long run alternating under weak noise. After a million updates the best possible inference of its initial phase from its entire current state succeeds only 50.017% of the time with equal prior odds. [Memory bounds](phase.json)

The study supplies the local physics, the connections and the availability of further updates. We chose to examine continuing changes. The model contains no mechanism that favors continued activity, adopts a new table or refuses to stop. What emerges is a specific constraint on ongoing interaction, conditional on that interaction occurring.
