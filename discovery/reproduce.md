# Reproduction record

Use `nietslov run discovery` with the research extra to regenerate the complete
study in a fresh directory. The record below describes the original run.

This is a research snapshot, separate from the SolverGen checkout. I used the installed Milfoil 0.1.0.dev32, Python 3.13.2, SymPy 1.14.0 and z3-solver 5.5.0.0 as reported by the runtime. The exact engine identity is in the [sweep receipt](reference/sweep.receipt.json). I copied the Milfoil modules to a temporary directory to keep the numerical runs on one version while the local installation was changing. No package or project changes are required.

## Audit the saved work

Run from this directory in a matching Milfoil environment on a scratch copy. The commands below regenerate their output records. Use normal Python with assertions enabled.

```sh
python3 audit.py
python3 separate.py
python3 certify.py
python3 validate.py
python3 scale_audit.py
python3 linear/verify.py
python3 replay.py
milfoil replay reference/sweep.receipt.json
```

[Verification](verification.json) includes 60,309 repeated exact enclosures from retained graphs and 507 solver results across the auxiliary plans. The solver counterexamples in the translation search construct invariant directions. In the repaired blind case, 1,480 counterexamples and ten inconclusive statuses concern the wrapper's arbitrary range [−10⁶⁰, 10⁶⁰]. Milfoil still returned exact rational enclosure endpoints in each. The revised wrapper uses their signs, splits undecided boxes and never treats those statuses as support. The independent enumeration checked the resulting decisions.

## Rebuild the representations

```sh
python3 discover.py resonance.json main
python3 expanded.py
python3 project.py
python3 cross.py
python3 scale.py
python3 blind_run.py
python3 validate.py
python3 linear/discover.py
python3 linear/verify.py
(cd coordinates && python3 probe.py && python3 edge.py && python3 collision.py)
```

The [search](discover.py) using the [shared decision graph](../src/nietslov/grid.py) works on bounded nonnegative integer inputs. Expressions are arithmetic trees with exact rational constants. The sign of the expression defines membership. The supported positive quotient with a square root is cleared using a positivity guard. Other cases in this study use polynomial expressions. Each branch fixes one bit, substitutes it into the polynomial and removes positive common factors. A state includes the remaining bounds. Reuse requires equality of the remaining polynomial and bounds at the same step or recursively equal child nodes. A branch with equal children can be skipped. Counts include the multiplicity of skipped bits. The graph’s order gives its own numbering of valid solutions.

The four candidate orders are descending significance, descending significance with reversed variable ties, grouped variables and ascending significance. The first gets a budget of 75,000 finished states. Later attempts after a success get twice the incumbent's state count or at least 2,000. The cap is checked on entry and recursion can finish a few more states while returning. The smallest completed graph wins. Timings are local diagnostics.

The independent validator checks the source, withheld input and oracle hashes, reevaluates each polynomial directly and tests both directions of the address map. The original range guard rejected case 6 in zero-based numbering. The [blind run](blind_run.py) checks that rejection against the enclosures and retains the same first-order graph for the independent audit. There is one graph construction. The controls and answer sets are under [inputs](blind.json) and [enumerated solutions](ground-truth.json).

The [coordinate probe](project.py) collects the coefficients of each monomial in the partial derivatives. A translation preserving the polynomial lies in the null space of that matrix. Milfoil/Z3 looks for translations fitting the box. Exact symbolic substitution checks the reduced identity. For two inputs and one surviving coordinate the experiment uses integer progressions, limiting explicit levels to 4,096. A [six-variable probe](coordinates/counts.json) reduced 531,441 settings to 47,089 projected inputs with multiplicity. A [dense coordinate change](coordinates/edge-discoveries.json) still reduced dimension but produced no duplicate projected inputs on that grid.

The [width experiment](linear/discover.py) starts at residual zero. Each bit triple changes the residual by subtracting its weighted contribution and dividing by two. An odd difference fails. The procedure follows the reachable residuals and counts each transition. The first exact linear dependence among matrix powers produces a recurrence. SymPy did that algebra, Milfoil checked the transitions, and the independent verifier reconstructed the matrix and checked the recurrence and initial values. No count sequence was fitted.

Milfoil’s conversational worker timed out on the earlier unfinished turn. An isolated retry of the current request with the same thread identifier also timed out before returning an answer. The reported results come from the direct solver and experiment interfaces with the external research scripts identified here.
