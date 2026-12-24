# Does a better first question shorten learning?

**Counting possible answers saved external observations in all five studies.
Trying individual sites first beat both sweeps on successor networks.**
It also did worse than the existing learner on systems where only joint
actions reveal a consequence. The default learner is unchanged.

## Complete runs

Each entry is the total number of probes across the indicated targets.
The two sweeps minimize the largest or the expected number of candidates
left by the next observation. Both use exact counts. They optimize one
step at a time. Every completed model reproduced every tested answer.

| Experiment | Targets | Baseline | Singles first | Worst | Mean |
| --- | ---: | ---: | ---: | ---: | ---: |
| All four-site closures | 2,480 | 22,268 | 20,030 | 19,406 | **18,764** |
| Four-site successor functions | 256 | 2,003 | **1,400** | 1,831 | 1,779 |
| Four-site closures fixing every singleton | 545 | 5,564 | 6,464 | **4,573** | 4,664 |
| Five machines probed together | 64 | 897 | — | 797 | **791** |
| Fourteen-site successor functions | 20 | 7,821 | **484** | 1,102 | 1,122 |

In the first study the mean sweep needed fewer probes on 1,797 targets,
the same number on 462 and more on 221. The maximum fell from 12 to 10.
Trying individual sites first raised the maximum to 14. The next two
studies test different populations of the same four-site behaviors.
Their totals overlap and should be read separately.

### What the learner knows

For every closure study, the baseline asks the unchanged
[`Explorer::next_probe`](../src/closure.rs) for each question. Singles first
asks the lowest site whose response still has unequal bounds, then uses
the baseline. Every policy must get `Complete` from the same explorer.
The node budget is 4,096 per call. Exhaustion, inconsistent observations
or any disagreement with the control fail the experiment.

For four sites, the [experiment](sweeps.rs) enumerates all systems of
fixed sets containing the full set and closed under intersection. A seed's
response is the intersection of its fixed supersets. Both sweeps use
all 2,480 possible behaviors throughout these three studies, without
knowing which subset supplies the targets. The wiring study repeats the
256 targets of [exploration](README.md#which-consequences-can-the-engine-discover).
The joint study includes the identity. Its targets all fix every single
site, so a change requires a combination. Singles first lost to the
baseline on 485 of these targets and won on none.

### A product with 6,746,640,616,477,458,432 addresses

Each of five independent machines has three states, two actions, a binary
output and a fixed start. One probe resets all five, plays one word and
reads five bits. Each table includes all 5,832 labeled machines and retains
the multiplicity of identical rows. There are 1,300,777,614,445,024 distinct
joint behaviors. The [engine](../src/sweep.rs) multiplies the local counts
and scores without building the product.

The columns are the 31 words through length four, shortest first and
lexicographic within a length. The baseline uses the first column with
more than one possible answer. Completion requires agreement on every
column. The independent machine comparison checks that every row sharing
a signature with its representative agrees on all future words.
The experiment runs 64 deterministic target tuples. The mean sweep
improved 44, tied 9 and worsened 11. The worst transcript fell from 19
to 17 probes. This counts queries, with no extra charge for longer words.

### Where the fourteen-site savings went

The [successor counter](../src/successors.rs) covers 14¹⁴ possible
wirings by counting 2,931,372,103,465,148 distinct reachability behaviors.
In each component, reachability determines the cycle members and the
trees feeding the cycle. It loses the order around the cycle and the
entry point of each tree. The counter sums over the possible cycle sets,
then splits off a tree or component containing a chosen label to avoid
counting permutations of siblings. A root is reached exactly when its
subtree intersects the seed. This tests each previous observation while
counting possible answers to the next one.

Sites with identical memberships in the seeds and answers can exchange
labels. The counter shares those subproblems and divides each grouped
answer count by the number of labeled answers in its group before scoring.
[Tests](../tests/sweep.rs) check the conditional counts and both scores
against explicit enumeration on four sites.

The first sweep compares all seed sizes. Activating five sites leaves
at most 27,673,147,380,364 behaviors (0.944%). Subsequent choices compare
singletons because their responses determine every union in this family.
The targets are the identity, one cycle, one chain, a constant function
and 16 reproducible draws. Counts cover the full family at each decision.
Only these 20 targets were run to completion. The apparatus verifies
forward reachability against the original implications and checks every
one of the 16,384 final answers per target.

The worst-case sweep identified the exact singleton responses in **205**
probes across the 20 targets. The general learner still had to rule out
additional joint laws. Its next **897** probes brought the total to 1,102.
The mean sweep used 208 plus 914. The largest baseline cost was 2,099
probes on one target. No conclusion about typical random networks follows.

After seeing this result we tried singles first during certification only.
That took 205 plus 302, or **507**. Starting with singles took 484.
On the identity, the baseline already finished in 14 probes and the
worst-case sweep needed 29. The narrower assumption is useful if it is
justified. Asking for a broader guarantee changes which questions pay off.

## Computation cost

Median elapsed milliseconds for a whole batch of complete transcripts on
an Apple M1 Max, Rust 1.100.0, installed release CLI. Three runs followed
an untimed correctness pass. The timer includes model initialization from
prepared inputs, choosing probes, fetching simulated responses, updating
the models and finishing the search. It excludes preparing the populations
and controls, exhaustive verification, transport and output.

| Batch | Baseline | Singles first | Worst | Mean |
| --- | ---: | ---: | ---: | ---: |
| All closures | 3.47 | 3.53 | 556.67 | 550.34 |
| Four-site functions | 0.238 | 0.178 | 43.38 | 72.84 |
| Joint | 0.81 | 0.90 | 149.12 | 135.71 |
| Machines | 7.23 | — | 73.65 | 83.28 |
| Fourteen-site functions | 357.32 | 0.78 | 3,352.99 | 6,350.13 |

The follow-up took 3,394.60 ms. Timings varied with load. For example,
the three fourteen-site mean runs ranged from 2.99 to 6.39 seconds.
The sweeps took longer on every simulated batch. For all four-site closures,
the mean sweep spent about 547 extra milliseconds to save 3,504 probes.
On this run a probe costing more than about 0.16 ms beyond the lookup
would cover that difference, assuming equal cost per probe and prepared
tables. This threshold depends on the workload and hardware.

## Reproduce

Run the installed native CLI from any directory. The five experiments
need no external data, network or Python runtime. Each report includes
raw timings, a histogram and paired gains and losses. The two sampled
studies also return the targets and probe counts in case order.

```sh
nietslov run sweep-closures
nietslov run sweep-wirings
nietslov run sweep-joints
nietslov run sweep-histories
nietslov run sweep-scale --output scale-evidence
```

See the [API and examples](../docs/reference.md#counting-possible-answers) to
prepare your own hypothesis family and continue after each answer.
