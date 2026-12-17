# Which new measurements are unavoidable?

[Findings](README.md) · [Experiment](experiment.html) · [Milfoil results](replay.json)

## Scope and input

The two synthetic factors come from [Nietslov at de2dfad](https://github.com/mikkokotila/nietslov/tree/de2dfadbd71ff5697cf321e55b20aecef6a56b98/interpretation). Each has 54 distinct four-token records, of which 32 work and 22 fail. [freeze.py](freeze.py) extracts the records from the original observations, learned split and completed probes. We inherit the earlier inference of a product of two parts. We do not infer independence again. A failure is an experimentally rejected record that the old equalities accept. The records themselves carry consistent labels.

Three inputs have separate roles.

- [records.json](records.json) supplies unlabeled incidence and local outcomes in distinct fields. The decomposition receives only incidence. Outcomes enter when testing adequacy.
- [previous.json](previous.json) contains the eight earlier signed identities, one per local failure left after pair measurements. The direct calculation takes each separately. The exhaustive calculation never reads these identities or the old forbidden fragments.
- [key.json](key.json) decodes observations solely for the final simulation. The same simulated population underlies the observations and the check.

## 1. A broken identity already has two roles

Let X be the finite set of records, P its successful subset, and H the old real vector space of measurements on X, including the constant. A candidate vocabulary V contains H. The laws available in V are all equations f = 0 with f in V and f zero on P. Adequacy means that each failure t violates at least one such equation. We are testing exact equalities, with no noise, tolerance, inequalities or arbitrary decision functions.

A signed balance w has support in P together with t, has coefficient 1 at t and satisfies

~~~text
sum over x of w(x) h(x) = 0    for every h in H.
~~~

This is precisely a proof that the old laws must admit t. In a matrix of basis readings, the row of t is a linear combination of rows from P. Conversely, if that combination does not exist, a linear functional annihilating the rows of P and separating t exists by extending a basis. The same argument applies to V. Hence **V repairs t exactly when it breaks every such balance for t**.

One may evaluate w itself on individual records because the record labels are retained. The value of the balance on that test is the sum of the squares of its coefficients, strictly positive. Reading coefficients as values uses the distinguished record basis. It would be unavailable from compressed totals alone. The test can be a lookup on known records. It confers no extrapolation rule for unseen tokens.

[direct.py](direct.py) restricts each archival balance to its eight records. Constants, tokens and pairs have rank seven there. The lost contrast is unique up to scaling on that support. Adding just its signed column breaks that balance and leaves all four local residual failures in the span of the 32 successes. Milfoil found another reconstruction for each original failure. The [historical checks](historical-checks.json) also test uniqueness of all seven coefficient ratios per balance, existence, and the result of adding every renamed form.

## 2. Why a whole family can be compulsory

Let G contain all permutations of tokens preserving the set of available records, without the outcome labels. Such permutations act by permutation matrices on functions of records. We impose gV = V for every g in G. The individual law f need not be invariant, and the truth labels are never copied under these permutations. This is a requirement on the reuse of *syntax* across settings. It is stronger than asking a learning algorithm to respect renaming of a labeled dataset.

For a signed balance w, sum the operators preserving w and subtract the operators taking it to its negative. Call the resulting matrix S. Whenever S has rank one, the calculation gives

~~~text
S f = |Stab(±w)| w (wᵀ f) / (wᵀ w).
~~~

Indeed S is symmetric by inversion and maps w to the size of its signed stabilizer times w. Rank one then gives the displayed formula. A law excluding t has wᵀ f = f(t) ≠ 0. Every G-stable V containing f therefore contains w and its entire orbit span. This forces a measurement before anyone chooses a recipe for a replacement feature.

For the first archived balance in each part the signed stabilizer has 96 elements, wᵀ w is 8, and S = 12 wwᵀ. The 108 distinct signed forms span 16 dimensions. The old pair space has dimension 34. Its sum with those 16 directions is adequate and has dimension 50. The lower bound and matching construction give the least adequate extension of pairs. For each of the four residual failures per part, the exhaustive analysis below also produces a balance supported purely in that same 16-dimensional family.

[Direct results](direct.json) show 5 archival proofs with orbit dimension 16 and 3 with dimension 20. The latter have 162 distinct signed forms and a rank-two S. Taking all their translates would include four optional directions. The intersection of the four archival orbit spans on each side has dimension 16. The necessity proof uses the rank-one calculation and adequacy, independently of this finite intersection.

## 3. Exhausting the possibilities from individual tokens

[families.py](families.py) enumerates all token permutations that preserve the record set. It prunes only impossible assignments by occurrence and co-occurrence counts and checks every complete candidate on all rows. It gets 5,184 distinct row permutations per part.

A matrix commutes with every permutation exactly when its entries are constant on the orbits of ordered pairs of records. Indicator matrices of those orbits form a basis for all commuting matrices. Here there are nine. Each is symmetric. Their products also commute with the group and hence are symmetric, so the matrices commute with one another. We split the record space into their simultaneous eigenspaces in exact arithmetic.

This enumerates **all** invariant subspaces, including possible intermediate ones. Indeed, the orthogonal projection onto any invariant subspace commutes with the permutations, so acts as a scalar on each simultaneous eigenspace. The scalar must be 0 or 1. Conversely, each whole eigenspace is invariant. This argument depends on the verified symmetry of every orbit matrix. Other data may require different mathematics.

The initial ten-dimensional space of constants and token readings is the sum of four of those spaces. The five others have dimensions 16, 16, 4, 4 and 4. We assign A through E in descending dimension then eigenvalue order, independently of labels. [families.json](families.json) records the basis columns, orbit matrices and signatures. The two sides have matching signatures. There are exactly 32 extensions per side. The earlier pair space turns out to add B, D and E. No pair or triple prescription enters the split.

### What the families mean

After the fit, [interpret.py](interpret.py) verifies this description by exact equality of spans in both parts. Every record makes two independent three-way choices U and V, plus one six-way choice. A redundant mark tells which half of the six it came from. A contrast is the difference of two choice indicators. Write W for the four independent contrasts within the halves, and S for the contrast between halves. The table uses products only to explain the recovered spaces. [Decoded tokens](interpret.json)

| Family | Independent contrasts | Dimension |
|---|---|---:|
| A | U × V × W | 16 |
| B | U × W and V × W | 16 |
| C | U × V × S | 4 |
| D | U × V | 4 |
| E | U × S and V × S | 4 |

For example, the first balance on the left changes 0 against 4, 7 against 10 and 5 against 24 while keeping 6 fixed. Its signed coefficients equal the product of those three differences on all 54 records. The three-way contrast is recoverable from the failure before invoking a product as its interpretation.

## 4. From individual contradictions to a logical requirement

For a balance w, collect the families on which w has a nonzero response. Any successful extension must include at least one of them. Conversely, if an extension meets this demand for every balance, no failure can remain. This is a necessary and sufficient condition, with no simplicity score.

[clauses.py](clauses.py) solves for balances annihilating H and every family outside a proposed support. It retains inclusion-minimal supports and a rational witness for each, scaled to primitive integers. A smaller support gives a stronger disjunction. Every subset is then checked by a second, direct calculation of the equalities vanishing on all successes. [clauses.json](clauses.json) contains both results.

On each side all the constraints reduce to three irredundant ones, A, B and C or D or E. There are seven adequate extensions, three inclusion-minimal. A and B have separate rank-one certificates. For the third balance, the signed stabilizer sum has rank three. The orbit spans 12 dimensions, but any of three four-dimensional projections can break that balance. [transport.py](transport.py) checks these identities, projections and the weaker symmetry control. [Transport evidence](transport.json) · [Solver checks](transport-checks.json)

With the 32 positives fixed, exactly 16 of the 231 pairs of failures already imply the full requirement on each side. No singleton does. This count is retrospective. The experiment identifies no guaranteed way to pick one of those pairs before seeing labels.

| Available measurements per part | Dimension | Local errors | Full records admitted |
|---|---:|---:|---:|
| Individual tokens | 10 | 22 | 2,916 |
| Through pairs | 34 | 4 | 1,296 |
| Only the compulsory additions A and B | 42 | 4 | 1,296 |
| A and B with any one of C, D or E | 46 | 0 | 1,024 |
| Through pairs, plus A | 50 | 0 | 1,024 |

Pairs and the compulsory additions make disjoint sets of four local errors. [validate.py](validate.py) transfers the family selections from each side to the other, refits equalities with that side's 32 positives, then checks all 2,916 complete candidates by decoding the records and running the original finite criteria. All nine combinations of minimal selections have zero omissions and zero extras. [Simulation audit](validation.json)

## 5. What changes if we change the premises?

**Change names alone.** [rename.py](rename.py) scrambled token names and record order independently in all four cases, rebuilt the spaces, and aligned them by equality of spans. All 80 error lists matched after reversing the record permutations. Family letters are local display labels. [Relabeling audit](rename.json)

**Hide redundant marks.** Removing the two most frequent tokens in each part preserves distinct records and the exact spans of the single and pair measurements. The remaining incidence permits 51,840 row permutations. The five missing families merge into three, A+C, B+E and D, with dimensions 20, 20 and 4. Both larger spaces become necessary and together suffice. There is now a least adequate extension of singles, with 50 total dimensions. Giving the raw tokens a role as names carries information beyond their span as measurements.

**Allow outcome-specific vocabularies.** Only four renamings per side preserve all labels. A column zero on successes and one elsewhere suffices. Double its value on the orbit of the first residual failure under these four permutations. Both columns respect all four permutations. They are independent modulo the old ten-dimensional space, so the two successful one-column extensions intersect exactly in that old space. The labels can force some enlargement while forcing no particular new direction. If the requirement were simply to represent a fixed numerical target rather than classify by equalities, the question would change.

**No retained structure.** If the very same record must both work and fail with every condition held fixed, no deterministic new feature of that record can repair the inconsistency. Splitting a context, rejecting a label or changing the law would require a premise about what may change. The finite theorem supplies no such premise.

## 6. Milfoil and reproduction

[checks.py](checks.py) asks Milfoil's Z3 backend about both sides at every minimal adequate and maximal inadequate choice for each failure. Monotonicity covers the interiors. It also checks the consequences and sharp dimension bounds of the resulting logical conditions. [Balances](balance-checks.json) · [Necessity](necessity-checks.json)

[replay.py](replay.py) reissued 562 claims. There were 338 supported targets and 224 expected counterexamples. All assumptions were satisfiable. [lib.py](lib.py) checks every returned assignment against the original constraints using rational arithmetic. The numbers count solver claims, not independent samples. The group calculations and universal arguments are separate from the solver checks.

[information.py](information.py) independently evaluates 504 proposed readings in 12 Milfoil comparisons. Choose a side of one of the three displayed balances per part with odds 1 to 1 or 3 to 1, then choose a uniform record on that side. Read one noiseless sensor at unit cost. For A, every token and pair reading gives zero information about the side. The sign gives 1 bit at equal odds and about 0.811 bits at skewed odds. These are designed sampling conventions. The sign reads a complete known record, so equal cost does not measure computational efficiency. [Results](information.json) · [Requests and rankings](rankings.json)

The separate Milfoil chat inquiry and its retry both stopped after five minutes of provider inactivity. Neither returned an answer or claim envelopes. All Milfoil evidence here comes from the direct agent evaluations and information comparisons.

The archived computation used Python 3.13.2, SymPy 1.14.0, Milfoil 0.1.0.dev51 and Z3 5.5.0. Use a Python environment containing those packages. Keep assertions enabled. To regenerate from the checked-in inputs run the following in this directory.

~~~sh
for f in families clauses checks transport direct information validate rename interpret replay panel
do
  python3 "$f.py" || exit 1
done
shasum -a 256 -c SHA256SUMS
~~~

To extract inputs again from the prior study, run `python3 freeze.py ../interpretation` first. The interactive page uses the frozen results and runs offline. Exact model assignments may vary across solver versions. The checksum comparison tests a byte-for-byte regeneration in the recorded environment.
