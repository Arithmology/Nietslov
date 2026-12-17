# Evidence for continuation under one law

[Findings](README.md) · [Interactive experiment](experiment.html) · [Replay](replay.json)

All inputs are simulated. [source.py](source.py) extracts the 112 connected graphs and reference decoders from [the recognition study](https://github.com/mikkokotila/nietslov/tree/0945bb967c8c7f45c3a61b2cbb65f6ef5a6d5472/recognition). These are representatives up to graph isomorphism. Each test flips one of 15 possible edges, present or absent. The 1,680 tests include equivalent outcomes. They constitute a finite census for that design, not independent samples or 1,680 different topologies. [Inputs](networks.json)

## 1. What a decoder means here

A decoder P is a matrix with six rows. For a live vector z the six site readings are x = Pz. Selected rows of P are the identity. Its column space describes the possible six-site signals. We ask about linear descriptions. An invertible change of live coordinates is immaterial.

For adjacency M write Q(x) = x ⊙ Mx, with componentwise multiplication. A space U containing the uniform vector and closed under Q is preserved by all three old response modes, namely the uniform vector, −x and −Q(x). To certify closure it suffices to check squares and symmetric cross terms on a basis, by expanding Q. The least such space containing the incoming columns follows by adding those terms until the dimension stabilizes. Any invariant linear space containing those columns must include the terms by polarization.

This closure is an **offline upper bound** in [audit.py](audit.py). The running process never reads the bound, the old decoder, the graph ID, the time of a change, a reference trajectory or a list of repairs. The incoming graph itself is the current law and is available. If a changed interaction never reaches the computation, there is no such guarantee.

## 2. Continuous motion without a decoder in the loop

Use the earlier inhibitory field with equal speeds and unit drive. Start all sites at zero.

~~~text
xᵢ′ = 1 − xᵢ − xᵢ Σⱼ Mᵢⱼ xⱼ
~~~

The unit cube is forward invariant by the signs on each face. All sites are strictly positive at positive times. The polynomial field gives a unique real analytic solution on each constant-wiring interval. The state is continuous through a single switch. The switch is an experimental intervention, with no second instruction at that time.

In graph 954 the edges are AC, AE, AF, BC, BE, BF and CD. Before cutting AE we have A = B = C = u, D = v and E = F = (u+v)/2. Substitution preserves these equalities. After the cut C = B and E + F = A + D are still preserved. On this four-dimensional space, subtract the site equations and put d = A − B and r = B + D − 2F. One obtains

~~~text
d′ + (1+B+F)d = BE
r′ + (1+A+B)r = Dd.
~~~

At any positive switch time T, d(T) = r(T) = 0. The right derivatives give d′(T) = BE > 0, r′(T) = 0 and r″(T) = DBE > 0. Each equation has a positive integrating factor. The first has positive forcing, then the second has positive forcing for every time after T. Thus d and r remain strictly positive. Neither d nor r is a state variable supplied to the simulator. [continuous.py](continuous.py) expands the equations independently. Its solver checks use the opposite sign for r, which reverses both sides. [Identities and deliberately perturbed controls](sign-checks.json)

### How a single motion determines a whole space

On a constant-wiring interval, any linear identity holding for all values holds for all derivatives. Conversely an identity holding on an open segment extends over the analytic interval. Thus if r derivatives at one point span a known r-dimensional invariant upper bound, the motion on every nonempty open subinterval spans precisely that space. Right derivatives at the start suffice by analyticity of the continuation with the new wiring.

At the zero start, write Xₖ for the kth time derivative. The computation uses Leibniz's rule.

~~~text
Xₖ₊₁ = [k=0] 1 − Xₖ − Σⱼ binom(k,j) Xⱼ ⊙ M Xₖ₋ⱼ
~~~

For all 112 original networks the first ten orders suffice. The resulting spans are exactly the earlier decoder images. Milfoil independently solved the omitted-row coefficients for all 104 original networks admitting reduction. The other eight use all six values. The equations for each solve are formed from the derivatives with ports inferred by elimination. [Flow checks](flow-checks.json)

### Change a wire at time T

Let Y₀(T) be the state reached on the old wiring at time T. Form Y₁ through Yᵣ₋₁ by the same derivative recurrence on the changed wiring, starting at Y₀. Here r is the dimension of the offline invariant upper bound. Restrict those r columns to r independent site rows of that bound. The resulting determinant Δ(T) is analytic in the old elapsed time.

For every one of the 1,680 switches we found a nonzero Taylor coefficient of Δ at zero. The leading orders ranged from 3 to 13. For network 954 the AE cut starts with −2 T⁶ and the CD cut with (4/3) T⁴, using the row order in the evidence. [flow.py](flow.py) first computes truncated ordinary power series modulo 1009 through degree 41. All needed factorials are invertible. [certificate.py](certificate.py) recomputes the determinant with integer derivatives, independently applying the product rule and cofactor expansion. It checks every earlier coefficient for zero and the nonzero rational coefficient against the modular result. [Selected rows and residues](flow.json) · [Exact leading coefficients](leading.json)

Consequently all switches work for sufficiently small positive T and for every positive T except possibly isolated zeros of the corresponding determinant. We did not prove every switch time works. A zero of this particular minor would not rule out a higher derivative certificate. Arbitrarily short intervals are a mathematical statement about spans with exact information. They give no finite sampling prescription, noise bound or automatic recognition time.

## 3. A discrete implementation that uses its evolving decoder

[codec.py](codec.py) stores a vector of exact numbers as (J,P,Z). Z contains independent site values. P reconstructs all sites, including the live rows J. Each output is computed from its stored row and the sum of neighboring rows. The only state retained across calls is the resulting factorization. The same row elimination stores every result, whether the old relations were correct or wrong. Elimination has ordinary pivot decisions. There is no comparison against an expected decoder or a rule that invokes a new learner after a discrepancy.

The numerical recurrence is a separate forward Euler experiment with step 1/8 and constant drive θ, the positive real seventh root of 3.

~~~text
xᵢ⁺ = (7xᵢ + θ − xᵢ Σⱼ Mᵢⱼ xⱼ) / 8.
~~~

Each number has seven rational coefficients on 1, θ, …, θ⁶. The polynomial t⁷ − 3 is irreducible by Eisenstein at 3. Multiplication folds the seventh power back to 3. The rank of the six coefficient rows is exactly the least number of live field values needed with rational reconstruction weights. This representation was chosen by us. It makes the numerical state its own source of linear relations. It carries storage and arithmetic costs.

At a single changed edge ij the change to the next value is ±xᵢxⱼ(eᵢ+eⱼ)/8. Thus an old relation cᵀP = 0 breaks precisely when cᵢ+cⱼ and the product are both nonzero. Milfoil tests the endpoint condition for every incoming decoder and pair, sharing identical queries across graphs. [585 checks](endpoint-checks.json) · [Coverage of 1,680 cases](coverage.json)

In the AE example let t = um/8 where m = (u+v)/2 immediately before the cut. The first departure A − B is t. One update later B + D − 2F is tD/8 with D measured after the first update. In the rational control with drive one, suppressing the first departure by using the old update once makes that second departure zero at the same instant. [Symbolic and rational controls](propagation.json)

### Exact checks

After four updates from zero we changed one edge and applied the same operation. The old space remained adequate in 417 cases. In the other 1,263 the upper bound was reached after one update in 580, two in 581 and three in 102. For every case, the upper bound equals the actual span by the measured rank. No transient decoder was presumed sufficient for arbitrary future inputs before the bound was reached.

[exact.py](exact.py) uses the polynomial numerator and a common integer denominator without any factoring during the dynamics. It compares all 448 initial and 5,040 subsequent snapshots to the ranks, and the recovered decoders at saturation to the exact invariant spaces. [Integer results](exact.json) · [Original ranks](stationary.json) · [All switches](switches.json) · [Milfoil snapshot reconstruction](recovered.json)

The longer replay uses the same arithmetic modulo p = 2⁶¹ − 1. Here p is 1 modulo 7 and 3^((p−1)/7) modulo p is 69203453413471971, of order seven. The Frobenius map therefore sends a root of t⁷ − 3 through seven distinct conjugates. This separate finite-field calculation avoids growing numerators. It makes no numerical approximation claim.

[deploy.py](deploy.py) runs the arithmetic in an isolated Python interpreter with a stream of live edge lists. Its 399 updates include 128 interventions. Every uncompressed reference value matched. In 393 updates all six coordinates were needed. A second test takes each of the 1,680 resulting decoders after three updates, starts it at a fresh point in its image and uses 32 new triples of input coefficients. Only retained sites are updated in the reduced execution. Across 322,560 site values the comparison to a full simulation had zero discrepancies. In 1,068 cases at least one site was omitted. The fresh-input test uses a fixed handover time chosen for the audit. It does not establish an endogenous stopping criterion. [Deployment](deployment.json)

## 4. Controls that constrain the interpretation

- **Remove factoring.** The underlying full recurrence in [number.py](number.py) agrees with the factored representation at every tested update. The continuous proof contains no factorization in its equations. The general representation procedure remains supplied in the executable version.
- **Reduce the scalar field.** With θ = 1 all values in one snapshot are rational and their rational rank is at most one. Only five original decoders are recovered. For selected degrees 2, 3, 4, 5 and 6 the counts rise to 24, 57, 84, 104 and 112. These tests are over particular fields. They do not prove a universal rule about degree. [Controls](controls.json)
- **Deny the machine the missing interaction.** With only the retained A and D, an intact network and a BE cut give identical first readings and different next A values. A deterministic receiver given only those readings cannot always choose the right next value. The omitted channels or the changed law must be causally available. [Ambiguity](ambiguity-checks.json)
- **Damage the stored state.** We changed E's coefficient from ½ to ⅓ in the running representation at step four. All six sites differ from the undamaged run after three more updates. The computation represents the new trajectory faithfully. It has no evidence establishing which of two possible pasts should have occurred. Putting the AE or CD wire back also did not return the test to rank two over the following 24 updates.
- **Remove succession.** The separate [Milfoil inquiry](milfoil-inquiry.json) considered seven hypothetical experiments. Its Z3 models allow cessation and continuation when the premises do not specify a successor. A static trace can be consistent with persistence or replacement. The assumed update law matters. That inquiry used a fresh local research state under the same thread ID because an unfinished turn occupied the original store. Its full reply and claim envelopes are preserved. It had no access to the network evidence presented here.

## 5. Milfoil and reproduction

[replay.py](replay.py) reissued 809 direct solver claims. All evidence matched, with 103 supported targets and 706 counterexamples to challenged propositions. Most counterexamples are constructive witnesses such as a decoder or a broken identity. [lib.py](lib.py) checks returned assignments in rational arithmetic. The counts cover these direct calls only. The determinant proofs, physical interpretation and scope of autonomy are separate.

[information.py](information.py) compares 16 possible wirings, unchanged or one of 15 flips, in six Milfoil comparisons. Each noiseless readout costs one observation. The priors are uniform or give the unchanged case half the mass. With uniform weights the full first snapshot gives 4 bits. The old A,D display gives about 2.52 bits and only eight different answers. None of the scores guides execution. [Comparisons](information.json) · [Replayed rankings](rankings.json)

Python 3.13.2, Milfoil 0.1.0.dev68, Z3 5.5.0, SymPy 1.14.0 and NumPy 2.4.6 were used. Run in this directory with assertions enabled. [networks.json](networks.json) is frozen. If the preceding study is adjacent it can be re-extracted with `python3 source.py ../recognition`. The chat reply is evidence, separate from the reproducible local calculations.

~~~sh
for f in audit exact propagation deploy controls flow certificate checks continuous information replay panel
do
  python3 "$f.py" || exit 1
done
shasum -a 256 -c SHA256SUMS
~~~

The [interactive page](experiment.html) is offline. Its upper illustration integrates the continuous field by fourth-order Runge–Kutta with step 0.01 and switch time 2. The lower panel reports the discrete exact experiment. The two time axes have different meanings.
