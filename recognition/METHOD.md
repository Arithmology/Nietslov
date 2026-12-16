# How recognition becomes an executable replacement

[Overview](README.md) · [Interactive experiment](experiment.html) · [Solver record](replay.json)

## Finite systems without a supplied output

Let S denote any chosen subset of sites and E the rest. Given a full transition F(s,e) = (f(s,e),g(s,e)), begin with one class for every possible state of S. Split a class if some setting e gives different values of g, or sends the two internal states into classes already known to differ. Stop when no split is possible.

This test covers interventions, including settings the undisturbed system might never visit. The observation boundary is always the complementary sites. Site boundaries, stable token identity, deterministic responses, independent resetting and access to a complete transition table are assumptions. We do not infer them from passive data.

Two facts justify deploying the table of classes.

1. For the final projection P, the pair (P(f(s,e)),g(s,e)) depends only on (P(s),e). The program stores this pair once per reduced input. This one-step identity implies equality of the outside history for every finite intervention sequence, including any feedback policy that uses only those outside histories.
2. Every split has a finite distinguishing sequence. Either the next outside response differs or the successors already admit a shorter distinguishing sequence. The final classes are therefore the coarsest safe classes for that cut and intervention model.

Python checked the identity on the complete tables. For the original two-part experiments, Milfoil verified chains of separating witnesses for the excluded pairs. It also chose a smallest set of three one-step interventions that distinguishes the four candidate wirings. [Implementation](contexts.py) · [Witnesses](wiring.json) · [Solver checks](contexts-checks.json)

### How the worlds were made

The following equations were used by the simulator and subsequently to explain the result. The finite learner receives only scrambled tokens and a transition table. Let a,b,r,s be residues modulo n. The update is

    a′ = a+r       b′ = b+s
    r′ = r+1+I    s′ = s

In four versions I is respectively zero, the indicator of a+b = 0, the indicator of a−b = 0, or the indicator that a and b are both zero. For n = 7 and the initial cut (a,b) versus (r,s), these retain 1, 7, 7 and 49 source classes. For b = s = 0 the three connected versions agree and the condition persists. Off that set they differ. The two middle classifications are independent because (a,b) ↦ (a+b,a−b) is invertible modulo 7.

### Discovering the cut

The next stage removed the initial division into pairs. For each of four random recodings and site permutations, the search evaluated all 14 nonempty proper subsets of four sites. It retained every nontrivial reduction where no proper nonempty subset could be reduced on its own. This is a supplied search rule. It favors reductions due to joint behavior and excludes a component that can be dropped entirely. The full results include the other cuts.

For the last wiring the only such group at n = 7 was (b,s). The complete search was repeated at the other sizes. For this component the outside observes the effect of b = 0 when a = 0. Internally b advances by s each tick without dependence on the rest. Its future effects therefore depend exactly on the schedule of zeros of b + ts modulo n. The learner did not receive these equations.

For each s the orbit has period d = n/gcd(s,n). If it never reaches zero, every such orbit has the same empty schedule. Otherwise there is a pulse every d ticks at one of d phases. Every positive divisor d of n occurs, every phase is possible, and different schedules can be distinguished by holding a at zero. Thus the exact count for n ≥ 2 is

    1 + Σ d, over positive divisors d of n.

The term d = 1 is the continuously present pulse. At size 2 the search did not retain this group because the formula leaves no room for reduction. The predicted count and cycles were verified separately on that cut. The size-7 observation preceded the [forecast](forecast.json). The subsequent tests used the same constructed family, so they check extrapolation within it.

[Cut search](boundary.py) · [Cycle extraction](clocks.py) · [Predictions and actual cycles](clock-results.json) · [Complete deployed tables](clock-programs.json)

### Handover without state labels

The program enumerates response histories for every constant setting of the other side, increasing their length until one setting separates all the classes. Milfoil selects a working setting and excludes a shorter fixed test, given the resulting history counts. The receiver builds a lookup from observable histories to the class **after** the final test tick. It then advances the recovered program on its own.

The detached test passes the learned class transitions, output rules, diagnostic setting and recorded responses into a separate Python interpreter in an empty directory. It omits the original law, decoding of symbols, hidden starting state and the table mapping original states to classes. For every original start we test every outside input once in a shuffled sequence, followed by 128 seeded inputs. A separate complete one-step check covers all original starts and inputs. The history corruption rotates the diagnostic record by one tick, leaving the true state unchanged. This may represent another valid phase.

[Detached receiver](receiver.py) · [Evaluation](handover.py) · [Tests](handover.json) · [Display generator](panel.py)

## Numerical machine

The second experiment receives exact rational response queries for three independently controlled modes. Each maps an arbitrary n-vector to an n-vector and is known to have total degree at most two. The machine is allowed to probe points outside the naturally visited history. It searches for a linear subspace containing the initial state and closed under each response. These are substantial assumptions.

Let B contain the independent directions discovered so far. Select independent rows J of B by exact elimination. Milfoil is asked whether there is no reconstruction matrix P satisfying P B[J,:] = B and P[J,:] = I. A counterexample is the reconstruction itself. Implement one candidate for each omitted row. For an r-dimensional proposal, query at x = Pz where z ranges over

    0, ±eᵢ, and eᵢ + eⱼ for i < j.

For every returned vector v test v = P v[J]. An exception enlarges B by the independent direction v. It must be present in every invariant linear space containing the initial state, since the current test point is already in all of them. There can be at most n enlargements. All numerical worlds here have nonzero constant response.

If there is no exception, the grid determines every coefficient of a polynomial of degree at most two. Interpolate the retained responses Gₖ. For every mode k we have the exact identity

    Fₖ(Pz) = P Gₖ(z).

