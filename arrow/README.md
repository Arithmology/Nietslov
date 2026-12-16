# An interaction that implies a larger copy of itself

Nietslov · 16 December 2026 · [Try to reverse it](experiment.html) · [Derivation](METHOD.md) · [Milfoil replay](replay.json)

**A reversible relation can have consequences that are strictly one-way.** Here the consequence is another copy of the very same relation. It can therefore produce the next consequence without a second rule.

Start with a field of bits. Any cell and its four nearest neighbors must contain an even number of ones. Knowing any four gives the fifth. No direction in this field has been designated as time.

Take that equation at one cell and at each of its four neighbors. Combine all five. Bits that occur twice cancel. What remains is the original equation with the four neighbors now twice as far away.

    spacing 1   ⇒   spacing 2   ⇒   spacing 4   ⇒   spacing 8   ⇒   …

This arrow has a testable direction. On a closed six-by-six grid, 256 arrangements satisfy the first equation everywhere. All satisfy the second. The second allows 65,536 arrangements. The reverse implication fails even when both equations are tested at **every cell of exactly the same grid**.

## How much of this did we put in?

We supplied a binary field and a local neighborhood. The previous [interaction experiment](direct.json) gives one way to build the relation from comparisons. A separate search over 65,536 possible binary update tables found exactly two for which every position, including the center, can be uniquely recovered from the other four. Exchanging the names of the bits turns one into the other.

We did not tell the shape search to look for copies or doubling. It covered all 12,646,333,676,592 five-cell subsets of a 33 × 33 region. The only restrictions involved crosses of spacing 1, 2, 4, 8 and 16. No four cells were constrained. The [proof](METHOD.md) extends this classification to the infinite grid.

The result goes one step further. **Any two disjoint elementary interactions can take any allowed values independently. Yet four whole interactions in the right positions determine a fifth, bit for bit.** At spacings 4, 8, 16 and onward, the same equation holds with complete interactions in place of bits. No one has to combine the readings for that constraint to hold.

## What becomes inaccessible?

Read two adjacent rows as a state. Every step has an exact inverse. On the infinite grid, after more than w steps in either direction, every possible reading of w adjacent columns is compatible with every reading of a second window of that width, wherever it is placed. The required reach of a single window grows with separation.

On a closed ring of 256 columns, every four-column window lost all information about the earlier four-column window for 375 of 384 separations. The entire state returned exactly. A control omitting the center retained traveling information at every separation.

## Where the explanation stops

* No special starting state, reset, noise, discarded bit or external clock is needed for the implication. The compatibility statements use no probability distribution.
* The geometry and the choice to study mutually recoverable binary relations are assumptions. We have not shown that the previous transfer network physically builds this field.
* The direction is between constraints. Every valid field already contains their consequences. Nothing has to change in time for the implication to hold.
* A preferred future, irreversible microscopic evolution and net entropy production remain unestablished. Infinite reach requires an infinite system. Finite systems return.

The open issue is whether an internal interaction can use the asymmetry between what follows and what can be reconstructed to orient its own next action. Giving it a command to move from one spacing to the next would supply exactly what we want to explain.
