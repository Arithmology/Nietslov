# Exact claims and experimental boundaries

[Overview](README.md) · [Interactive trajectories](experiment.html) · [Receipts and hashes](replay.json)

All variables and times are dimensionless. This is a finite mathematical and simulated study, with no measured hardware performance. Labels A through F correspond to indices 0 through 5. The graph IDs are bit masks in lexicographic edge order. They do not appear in the dynamical laws.

## Bare wiring

For each of 2¹⁵ simple undirected labeled wirings on six sites, enumerate all 720 permutations, retaining the least bit mask in each class. Orbit sizes sum to 32,768 when counting distinct labelings of each of the 156 types. Of those types, 52 have no site fixed under every symmetry, 20 have exactly one, and 84 have more than one. In the 8 types with no nontrivial symmetry, all 720 strict orderings respect every symmetry. This means symmetry alone does not choose among them. It does not exclude other ways to define an order from structure.

[Enumeration](bare/anonymous.py) · [Singleton results](bare/summary.json) · [Ordering test](bare/order.json)

## Three uniform local laws

Let M be the symmetric zero-diagonal adjacency matrix, r = Mx the incoming activity and kᵢ any fixed strictly positive site speeds. Use positive starting states. No site branches on equality or evaluates an objective. We supplied additive coupling, continuous time, the form of the local response, the graph family and how to observe the outcome.

| Law | Time derivative at site i, divided by kᵢ | Positive equilibrium |
|---|---|---|
| Reinforcing, quadratic | rᵢ − xᵢ² | xᵢ = √rᵢ |
| Reinforcing, cubic | rᵢ − xᵢ³ | xᵢ = ∛rᵢ |
| Inhibitory | 1 − xᵢ(1 + rᵢ) | xᵢ = 1/(1 + rᵢ) |

These equations define the simulated object. None of the search loops, graph enumeration, symmetry tests, precision thresholds or stopping conditions of the numerical integrator belongs to that object.

### Why there is a unique positive attracting state

For the two reinforcing cases with power p, the fixed-point map acts as a contraction in log coordinates. Multiplying all inputs by factors between exp(−d) and exp(d) bounds the ratios of all sums by the same factors, and taking the p-th root reduces the log distance by a factor 1/p. A connected graph has no isolated sites. This proves existence and uniqueness on log space.

Write w for that equilibrium. If the largest ratio xᵢ/wᵢ is R > 1, each maximizing site has ratio derivative at most kᵢ wᵢ^(p−1)(R − Rᵖ), strictly negative. At a minimum 0 < r < 1 the reverse bound is strictly positive. Taking the maximum with 1 or minimum with 1 gives enclosing envelopes converging to 1. The proof covers arbitrary positive rates. The zero state is another equilibrium if all initial activities vanish.

For inhibition, positive solutions stay positive and have limiting upper bounds at most 1, by comparison with xᵢ′ = kᵢ(1 − xᵢ). Thus limiting lower bounds are at least 1/6. The decreasing equilibrium map F(x) = 1/(1 + Mx) maps [1/6,1]⁶ into itself. Its log-coordinate absolute Jacobian row sums are rᵢ/(1+rᵢ) ≤ 5/6 there. It has a unique fixed point. For coordinatewise lower and upper limits l and h of a trajectory, comparison against constant bounds on the incoming signals yields l ≥ F(h) and h ≤ F(l). Their log separation is therefore at most 5/6 of itself. They coincide. This proves convergence for constant drive and rates. A common varying drive in the trajectory experiment has a separate invariant-subspace argument.

The proof above is analytic. Milfoil checked exact rational enclosures of the vector fields on all 12 faces of each proposed equilibrium box for all 112 connected wirings under each law. Inward directions put the limit inside the closed box. Symmetry and exact linear identities establish ties. Strictly disjoint intervals establish every other ordering. Changing the power from 2 to 3 left rankings unchanged on these 112 cases. Inhibition changed the highest set in all 107 nonuniform cases.

[Positive powers](enclose.py) · [Inhibition](inhibit.py) · [Rational endpoints](boxes.json) · [Inhibitory endpoints](inhibit.json)

## Recovering identities

For incoming signals, ask Milfoil for a real vector c with Mᵀc = 0. Request a nonzero coordinate, add orthogonality to each vector found, and repeat until no additional independent direction exists. Verify against rational matrix rank. Of the 112 networks, 60 have a dependence and 51 have duplicate rows. Nine admit a dependence despite all input rows differing. Only network 1781 has both a dependence and no nontrivial symmetry. Its one-dimensional space has generator (0,0,0,1,−1,−1). In that wiring, r₃ = x₀ + x₁ + x₂, r₄ = x₁ + x₂, r₅ = x₀. Cutting the link from 0 to 3 changes the residual from zero to −x₀.

For equal speeds in the inhibitory system, start from the span of the all-ones vector and close it under the quadratic term Q(x) = x ⊙ (Mx), where ⊙ means componentwise multiplication. To do this over rational vectors, add every cross term u ⊙ (Mv) + v ⊙ (Mu) for pairs of basis vectors, keeping independent columns until the dimension stops changing. Each step can increase dimension up to six. The orthogonal complement gives identities on the resulting subspace. This discovers a sufficient invariant linear space. It does not enumerate every possible nonlinear invariant.

Milfoil checks that every recovered identity annihilates each allowed derivative, even when the drive, basis coordinates and quadratic monomials are treated as independent coefficients. Python generates these terms and checks the rational matrix products. The search for a linear subspace was our choice. The medium does not call the solver.

[Search for incoming relations](discover.py) · [Search for collective motion](hidden.py) · [All bases](hidden.json)

### Network 954

