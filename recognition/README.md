# When the machine can replace part of itself

Nietslov · 16 December 2026 · Local exploration after [the substrate checkpoint](https://github.com/mikkokotila/nietslov/commit/cf4d631f9d61e0bf47c203ad6c6aedd801e2003b)

[Try the handover](experiment.html) · [Proofs, costs and reproduction](METHOD.md) · [Milfoil evidence index](replay.json)

**Let the rest of the machine determine what a distinction means.** Substitute one internal state for another. If some possible interaction makes a difference elsewhere, retain that distinction. If none can, use one state for both. Recognition becomes a test the machine can run. Exploitation means it can disconnect the original part and carry on with the replacement.

That is a limited, operational meaning of interpretation. We supplied the ability to distinguish signals, intervene, and require the same consequences for the other components. We supplied no names for the quantities, target arithmetic, preferred output component or example of a correct replacement. All experiments used synthetic systems.

## The unexpected clock

The machine received four channels with scrambled symbols and all possible one-step responses. It examined every way to divide those channels into a part and its surroundings. One pair of channels had 49 possible joint states. The machine discovered that the other channels could distinguish only **nine behaviors**, even over arbitrarily long interactions.

Seven behaviors form a cycle. Two stay put. Looking at the original equations afterwards, we could name them as seven possible phases of a pulse, an always-present pulse and a pulse that never arrives. The machine used the cycle before anyone supplied those names.

Milfoil selected a test to run on the other two channels. Seven readings under one fixed setting distinguish all nine behaviors. Six cannot always do so under any single fixed setting. A new process then received just the replacement, the observed responses and subsequent inputs. It had no access to the original hidden state or the correspondence between original states and replacement states.

| Handover test | Outcome |
|---|---|
| Seven-symbol device, all 49 hidden starts | 8,673 subsequent responses matched |
| Ten sizes from 3 to 12, 645 hidden starts in total | 143,253 of 143,253 subsequent responses matched |
| Seven-symbol device with the initialization history shifted by one tick | 42 of 49 handovers gave wrong future responses without warning |

These counts describe executed tests. The stronger guarantee comes from checking every transition. Any two states put in the same class cause the same outside response and land in the same next class, for every outside input. By induction the replacement works for every finite continuation within that model, including feedback. A damaged history can describe a different valid state. A perfect replacement cannot determine which history actually occurred from that record alone.

The cycle lengths predicted a general rule for this constructed family. For alphabet size n the pair needs one state plus the sum of the positive divisors of n. At size 2 the predicted four states exhaust the four possibilities. The automatic reduction search then selected a different group, as it should under our rule requiring actual savings. We inspected the original pair separately. [Forecast](forecast.json) · [Results](clock-results.json) · [Size 2](size-two.json) · [Handover](handover.json)

## The receiving component changes what matters

We left the source unchanged and rewired its receiver. The same 49 states now needed 1, 7, 7 or 49 distinguishable behaviors, depending on the connection. The two seven-state solutions kept completely different information. **Every state in one seven-state representation is compatible with every state in the other.** There is no converter from one to the other without new information. Three connected versions agree forever along an entire set of passive histories. Interventions distinguish them.

This gives recognition a concrete limitation. A replacement can be exact for the current connections and inadequate after a new connection is made. [Wiring experiments](contexts.json) · [All cuts](boundary.json)

## Back to the original six-site system

A second machine could probe numerical responses but was given no equations or graph. We specified a maximum polynomial degree of two. It selected two live coordinates in the previous six-site network and recovered the remaining signals from them. Milfoil's witness supplied the actual reconstruction coefficients. That same map was used during execution and to check the replacement.

Of the 112 original connected networks, 104 admitted a smaller representation. The frozen procedure also found the independently calculated minimum invariant linear dimension on all 12 unfamiliar systems. Eight of these admitted reduction.

We connected all 124 replacements in a feedback loop. Over 512 discrete rounds, the entire output stream matched the unreduced run while evolving **459 values instead of 758**. Damaging one reconstruction coefficient caused disagreement on the first update and changed all six sites of a [second network](feedback.json) on the next. The 39.4% reduction concerns evolving values. Discovery required 2,240 response probes, and the replacement also needs stored coefficients and reconstruction work. We did not measure a general speedup. [Deployment](deployment.json) · [Limit tests](limits.json)

## How little observation is enough?

A third learner received only 243 unordered collections of anonymous symbols. With no equations or port labels it learned which symbols could occur together. It restored the correct downstream routing in all 2,916 single-erasure trials on unseen configurations. A deliberate substitution of one surviving symbol made every repair uniquely wrong. This is a distinction between recovering missing information and authenticating the information that remains. [Anonymous signals](bags/summary.json)

**Where this leaves the original question.** A machine can derive usable meaning from the differences that its own connections make consequential. That removes the need to tell it what a signal represents. The assumption that preserving those consequences matters still comes from us. Nothing here proves that the machine can choose its own ultimate purpose, or establish a universal law from unrestricted finite observations.
