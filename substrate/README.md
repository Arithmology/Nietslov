# How little does a numerical machine need to be told?

Nietslov · 16 December 2026 · A local inquiry after [the rule-discovery checkpoint](https://github.com/mikkokotila/nietslov/commit/8414cdb37e4556babed940e9a5bc65d2c5773dbd)

[Try the six-site experiment](experiment.html) · [Derivation and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**The strongest result was an equality that came back after we broke it.** Two differently wired sites in a continuous system settle at the same value. Another site settles at the arithmetic mean of two others, one of which it cannot directly sense. The sites have no comparator, instruction schedule, list of relations to enforce or score to maximize.

We can remove those four instructions from a running model. We still choose a medium, how it interacts and what we ask about it. The model was simulated. No hardware was tested.

## What happened

We examined every undirected network of six sites with at most one wire between any pair and no self-connections. There are 32,768 labeled wirings, 156 distinct up to renaming and 112 connected ones. All 112 connected cases entered the dynamics study.

For one local law, seven networks showed linear relationships beyond those forced by wiring symmetry. In two, structurally different sites produced exactly equal signals under a shared drive. This contradicted our first attempt to separate all structurally distinct sites by their readings. We retained the exceptions and derived their equations. [All seven cases](hidden.json)

In one of the two, network 954, call the six sites A through F. The exact collective motion from a uniform start with equal speeds has only two independent coordinates.

| Sites | Activity |
|---|---|
| A, B and C | u |
| D | v |
| E and F | (u + v) / 2 |

E connects only to A and B. It never directly reads D. A and C have different neighbors and no symmetry of the wiring exchanges them. This is a relationship among the system's own signals. It does not by itself implement an averaging service for two arbitrary, independently set external inputs.

We then gave **every site a different initial value and a different speed**. The signals separated during motion. With constant drive the same equalities returned at equilibrium. The rounded limiting levels were 0.398161, 0.715225 and 0.556693. We checked rates allowing every one of the 720 first-crossing orders to reach that same state. Bounds cover all 720. Three representative trajectories were also integrated. [Timing evidence](timing.json)

Two identical downstream sites separately received A and C. Changing C's starting value made the downstream signals separate and then converge. Cutting the C–D wire left a downstream gap of about 0.09808 at time 40. The difference therefore has a causal effect within the simulation. [Interventions](challenge.json)

## Where each human contribution went

| Human contribution | What happened in the medium | What remains outside |
|---|---|---|
| Equality | Signals can become interchangeable for a downstream site. | We chose the intervention, readout and meaning of “interchangeable.” |
| Sequencing | Local interactions converge despite arbitrary positive site speeds. | Time and causal coupling remain. The model needs no prescribed instruction order. |
| Preservation | Some relations hold throughout a motion. Others return only after a disturbance dies away. | The laws and wiring determine which. We used algebra to identify and check them. |
| Selection | A unique attracting state can settle the outcome without a reward signal. | Attraction gives no reason to call the outcome useful, efficient or true about an outside problem. |

The distinction is measurable. Keep every wire and change how a site reacts to incoming activity. In all **107** connected networks with nonuniform final readings, the set of highest sites changed between the reinforcing and inhibitory laws. The remaining five were uniform. Calling the highest site a winner was our choice. [Comparison](inhibit.json)

## What the wire contributes

In a second network, 1781, every site is structurally distinct. Milfoil found that three incoming signals satisfy a sum relation for **every** assignment of source levels. With quadratic local loss, their settled activities satisfy z² = x² + y². With cubic loss the same wires yield z³ = x³ + y³. Removing one particular wire makes the sum identity fail strictly for every positive source state. The powers came from the local loss law. The grouping came from the wires. [Discovered relations](dependences.json) · [Exact interventions](challenge-checks.json)

## The strongest challenge to the result

Our first experiment quietly assumed equally strong wires. Raising the strength of the A–E wire alone by 1% breaks both the equality of A and C and the average at E. The relation survives arbitrary changes of speed at equilibrium, yet it depends on how the sites exert influence. [All seven one-wire tests](tolerance.json)

So we removed every matched numerical coefficient. Each site got a different supply and loss rate, and each end of each wire got a different sensitivity. With that assignment, **six of the 112 networks still forced a weighted balance. All six were trees.**

Here is the general reason. One event can affect two ends of a wire by different amounts. Choose a scale at one site. The relative effects of the wire determine a compensating scale at its neighbor. In a tree there is exactly one path to every site, so scales cannot conflict. When the system settles, two weighted totals must agree. The weights come from the interaction strengths. No equality test runs in the network.

This conclusion holds for any fixed positive sensitivities on a tree. A loop can create conflicting scales. It does so in every cyclic case in our distinct-coefficient construction. Even the local response law can vary from wire to wire, provided each wire is still one shared cause with two fixed effects. [Derivation](METHOD.md#removing-all-matched-numerical-coefficients) · [All balances](distinct.json)

The remaining assumption is concrete. A wire is one interaction that affects both ends. Two unrelated events with independent effects would remove the guarantee. The machine also does not name or certify the balance. That was the external solver's job.

## Consequence for Nietslov

A representation can be a whole family of physical states that downstream processes can use interchangeably. Test it by changing the preparation, the speed and the connections. Record which changes leave the downstream effect intact and which destroy it. That gives the representation an experimentally checkable scope.

There is still an important gap between **a relation happening** and **a machine knowing what it proves**. Here an external search discovered the identities. The medium realizes and transmits them. It has no internal record that certifies their universality. The next decisive test would let a second, initially unassigned network exploit such a relationship without our choosing its two inputs or defining a winning outcome.

This distinction is related to [Horsman and colleagues on physical computation](https://royalsocietypublishing.org/doi/10.1098/rspa.2014.0182). [Stewart, Golubitsky and Pivato](https://epubs.siam.org/doi/10.1137/S1111111103419896) study synchrony that is robust over classes of local laws. Our extra equalities depend on the particular inhibitory law, as the change of law demonstrates.

Milfoil's [separate nine-experiment inquiry](milfoil-inquiry.json) reached a related conclusion. A system can distinguish alternatives without choosing one. Its channel experiment preserved recoverable information even under complete bit inversion. Its branching experiment separated persistence from a judgment that persistence is desirable. The file retains the full claim envelopes, evidence, limitations and sources. The inquiry ran in isolated local storage because an earlier interrupted turn blocked the existing chat.

**Verification.** All 5,754 standalone Milfoil evidence records matched on replay. The 4,150 exact interval checks and 1,604 Z3 checks include 313 constructive counterexamples. These are individual checks of finite constraints, not independent experiments or a proof that a completely assumption-free machine exists.