The minimum dimension here is among invariant linear spaces containing the initial state. No assertion about nonlinear minimal dimension follows. The identity permits reduced discrete updates and continuous linear combinations of those fields along solutions where defined. It does not guarantee global existence for arbitrary quadratic differential equations.

An independent verifier checks the identity at a shifted grid. After synthesis a separate implementation expands and compares 33,975 exact scalar coefficients against the original equations for all 124 devices. It also detects every changed decoder tested on the 112 devices with reductions. For the six-site network 954 the machine chose A and D. The discovered rows for A through F are

    (1,0) (1,0) (1,0) (0,1) (1/2,1/2) (1/2,1/2).

The corresponding two coordinates u,v have constant response (1,1), linear response (−u,−v), and quadratic response (−2u²−uv,−uv). Evaluation required six distinct state probes to fit this example plus the separate verification queries.

[Learning](machine.py) · [Evaluation](evaluate.py) · [Independent test inputs](worlds.json) · [Reference dimensions](labels.json) · [Resulting programs](blind-machines.json)

### Blind inputs, costs and failures

An independent agent prepared 12 systems with integer coefficients, 5 to 9 sites and known invariant dimensions. The machine, evaluator, helper and test data were [hashed](frozen.sha256) before the blind run. The first attempt exceeded Milfoil's 64-character rational input bound. [An adapter](blind.py) clears denominators and uses base 10³⁰ partial sums with auxiliary real variables for oversized equalities. Exact reconstruction against the original directions is checked afterwards. No learner or challenge inputs changed.

The [deployment](closedloop.py) connects all 124 programs in a feedback loop. Each of three inputs per program reads a fixed randomly selected output plus a bias. For a finite stress test it uses arithmetic modulo 2⁶¹−1, converting fractions by modular inversion. At 512 instants it compares cumulative SHA-256 digests of the full output stream against a separate implementation using the unreduced equations. The field experiment is distinct from the rational coefficient identities. A change to one recovered average coefficient caused the first digest mismatch at index 1. Its reconstructed signal E feeds the quadratic drive on network 1788. A separate [exact calculation](feedback.py) shows a nonzero change at all six downstream sites at index 2. [Run record](deployment.json) · [Isolated executor](runtime.py)

The count of persistent state coordinates went from 758 to 459. The nonzero polynomial term count went from 5,762 to 2,993 with another 324 nonzero terms in omitted-row reconstruction. These counts omit indexing, fitting, memory overhead, coefficient sizes and solver cost. They do not measure throughput. The controls include systems that could not be reduced.

The [limits experiment](limits.json) revalidates after a signaled change to the original law. For the chosen state, cutting A–E grows the representation from two to four coordinates and cutting C–D from two to three. A hidden change need not reveal itself. Two processors can emit the same retained 3 and hold different hidden values, 2 or 5. No downstream procedure using that 3 alone can tell which happened.

The degree bound is essential. An adversarial extra term with roots −1,0,1,2,3,4 passes both probe grids on network 954. At a uniform level of 5 it changes an omitted response by 720. [Code and counterexample](limits.py)

## Anonymous observations only

The third experiment drops access to interventions during fitting. A synthetic ring of six ternary states emits anonymous tokens for neighboring pairs. Of 729 configurations, 243 yield training bags with no port labels or order. The learner stores only pairwise co-occurrence. To fill a single erasure it looks for a token compatible with every survivor. Enumeration established that the six-cliques in this graph exactly match the fixture's 729 possible bags. This equality depends on the fixture.

An independent random router is assigned after fitting. Across 486 held-out configurations and six erasures each, restoring the missing token restored every original destination set. Shuffling proposed repairs within each lost port preserved 322 of 2,916 outcomes. Shuffling the training co-occurrences while keeping token frequencies removed all unique repairs.

All 1,431 candidate pairs of replacement tokens were reduced to five types by checked graph isomorphisms of their common neighbors. For each type Milfoil excluded five mutually compatible survivors, proving at most one possible repair for every valid single erasure. Existence follows for genuine erasures. Two adjacent erasures have three completions each. Corrupting a remaining token can make another valid world appear certain. A monolithic solver attempt timed out. The final checks use verified independent sets to strengthen the constraints.

[Observations](bags/observations.json) · [Receiver trial](bags/trial.py) · [Global check](bags/global.py) · [Outcomes](bags/summary.json)

## Related ideas and verification

The finite equivalence uses the principle behind [bisimulation and model minimization](https://www.sciencedirect.com/science/article/pii/S0004370202003764). [Shalizi and Crutchfield](https://csc.ucdavis.edu/~cmg/papers/cmppss.pdf) study sufficient predictive states. [CLUE](https://arxiv.org/abs/2004.11961) addresses exact reduction of polynomial dynamics while preserving specified observables. Here the numerical test instead reconstructs the whole state within an invariant subspace learned from interventions. These are points of comparison. The examples establish a constructive mechanism, with no priority claim.

Milfoil chat timed out on the initial attempt and retry. The experimental results come from the standalone agent interface. All 512 standalone Milfoil/Z3 evidence records matched on replay. The 483 counterexamples include constructive witnesses used directly by the machine. The other 29 checks supported their claims. Python performed enumeration, interpolation, compilation, trajectory tests and the independent coefficient audit. Every claim is scoped to the supplied model.

To replay only the saved solver evidence use `python3 replay.py`. To regenerate the study, use a copy of the folder and the versions in [replay.json](replay.json). The three bag scripts call the Milfoil executable on PATH. The optional orbits.py script requires NetworkX. The supplied orbits are exhaustively checked by global.py.

```sh
set -e
(cd bags && python3 trial.py && python3 checks.py && python3 global.py)
for step in evaluate blind closedloop feedback limits contexts boundary clocks handover panel replay
do
  python3 "$step.py"
done
```