The links are AC, AE, AF, BC, BE, BF and CD. Write A = B = C = u, D = v, E = F = m. Under a shared drive a(t) and shared coupling g(t), with a common time scale, the site law is xᵢ′ = a − xᵢ(1 + g rᵢ). If 2m = u + v then A, B and C all receive 2u + v. The resulting derivatives are

- u′ = a − u − g u(2u + v)
- v′ = a − v − g uv
- m′ = a − m − 2g um

Substitution gives 2m′ = u′ + v′. The identities hold throughout motion from a uniform start, including under the common time-varying input tested here. A and C cannot be exchanged by a graph symmetry because C has a degree-one neighbor and A does not.

With arbitrary positive site speeds or unbalanced initial states the identities need not hold during the transient. At constant unit drive and coupling, global convergence to the same fixed point restores them. At that point v = 1/(1 + u), m = 1/(1 + 2u), and 2u³ + 3u² + u − 1 = 0. This polynomial is strictly increasing on the positive half-line and changes sign between zero and one. These equations identify the exact readings independently of rounded simulation outputs.

### All 720 first-crossing orders

Start each site between 1/64 and 1/16 at constant unit drive in the inhibitory case. All six values remain in [0,1]. Until a site first reaches 1/8, its derivative divided by its speed lies between 1/4 and 1, since it has at most five neighbors. Its first passage lies in [1/(16kᵢ), 7/(16kᵢ)]. Assigning speeds 8⁵, 8⁴, 8³, 8², 8, 1 produces strictly disjoint windows. Permute those speeds to realize every order. The threshold is for measurement only. This says nothing about arbitrary discrete instruction reorderings. The rate range is intentionally wide.

[Bounds and three simulations](timing.json) · [Exact speed and ordering checks](timing-checks.json) · [Additional quadratic bounds](challenge-checks.json)

### Disturbances and downstream use

Each added downstream site follows the inhibitory law with one incoming connection. One reads A and the other C. They have identical starting levels and no feedback. With the altered start, the largest sampled downstream difference was 0.03775. Doubling C's speed produced 0.00436. Each fell below 10⁻⁸ by model time 40. Cutting CD instead gave 0.09808 at time 40. These are sampled numerical effects. The downstream sites were added by us to test interchangeability. The equality and mean identity are already present without them.

[Simulations](challenge.py) · [Recorded trajectories](challenge.json)

## Removing all matched numerical coefficients

Two controls separate incident strengths from response speeds.

First, the inhibitory fixed-point calculation for graph 954 was repeated with one link strengthened by 1% in both directions, for each of the seven links separately. A joint change used strengths 1.01 to 1.07. Exact rational boxes bound A − C and 2E − A − D. If an interval excludes zero, that identity fails. A box containing zero does not establish exact equality. With A–E strengthened, the A − C interval is [−0.00087946232914, −0.00087946232909]. [Checks](tolerance.py) · [Bounds](tolerance.json)

Second, replace the common law by xᵢ′ = αᵢ − βᵢxᵢ − Σⱼ wᵢⱼ xᵢxⱼ. For each of the 112 connected graphs we use different primes for every source αᵢ, every loss βᵢ and every directed weight wᵢⱼ. We also test the control with the same weight at both ends of a wire but different weights on different wires. Positivity and convergence follow by the same bounding argument as for inhibition, using upper bounds αᵢ/βᵢ and log row sums Σⱼwᵢⱼxⱼ / (βᵢ + Σⱼwᵢⱼxⱼ) strictly below one on the bounded box.

Seek a vector c that cancels every pair interaction whatever the site values. For each edge ij this requires cᵢwᵢⱼ + cⱼwⱼᵢ = 0. A nonzero vector on a connected graph cannot have any zero coordinate. Milfoil tests whether the edge equations force c₀ = 0. A counterexample yields all the coefficients. Exact matrix rank checks the result independently.

For a tree, begin with any nonzero c₀ and propagate cⱼ = −cᵢwᵢⱼ/wⱼᵢ outward. There is exactly one way to reach each vertex. The resulting identity is

    Σᵢ cᵢ xᵢ′ = Σᵢ cᵢ (αᵢ − βᵢ xᵢ).

At rest the right side is zero. Its positive and negative coefficient groups give a weighted equality. The arbitrary scale of c changes neither the equality nor the subspace it defines. During motion the identity holds as written. Cancellation even works if each xᵢxⱼ is replaced by any one shared edge signal qᵢⱼ, potentially different on every wire. Existence and attraction of an equilibrium are separate questions for those other laws.

Every cycle must have compatible signs and a product of directed weight ratios equal to one. Odd cycles fail the sign condition. For the distinct primes even a single simple even cycle fails by unique factorization. Equal end strengths admit balances on all 17 connected bipartite types. With all coefficients distinct, exactly the six trees remain. Other choices of distinct weights could satisfy a cycle product. The search covers linear elimination of all pair terms. Failure does not exclude other invariants. [Weights and witnesses](distinct.json) · [Solver inputs](distinct-checks.json)

## Reproduction

Run in a copy of this folder using Milfoil 0.1.0.dev38, Python 3.13.2 and the dependency versions in [replay.json](replay.json). The first two scripts use the milfoil executable on PATH. The remaining checks use its standalone agent interface. Run only the last command to replay the stored evidence. It checks solver status, validates returned Z3 witnesses and compares each complete evidence entry. The separate nine-experiment conversational inquiry, numerical trajectories and analytic convergence arguments are outside that replay.

```sh
set -e
(cd bare && python3 anonymous.py && python3 order.py)
for step in discover enclose hidden inhibit challenge timing tolerance distinct visual
do
  python3 "$step.py"
done
python3 replay.py
```
