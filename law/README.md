# Where a response comes from

Nietslov · 16 December 2026 · [Try all 15 transfers](experiment.html) · [Derivation and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**The interaction table can arise as a pattern of consequences.** Six sites started with empty links. In one observed state, moving material from 0 to 1 raised the rates of precisely two moves on other connections, 1 → 4 and 4 → 0. Both went from 1 to 16. The same third site appeared twice. No instruction in the simulation names site 4.

We returned to that snapshot and tried every legal transfer. Grouping moves by whether they affected each other gave four groups of three and three isolated moves. The groups recovered the four records of the [earlier machine](prior.json). After renaming the sites, all 36 entries of its recurring response table agreed with the measured pattern of increased inflow. The earlier startup state H was excluded.

## Why these groups form

Every pair can hold one directed trace. A transfer leaves a trace and its reverse erases it. A site has a separate bin for each kind of material. Each bin starts half full. There are several ways to be half full and only one way to be empty or full. All allowed microscopic moves have the same rate.

A closed circuit lets every bin return to half full while the links retain the history. Many internal arrangements then realize the same visible circuit. A circuit needs at least three links. With enough kinds of material, splitting the available links into short circuits gives more ways to assign those kinds. Six sites can fit at most four such circuits, each a triangle. No site counts circuits or checks for balance.

The calculation predicts when the effect wins. Let q be the number of material types and m the number of internal arrangements of a half-full bin. **If m grows as q to a power strictly between ⅓ and ½, the equilibrium probability of the four response groups tends to one.** The previous table is one orientation class among several. Its limiting probability up to renaming is 3/8. This statement concerns fixed six-site systems at equilibrium. The number of types needed can be large.

## What we observed

With 256 types and 16 arrangements we tested the effect of every legal move at 12,000 regularly spaced snapshots across 48 simulations. We found the four-group response pattern in 936 snapshots. **290 matched the earlier table, across 33 of the 48 runs.** With one internal arrangement there were zero matches. [All seven settings](response.json) are included. Nearby observations in a run can be correlated.

The geometry also admits arithmetic. In every maximal six-site arrangement three binary coordinates suffice to label the sites so that the third member of each group is the XOR of the other two. The three unused pairs all give the same missing address. Adding that address completes the seven-site geometry. We looked for binary coordinates after the runs.

## What still has to be supplied

We specified possible connections, finite inventories, local memory, reversibility and the number of internal arrangements. We chose how to compare rate changes with the earlier table. Those choices matter.

**The system can determine which moves affect one another while still lacking a direction for sustained computation.** In the example above the immediate reverse move has rate 256. At reversible equilibrium any pair of instantaneous readings at a fixed lag is as likely as the reversed pair. An unbroken directed cycle cannot follow from such readings alone. A separate experiment added moving signals and recovered repeated cycles, but that experiment supplies a rule for carrying a signal.

The open question is whether a source of irreversibility can arise in the same process that forms the records, without specifying the direction of any record in advance.
