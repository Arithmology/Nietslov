# One order can build a machine and prove its behavior

Nietslov · 16 December 2026 · A local experiment after [the emergence checkpoint](https://github.com/mikkokotila/nietslov/commit/5b062ad753ae8feec138a0424b6774080dd26855)

[Try the counterexample](experiment.html) · [Proof and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**The most useful compression was a list of four states in order.** Read it as a constructor and it specifies which moves the machine can make. Read it as a proof and the position in that same list bounds the number of moves left. We recovered these orders from examples of working machines.

## What the proof lets us do

Hold one input fixed. Consider the order **2, 3, 1, 0**. At 2, stay there. Everywhere else, choose *any* state to the left. From 0 the choices are 1, 2 and 3. From 1 they are 2 and 3. From 3 the only choice is 2.

This one order generates six different fixed rules. It also permits a machine to change its mind at every visit, even in response to its entire history. Every change lowers its position. From any start it reaches 2 in at most three visits. No simulation or additional test is needed to conclude this for a new sequence of legal moves.

Why does a shared proof matter? On the same held input, rule A sends 0 to 1 and then 2. Rule B sends 1 to 0 and then 2. Both reach 2 from all four starts. Alternate them from 0, and the machine goes **0 → 1 → 0 → 1 → …**. In the actual three-cell loop from the last study, the signals on every wire can now remain frozen. Each rule worked on its own.

The shared order proves something that even a complete catalogue of individual convergence results leaves undecided. It tells us **which constructions can be freely combined**.

## What the machine recovered

The previous study found 1,024 tables that settle to a unique internal state under either held input and keep the original feedback loop active. We gave the search 64 of these tables. We shuffled the eight columns and independently renamed the four symbols in each column. The search received no wiring, state names, input labels, reference outputs or examples of failure.

We supplied a restricted question. Can the columns be decoded into finite maps whose cycles have a common pattern? The search examined 23,224,320 candidate groups and decodings. Exactly two groups fit, covering disjoint halves of each record. Each decoded map had one fixed point and no other cycle. The machine inferred which positions could be that fixed point, then generated the entire implied family.

It recovered **all 960 withheld tables and zero extras**. On 32 further samples with independent scramblings, 64 examples sufficed every time. With 32 examples it declined to choose among competing interpretations in nine trials. The examples came from one synthetic family. Uniqueness is relative to the supplied search.

We then asked which entries could vary independently. The largest sets under inclusion gave exactly twelve orders per input. Each pair of orders generates 36 tables. Their overlaps cover all 1,024, and 144 such sets are necessary when every entry must remain freely selectable. The same order that describes a set proves convergence even under arbitrary switching within it.

## A numerical consequence

Give the four positions numerical values. The first retains its value. Replace each other value simultaneously by any weighted sum of earlier positions, with weights summing to one. The weights may change at each step and may be negative.

After three rounds **every position equals the original first value**. For the final result the machine can skip the weighted sums entirely. The order tells it which value to copy. Symbolic expansion and 1,200 exact numerical trials verified this. Ordinary floating-point evaluation can disagree through rounding. The shortcut computes the exact mathematical result.

## Is proof just compression?

There are two distinct achievements here. An exact machine can be stored in ten bits instead of sixteen, given a shared decoder. A proof can discard even the identity of the machine while retaining a guarantee over many possible machines. The latter is what allowed a new operation, changing rules during execution.

Reverse one wire and the same ten-bit descriptions still decode perfectly, while every one of the 1,024 machines now admits rest. A short description alone establishes no particular claim. **What makes the order a proof is that every move it permits carries the argument forward.** We still supply the interpretation of a move, the question being asked and the inference rules.
