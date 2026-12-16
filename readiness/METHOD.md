# Which part of readiness can be removed?

[Findings](README.md) · [Change experiment](change.html) · [Handoff controls](experiment.html)

## 1. What was impossible before

For any two states x and y, write Tᵧ(x) for the next state of a part in x when its partner is in y. In a pair (x,y), X attempts to replace x by Tᵧ(x) and Y attempts to replace y by Tₓ(y). All labels are arbitrary. A joint attempt evaluates both from the same pair. A fair schedule gives both participants infinitely many opportunities. There is no bound on delays.

The [earlier table](old.json) starts X in 2. A hidden Y update before X's first update exchanges 0 with 1 or 2 with 3. From each original Y, allowing zero or one such update makes either observed X destination, 1 or 3, possible. After that change, Y can traverse a four-cycle while X remains still. It can reach any one of the four current values. From that point onwards the same future can be replayed.

[All 32 witnesses](old.py) have exactly one X update. They cover four original Y values, two first changes and four current Y values. Thus every possible local X transcript, even an infinite one under a fair schedule, can be matched from all four inputs if the number of hidden partner updates is unavailable. This rules out certain identification. Different probabilities of a transcript can still convey statistical information.

## 2. Deriving an interaction that advances without a clock

A persistent alternative is a closed collection of pairs, connected in both directions by possible updates. We require that it contain both orders of each pair, have actual changes and visit every member under every fair schedule. This is a strong, deliberately chosen requirement for recurrent activity. We count the number of unordered pairs occupied, including equal pairs if any. This objective measures support size, not the number of gates or energy cost.

[The enumeration](memory.py) tries every shape on one, two or three unordered pairs up to renaming. It assigns every possible closed response to every directed pair in the shape. Outside entries are immaterial. The [21 shapes](memory.json) yield 199 candidate restrictions. Twenty have nonconstant activity and are strongly connected. Only two survive the fair schedule test. They occupy a triangle and differ in direction.

A finite graph admits a fair execution missing a particular vertex indefinitely exactly when the graph after removing that vertex contains a strongly connected region with internal attempts of both kinds. One can join those attempts into a closed walk and repeat it. Conversely, states visited infinitely often by such an execution contain that region. A self-loop counts as an attempt. We used graph search and an independent linear encoding in Milfoil.

Write one surviving direction using distinct letters a,b,c. Omitting unchanged attempts, its entire action is

    (a,b) → (c,b) → (c,a) → (b,a) → (b,c) → (a,c) → (a,b).

At every position precisely one participant can change. If both try at the same time, the result equals that one change. Such an attempt can be replaced by an idle attempt followed by the effective one. This preserves fairness. The theorem covers arbitrary delays and simultaneous atomic attempts. It makes no prediction about inconsistent reads or delayed writes in hardware.

### Why every productive change identifies the record

Two different closed alternatives cannot contain the same pair. Since both orders occur, their triangles have no unordered edge in common. A move of one participant from a to c uses one edge of the triangle and leaves the other participant at the third vertex b. The two endpoints determine the triangle, which determines b. Changing direction makes no difference to that inference. The next move must be made by the other participant.

This is why the user of the record needs no elapsed-time test. The next action is physically unavailable before its cause. Once available, the action cannot be overtaken by another change of the part that made it possible. The running machine uses only its two current states. The proof that a change identifies a record belongs to our analysis.

## 3. Four alternatives, with and without dedicated states

[Packing search](packing.py) · [Results](packing.json) · [Compact machine](change.py) · [Recovered paths](change.json)

Four edge-disjoint triangles need 12 edges, so at least six local states are necessary in this family. On six names, a vertex belongs to at most two triangles because each triangle uses two of its five possible incident edges. There are 12 vertex incidences. Consequently all six vertices belong to exactly two triangles. No local state singles out an alternative. Each pair of triangles meets at most once and there are six pairs. Hence each pair meets exactly once, fixing the pattern up to renaming.

With more active names we ask whether each alternative has a phase in which neither part alone identifies it. Call a name private if it occurs in only one triangle. A triangle must have at most one private name to have such a phase. The packing search identifies four labeled triangles as a set, dropping permutations of their order and keeping labels on local states. Orientations are counted separately.

| Active names | All sets of four triangles | Sets where each has a distributed phase | Alternatives with a private name in those sets |
|---:|---:|---:|---:|
| 6 | 30 | 30 | 0 |
| 7 | 2,100 | 2,100 | 2 or 3 |
| 8 | 25,200 | 5,040 | 4 |

For eight active names let p count private names. There are 12 incidences and each other name contributes at least two, so 12 ≥ p + 2(8 − p). Thus p ≥ 4. At most one private name per triangle gives p ≤ 4. Each triangle has one and the four shared names each occur twice. The shared pairs form a square. This argument depends on using all eight names and the distributed-phase requirement. The six-state case shows how to dispense with private names entirely.

### Getting into the six-state exchange

Use a seventh starting state H and a single unknown partner drawn from four distinct names. Require the first response of X to group the cases two and two. Then X must be the next part able to change, so the partner cannot modify the input prematurely. These requirements connect the new process to the four-way task. The argument for unique changes above does not require this preparation.

For a representative packing we tried all 16 directions and three choices of initially enabled ordered pair per triangle. Six of 1,296 assignments have four distinct starting partners and the desired first response. The [chosen table](compact.json) is the first in enumeration order. The other part cannot move while facing H. The four paths each enter a six-position cycle after the first actual change. The cycles never intersect.

The [compact Milfoil checks](compact-checks.json) rule out a fair closed walk missing any one of the six positions in each of four cycles. They also rule out any other original input producing each of the 12 unordered changes. An observer can read the original input from any single change after preparation, including after an unknown number of full cycles. This assumes access to both endpoints of an actual change. A snapshot of one part gives weaker evidence. A reader sampling arbitrarily far apart can miss intermediate changes.

## 4. A larger control system that can lose a record

[Construction](circulation.py) · [Observed exchanges](circulation.json) · [Entry search](entry.py) · [Ten-state table](extended.json)

For the eight-state square we examined all 16 orientations. Two have two shared states which can change only in response to a private name, twelve have one and two have none. We chose the first with two. The other 40 ordered pairs outside its 24 active pairs are inert in the eight-state table. The construction is intended for the four specified inputs. It does not initialize itself from arbitrary pairs.

A preliminary ninth-state entry allowed one participant to update at a time. Simultaneous updates exposed the failure HB → BB → DD → DD. More generally, if the first response maps the four possible partners into just two of those same four states, it must have a fixed point or the two images must exchange places. A fixed point permits an equal pair that stays equal under a synchronous schedule. An exchange sends two different inputs to opposite orders of the same pair, losing their distinction as persistent alternatives.

We therefore added a transient state P as well as H. The [search](entry.json) requires a two-and-two first response, disjoint entry paths, no diagonal, one enabled change at a time, and unchanged responses for the two waiting states. It stops upon entry to the four distributed pairs. It counts only used paths. The smaller alphabet gives none. With P there are 64. We prefer X to produce the first private state, then minimize changed entries and longest path. Every reached position was checked with X alone, Y alone and both together.

For input A the resulting path begins

    HA → PA → PC → BC → MC → MB → CB.

In MC the record M is available. The only possible change is C → B by Y. In MB, X still holds exactly M, yet Y has already acted. Only now can X change M to C. **The producer's own letter cannot distinguish the unused record from the used one.** The partner's changed state makes release possible. No explicit acknowledgement channel is needed.

[Fault tests](delivery.json) disable the necessary receiving action or allow the producer to return early. Disabling use freezes the pair. Early release permits a fair execution that repeatedly produces a record and withdraws it unused. The larger demonstration also allows both faulty changes together, which can strand the parts in identical states. A passive third reader has weaker guarantees. In the eight-state core it can be scheduled once per cycle at a position where it learns nothing forever, even though the reader gets infinitely many attempts.

## 5. What Milfoil checked

[Replay summary](replay.json) · [Reachability encoding](certify.py) · [Delivery checks](delivery.py) · [Exact witness validation](lib.py)

A variable at each graph vertex satisfies a value of at least one on the starting set and a nondecreasing inequality on each edge. A target value forced to at least one proves reachability. If the implication is false, the solver's assignment cut at one gives a closed set containing the starts and excluding the target. For fairness the vertices also track the starting point of a possible closed walk and whether X and Y have each been attempted. This covers unbounded schedules with a finite calculation.

| Milfoil claims | Supported | Counterexamples |
|---|---:|---:|
| [Old machine histories](old-checks.json) | 32 | 0 |
| [Fair avoidance across all small candidates](memory-checks.json) | 97 | 15 |
| [Eight-name incidence bounds](incidence-checks.json) | 8 | 0 |
| [Compact exchange](compact-checks.json) | 0 | 36 |
| [Larger handoffs and faults](delivery-checks.json) | 8 | 12 |

All 208 outcomes matched on replay. The 63 counterexamples are intentional separating assignments disproving proposed bad paths. They are checked against the solver constraints with exact fractions. The graph-to-inequality translation and the interpretation of a useful action are external to the solver.

[Compact information comparisons](compact-rankings.json) assume uniformly sampled positions within a loop. A snapshot of X gives one bit for four equal input probabilities. The unordered endpoints of a change give two. [The larger experiment](information.py) compares independent choices of X at probabilities 0.01, 0.1, 0.25, 0.5, 0.75, 0.9 and 0.99. We also try a skewed input distribution of 0.7, 0.1, 0.1, 0.1. The [14 larger comparisons](rankings.json) and two compact comparisons replayed with no likelihood conflict. Each comparison assigns unit cost per observation or trial. These are information scores, not throughput estimates.

For the larger system with equal inputs and fair independent choices the first receiving action has two bits. Its endpoint has one bit. The expected wait for that use is eight attempts. Changing the probability of X to 0.01 raises the mean to about 251.5 attempts without changing the action's information. The [results](information.json) also include the previous system's four-attempt comparison. Neither device computes these scores while operating.

## 6. Reproduction

The direct checks used Python 3.13.2, Milfoil 0.1.0.dev45 and Z3 5.5.0. All checks and comparisons also returned identical evidence on Milfoil 0.1.0.dev46. The separate conversational inquiry timed out on three attempts without returning an answer. The evidence here comes from the direct Milfoil runs and the accompanying enumerations. In a copy of the directory, verify the manifest first. The scripts use the Python standard library and Milfoil with its Z3 backend.

```sh
shasum -a 256 -c SHA256SUMS
for step in old memory packing circulation entry certify delivery information change panel compact_panel replay
do
    python3 "$step.py" || exit 1
done
```

[Replay](replay.py) reissues the exact stored questions. A different solver version can select different separating assignments. The results are mathematical and simulated. They establish neither a physical implementation nor spontaneous selection of the interaction law.
