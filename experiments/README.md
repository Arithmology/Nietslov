# Learning from observations

## Which integer edge tuples realize a tetrahedron?

```sh
nietslov run integer-simplices --output simplices
```

No external dependencies. For diameters 1 through 6, enumerate every
labeled assignment independently, check strict triangle inequalities
and the Cayley–Menger determinant, then count the vertex orbits.
For the integral minimum, replay the engine's exclusions and check
the witness against a separate area formula and the same determinant.

All eight counts through diameter 4 passed at default work, up from
zero. Across seven release batches of 80 statements, median time rose
from 5.8 to 653.3 ms including discovery and proofs. Identical compiled
requests took 644.3 and 643.2 ms with identical replies.

Both unlabeled counts at diameters 5 and 6 passed at default work.
The labeled counts exhausted that budget. With 20 million units all
four matched enumeration. The same allowance yielded a replayable
minimum diameter of 117 with integral areas and volume.

## What do mixtures and absorbing states determine?

```sh
nietslov run state-values --output values
```

No external dependencies. Compare two-player games against matching
uniform strategies and potential-outcome tables against attainable
bounds from their marginal totals. Check fixation in populations of
two through four using symmetry under exchange of types.

The new statement reader answered all 18 controls, up from zero.
All agreed and replayed. Zero work produced no proofs. Across seven
release runs of 180 JSONL requests, median statement time rose from
8.3 to 55.9 ms including proofs. Identical compiled requests took
47.5 and 47.9 ms with identical replies.

## Which position constraints determine a path or cycle statistic?

```sh
nietslov run cyclic-positions --output positions
```

No external dependencies. Compare labeled arc gaps, nonnegative
walks, area sequences, bracelet orbits and cyclic scores. Independent
controls enumerate complete step strings, extend the area sequences,
mark all images of each bracelet and evaluate local scores directly.

All 30 new answers agreed with their controls and replayed, up from
zero. Zero work produced no proofs. Across seven runs of 300 release
JSONL requests median statement time rose from 14.6 to 109.3 ms
including proofs. Compiled requests took 95.2 and 101.2 ms with
identical replies.

## Can a generated family reuse an existing finite search?

```sh
nietslov run finite-families --output families
```

No external dependencies. Twelve questions compare statement intake with
independent controls. Enumerate subsets and triples, compare commuting
permutations directly, and explore graphs by walking edges. For repeated
labels enumerate physical draws or weight subsets of positions by the
number of ways to fill them. On the small board, a straight tromino
leaves a straight row which the bent piece cannot fill.

The previous release answered 0/12 from the statements. All 12 now agree
with the controls and replay natively. Zero work gives no proofs.
Over nine alternating release batches of 120 JSONL requests, median
statement time rose from 7.44 to 30.08 ms including search. Submitting
the same compiled problems took 25.04 and 25.24 ms respectively and
produced byte-identical replies.

For long frequency sums, a chain of running totals let the engine merge
equivalent partial samples. Independent blocks left more live counts
and exhausted the table budget on cases the chain could complete.
Repeated references to the same family and label share their definition.

## Which finite observations determine a conditional statistic?

```sh
nietslov run conditional-samples --output observations
```

No external dependencies. Across six parameter settings compare a
weighted vote, a latent gain, die pairings, a sum over coprime pairs,
spin interactions and directed currents. The controls enumerate the
choices, test each deletion directly and build Pascal's triangle
independently of the engine.

The previous reader answered 0/36 and the new one answered 36/36.
Every answer agreed and replayed. Zero work produced no proofs.
Over seven batches of 360 release JSONL requests, median statement
time increased from 22.4 to 890.3 ms including discovery and proof.
Identical compiled requests took 1,229.6 and 898.8 ms with identical
replies. Timings varied under concurrent workloads and do not establish
a speedup.

## Which indexed sums admit certified extrema?

```sh
nietslov run indexed-sums --output extrema
```

No external dependencies. Vary family size from six to eleven.
Controls use the edge optimum on a cycle, the two-level minimum for
fourth powers of pair differences, Shapiro's inequality in this range,
the unit circle hexagon and the uniform three by three matrix.

The previous statement reader answered 0/30. The new reader answered
24/30 with native replay and no proofs at zero work. Cycle products
and fourth powers for sizes nine through eleven were represented
correctly but had no certified bound, even with 100 billion work.
They remain in the output as `larger_sums`.

Across seven runs of the 24 successful controls repeated ten times
in release mode, median statement time rose from 8.0 to 103.8 ms
including proofs. The same compiled requests took 86.1 and 86.6 ms
with identical replies.

## Can binary tables express relations, compositions and synchronous updates?

```sh
nietslov run finite-transitions --output transitions
```

No external dependencies. Enumerate all binary relations and all
operation tables on two and three labels. Compare every comparable
pair of words for monotonicity and permute the words after a fixed
start to count closed walks that visit each word once. For two return
times, update every five-bit pattern by cyclic shift and exclusive OR.

All ten independently computed counts matched the installed manifest
results and passed native replay. Direct discovery from the statements
answered none. Across nine alternating release pairs, 100 statements
took a median 14.79 ms before and 111.46 ms with inference and proof
generation. The 100 compiled requests took 111.14 and 109.68 ms,
respectively, with byte-identical replies.

## Which local curve observations and orbit conditions suffice?

```sh
nietslov run polynomial-curves --output curves
```

No external dependencies. Across six scales, compare exact two-cycles
of reflections, polynomial crossings, circle tangents and coefficients
of a simple eigenvalue. Controls use the two parameters of the crossing,
perpendicular radii and the quadratic formula for a two by two matrix.

The previous statement reader answered 0/24. All 24 new answers agreed
with their controls and replayed. Zero work produced no proofs. Across
seven runs of 240 release JSONL requests, median statement time rose
from 7.5 to 107.4 ms including proofs. Identical compiled inputs took
63.0 and 64.0 ms with identical replies.

Six further controls ask for the largest squared separation of a
two-cycle of w²−k. The two distinct points have sum −1 and product
1−k, so their squared separation is 4k−3. The reader recovered the
orbits but the engine certified none of these bounds at default work.
These failures remain separate in the experiment output.

## What do matrix relations and rank conditions determine?

```sh
nietslov run matrix-relations --output relations
```

No external dependencies. Across six scales, test a rectangular array
with vanishing minors, approximation by a product of two matrices, a
trace with two possible values, a noncommuting matrix relation and a
commutative multiplication table. Independent controls use proportional
rows, discarded singular values, the two diagonal choices, conjugacy
and the action on an ideal and its quotient.

The previous statement reader answered 0/30. All 30 new answers agreed
with the controls and replayed. Zero work produced no proofs. Across
seven release runs of 300 JSONL requests the median increased from 21.8
to 98.1 ms including proofs. Identical compiled requests took 84.4 and
80.7 ms with identical replies.

## Which labeled choices satisfy the same incidence constraints?

```sh
nietslov run incidence-rows --output choices
```

No external dependencies. A choice contributes once to each row that
contains it. Compare counts on two-row boards to the recurrence obtained
by filling the first column. Enumerate all game outcomes for two league
sizes, all permutations of nine labels for common line sums, all signed
three-by-three arrays for prefix bounds and all binary ones for the
largest support with restricted intersections.

A chain of equalities proves a common sum when the graph on the sums is
connected. Permuting terms within a sum preserves its vertex. Each draw
position can occur only once per sum. Disconnected components cannot
justify one common value.

Direct discovery from the statements answered none. All ten inferred
answers agreed with independent controls and passed native replay. In
nine alternating release pairs, 100 statements took a median 6.14 ms
before and 13.72 ms after, including proof generation. The 80 compiled
requests already supported by both releases took 9.68 and 10.17 ms,
respectively, with identical replies.

## What can integrals and coefficient observations determine?

```sh
nietslov run polynomial-observations --output observations
```

No external dependencies. At six different scales, check definite
integrals, coefficient cancellation, the bending energy of a clamped
spline, velocity bounds from a sum of squares, weighted derivative
energy and approximation error. Independent values come from direct
integration, interpolation, Bernstein's inequality on unit projections
and orthogonality of Legendre polynomials.

The previous statement reader answered 0/36. All 36 inferred answers
matched and replayed. Zero work produced no proofs. On identical
compiled inputs 30 replies were unchanged. The other six previously
stopped without a bound when a cross product carried a factor of two.
Both releases gave the same answers as the new proofs on expanding
those products into the two orders.

Across seven release runs of 360 JSONL requests, median statement time
increased from 8.8 to 197.2 ms including discovery and proof construction.
Compiled requests increased from 91.9 to 112.9 ms with six more proofs.

## What can coordinate measurements and fixed endpoints determine?

```sh
nietslov run linear-measurements --output signals
```

No external dependencies. Across six scales, check signed vector
combinations, a determinant, a squared loading norm, the two squared
entries consistent with lag products, spring energy and the largest
second difference. Independent controls use given coordinates, the
symmetric sums of two squared terms and equal first differences.

The previous statement reader answered 0/36. All 36 inferred answers
agreed with their controls and replayed. Zero work produced no proofs.
Across seven release runs of 360 JSONL requests, median statement time
increased from 19.6 to 318.8 ms including proofs. Identical compiled
requests took 313.3 and 292.8 ms and gave identical responses.
Timings overlapped other tests.

The separate endpoint study uses the last lag of four coefficients.
Only the two endpoint coefficients contribute. Their product in
absolute value is at most half the total sum of squares. Two of six
cases closed at default work. Four exhausted it. All six agreed with
that bound and replayed with ten million work units.

## Which finite decisions attain the optimum?

```sh
nietslov run assignment-tables --output choices
```

No external dependencies. For sizes three through six, enumerate all
two-agent allocations, individual depot locations, permitted schedules
and directed tours. For real transport the cheapest routes into each
destination simultaneously exhaust both supplies. Their prices give a
lower bound and the corresponding shipments attain it.

A schedule pays each job's own weighted duration, plus the duration of
every earlier job times the later weight. A tournament with no directed
triangle orders the jobs. In a tour, one incoming and one outgoing arc
at every vertex give a cycle cover. An exit from every nonempty proper
subset forces a single cycle. Follow tight transitions back through the
optimal path table to recover its arcs, then check every original row.

All 20 answers passed native replay at default work. Direct discovery
from the same words answered none. In nine alternating release pairs of
200 requests, median statement time rose from 13.43 ms to 213.54 ms
including proofs. Compiled value requests took 194.10 ms before and
165.71 ms after, with byte-identical replies. These are local timings
under concurrent load.

## What can moments and partial independence determine?

```sh
nietslov run finite-moments --output moments
```

No external dependencies. Across six scales, generate two-atom measures,
Bernoulli collision probabilities, bounded fourth moments, pooled
components and mixtures. Check each observation against independent
distributions. Also compare minimum and maximum probabilities of every
count from two through five pairwise independent fair bits against an
unrestricted law on all bit strings.

All 36 count extrema agreed. The full laws used 372,566 work units
combined and the count laws used 51,156. Choosing sites uniformly
conditional on each count reconstructed the objectives and all four
two-bit cell probabilities on the 36 witnesses. The unrestricted laws
are controls only. All 66 inferred answers replayed, up from zero.
Zero work returned no proofs.

Across seven release runs of 660 JSONL requests, median statement time
rose from 16.9 ms to 1,373.7 ms including solving and proof construction.
On identical compiled inputs the medians were 1,255.5 and 1,182.8 ms
with identical replies. Runs overlapped other work.

In a separate Lean check on the first three binary mixture controls,
the previous exporter reached its algebra limit on two examples, once
during elimination and once after splitting on the two roots. Using
the same Lean ring step allowance as other polynomial identities verified
all three generated theorems. The engine's work budget is unchanged.

## What do metric data determine about a figure?

```sh
nietslov run metric-data --output figures
```

No external dependencies. Scale a right triangle, equal-area box
constraints, two points on a tangent circle, two disks, a rectangle
and a pair of triangle centers. Independent controls use side sums,
AM-GM, reflection, diameters and diagonal or edge midpoints.

All 42 responses agreed with their controls and replayed natively.
No proof was produced at zero work. The previous statement reader
answered none. Across seven release runs of 420 JSONL requests, median
statement time rose from 11.2 to 74.0 ms including solving and proof
construction. Identical compiled inputs returned identical evidence.
Their median time increased from 58.4 to 62.6 ms during concurrent work.

## Which assignments obey the local constraints on a labeled graph?

```sh
nietslov run neighbor-statistics --output neighbors
```

No external dependencies. Enumerate the subsets of two rows with one
to four columns using bit masks. Count the empty set and check both
directions of adjacency before averaging the number of occupied sites.
On a cycle of four vertices enumerate all assignments of three to five
colors. Check endpoint inequalities and even totals before counting an
inclusive union of color equalities.

The previous reader answered none. All seven answers matched the two
independent enumerations and passed native replay. Across 36 alternating
release measurements of 70 requests each, median statement time including
proof generation rose from 9.85 ms to 36.76 ms. The same compiled problems
took 34.52 ms before and 33.76 ms after, with byte-identical replies.

## Can polynomial observations retain their pairing through inference?

```sh
nietslov run observation-tables --output tables
```

No external dependencies. For seven scales, compare the uniform error
of a line, a weighted regression, two simultaneous observations and the
second iterate of a quadratic. Midpoint symmetry bounds the uniform
error. Weighted residuals are orthogonal to the two affine basis terms.
In the remaining controls use linear extrapolation and evaluate a known
quartic directly.

The previous statement reader answered 0/28. All 28 new answers agreed
with the controls and replayed natively. Zero work produced no proofs.
In seven release runs of 280 JSONL requests, median statement time
increased from 7.0 ms to 87.8 ms including proof construction. On
identical compiled inputs the medians were 87.4 and 81.1 ms, with
identical responses. The timings include concurrent work.

## Which integer relations determine a count or extremum?

```sh
nietslov run integer-relations --output integers
```

No external dependencies. Across seven sizes, check a square condition,
a signed sphere, two shared boxes, determinant and trace filters and
a payment with equal group counts. Also count distinct decompositions
as an unordered pair of positive powers. Independent controls enumerate
the relevant entries or use triangle counts.

Direct text and the preceding manifest reader each answered 0/44. All
44 new statement results matched their controls and replayed natively.
No request yielded a certificate at zero work. With seven fresh release
JSONL processes per mode, each repeating all 44 inputs ten times, median
statement time rose from 18.4 to 742.1 ms including proofs.

On identical compiled inputs, the preceding engine answered 39/44. The
five remaining lower endpoints did not have a witness. Tightening integer
bounds to respect square values recovered all five, with the original 39
responses unchanged. The median for 440 compiled requests was 818.6 ms
before and 777.4 ms after. Runs overlapped other work, so the timing
difference does not establish a speedup.

## Can one sampling law govern both the condition and the observation?

```sh
nietslov run named-samples --output selections
```

No external dependencies. For populations of four to six, enumerate
pairs and triples of distinct labels directly. Compare a conditional
squared difference on a draw, the count of subsets avoiding an arithmetic
progression and the disjointness of two independent subsets conditioned
on equal medians. For two-person panels, comparing totals is an
independent test for equality of the medians.

All nine answers matched enumeration and passed native replay. The
previous reader answered none. Over nine alternating release runs of
90 requests, median statement time including proof generation went
from 5.29 ms to 12.56 ms. The same compiled requests took 10.27 ms
and 10.11 ms and returned byte-identical replies.

## Which observations follow from the whole sequence?

```sh
nietslov run indexed-statistics --output statistics
```

No external dependencies. For seven starting values or periods, compare
means, sample variance and sums of squares centered at the median with
the closed moments of an arithmetic progression. The boundary conditions
specify both ends of a progression. One complete residue cycle has mean
equal to half its largest entry.

Direct text and the preceding manifest reader each answered 0/35.
All 35 statement results matched their controls and replayed natively.
No request yielded a certificate at zero work. With seven fresh release
JSONL processes per mode, each repeating all 35 questions ten times,
median statement time rose from 8.8 to 38.9 ms including proofs.
Identical compiled requests took 32.2 and 32.0 ms with equal evidence.
An early reading dropped a square on a median and produced an incorrect
answer. The corrected translation retains the exponent and is checked
with nonunit medians. Conflicting lengths and denominators stay open.

## Which coefficients follow from the equations at zero?

```sh
nietslov run coefficient-statements --output series
```

No external dependencies. Compare seven degrees of five series against
independent geometric, exponential, harmonic, coupled and rational
coefficients. The engine receives the original equations, initial data
and requested coefficient. The controls remain outside the compiler.

Direct text and the preceding manifest reader each answered 0/35.
All 35 statement results matched their controls and replayed natively.
No request yielded a certificate at zero work. In seven fresh release
JSONL processes per mode, each repeating all 35 questions ten times,
median statement time rose from 8.4 to 23.5 ms including the new proofs.
Identical compiled requests took 15.5 and 17.0 ms with equal evidence.
An undetermined current term or a singular denominator remains unsupported.

## Can weighted networks share one indexed representation?

```sh
nietslov run network-statements --output networks
```

No external dependencies. For seven choices of a weight, compare series
conductances, a two-arc cut, absorption probabilities, discounted payouts
and independent stationary samples. Compute controls by adding series
resistances, taking the smaller capacity, counting one-step odds and
multiplying the two stationary masses in each order. Only the statements
reach the engine.

Direct text and the preceding manifest reader each answered 0/35.
Statement manifests answered all 35 with native replay and none with
zero work. Median release time for 350 statement requests rose from 8.3
to 32.7 ms including proofs across seven fresh JSONL processes. Identical
compiled controls took 23.8 and 23.1 ms respectively with unchanged
evidence. The measurements include startup under concurrent load. Missing
boundary paths and invalid transition weights stay unsupported.

## Do the endpoints of a finite sample touch?

```sh
nietslov run binary-words --output words
```

No external dependencies. Count strings with no consecutive zeros
and find the conditional mean number of changes. For lengths four
through six, compare a line with a labeled circle. The independent
control enumerates assignments and appends the first bit only for
circles. The reader expresses the same observations with indexed sums.

The prior reader answered 0/12. All 12 answers matched enumeration
and passed native replay. Separate Lean checks on the compiled problems
passed for all 12. In nine alternating release runs of 120 requests,
median statement time went from 6.33 ms to 23.42 ms including discovery.
The identical compiled problems took 19.48 ms and 19.77 ms, with
byte-identical replies.

## Do arithmetic questions preserve endpoints and alternatives?

```sh
nietslov run arithmetic-statements --output arithmetic
```

No external dependencies. For seven choices of a divisor, enumerate
short intervals directly. Compare an exclusive divisibility count,
overlapping alternatives, a square congruence with a noncanonical
representative, a least multiple and two small power evaluations.
The controls never choose the period or the order of the search.

Direct text and the preceding manifest reader each answered 0/42.
All 42 statement answers matched the direct controls and replayed
natively. None returned a certificate with zero work. In seven fresh
release JSONL processes per mode, each repeating all 42 inputs ten
times, median statement time rose from 14.9 to 23.7 ms including new
proofs. Identical compiled requests took 19.8 and 18.8 ms respectively
with unchanged evidence. Ambiguous alternatives stay open.

## Do coordinate observations preserve every possible value?

```sh
nietslov run coordinate-statements --output geometry
```

No external dependencies. Across seven scales, check a perpendicular
bisector, a pair of reflected points, a translated circle and both
ordinary and oriented circumcircles. The independent controls use reflection,
axis intercepts and the length of the objective gradient. The oriented
case must retain both signs.

Direct text and the preceding manifest reader each answered 0/35.
Statement manifests answered all 35 with native replay and none with
zero work. For seven fresh release JSONL processes per mode, each repeating
all 35 questions ten times, median statement time rose from 22.0 to
73.2 ms including proofs. Identical compiled requests took 71.0 and
75.3 ms with unchanged evidence. The latter timings varied from 54.3 to
307.7 ms under concurrent load. Incomplete distance lists, negative
ordinary distances and dimension mismatches stay unsupported.

## Can ordered lines express and count finite arrays?

```sh
nietslov run ordered-lines --output arrays
```

No external dependencies. A separate enumerator visits every assignment
of two or three symbols to rectangular arrays of sizes 2 by 3, 3 by 2
and 3 by 3. It tests weak increase across each row and either strict or
weak decrease down each column. Direct search solved 0/12. Statement
manifests solved 12/12 with native replay, including empty families.
Separate Lean replay checked eight. The four nine-cell counts use
factored search, which has no Lean exporter.

Comparing neighbors suffices by transitivity. For two increasing
rows, an upper entry lies between its two lower neighbors exactly when
the alternating lower and upper entries form a nondecreasing line.
A finite count with only comparisons can use the same expression graph
as a sum once the small reader runs out of coordinates. The count still
pays for the enumeration or the reachable states. Insufficient work
does not establish an empty family.

## Can a group of entries determine an observation?

```sh
nietslov run aggregate-statements --output groups
```

No external dependencies. For six choices of scale, use both orders of
a known pair to check power sums, pairwise differences and a rational
image. Count ordered triples by enumerating their first two entries.
Coordinate axes attain the requested sphere and frame maxima, while the
origin attains each plane minimum. The controls supply no solver inputs
beyond the statements.

The preceding reader and direct text each answered 0/42. Statement
manifests returned all 42 expected answers with native replay, and none
at zero work. In seven fresh release JSONL processes per mode, each
repeating the 42 questions ten times, median statement time rose from
9.2 to 69.3 ms including inference and proofs. The same compiled requests
took 60.9 and 60.6 ms respectively with identical evidence. Unsupported
domains, mismatched counts and missing rational witnesses remain explicit
limits of this approach.

## Can a polynomial identity supply its own degree bound?

```sh
nietslov run identity-statements --output identities
```

No external dependencies. Vary a shift and two coefficients of a hidden
quadratic. Compare its independently evaluated observations with questions
giving only a forward difference, centered second difference or mixed
derivative and shift. In twelve cases a free constant cancels from the
requested difference. The engine gets no degree or coefficients of the
unknown polynomial. The existing operator solver infers a bound, checks
consistency and proves which observations are fixed.

Direct text and the preceding manifest reader each answered 0/48.
All 48 inferred answers matched the controls, replayed natively and
remained unanswered with zero work. In seven fresh release JSONL processes
per mode, each repeating all 48 inputs ten times, median statement time
rose from 17.1 to 46.4 ms including proofs. Precompiled operator requests
took 37.6 and 33.4 ms respectively. All their answers, witnesses and proofs
were unchanged. These timings include startup and vary under concurrent load.

## Do repeated labels preserve conditional probabilities?

```sh
nietslov run labelled-samples --output labels
```

No external dependencies. Across five populations the experiment draws
ordered pairs with and without replacement and chooses unordered triples
of tickets. A separate loop enumerates physical positions, filters observations
and checks the resulting probabilities and conditional means. Direct search
returned 0/15. Statement manifests solved 15/15 with native replay.

For a finite sample with labels `x(i)`, the product of `x(i) - a` is zero
exactly when at least one label equals `a`. One equality per required label
tests their joint presence. Conditioning restricts the sample before its
probability is taken. Sorting the population by label permutes its positions
and induces a bijection on subsets. Choosing positions in increasing order
then gives the sorted labels while preserving every physical choice.

## Can integer comparisons establish a finite domain?

```sh
nietslov run integer-domains --output bounds
```

No external dependencies. Across six intervals the experiment independently
enumerates ordered triples, a constrained integer minimum and a conditional
expectation on signed draws. It passes the same statements to direct search
and through the manifest API. Direct search returned 0/18. The manifest
returned 18/18 with native replay and no certificates at zero work.

For integers, a strict comparison `x < y` implies `x + 1 <= y`.
Each required comparison propagates lower bounds forward and upper bounds
backward. A consistent system needs at most one simple path to justify
each bound. All original comparisons remain in the compiled problem,
and replay reconstructs the same ranges. A missing bound or inconsistent
cycle supplies no exclusion proof. The identity `d | x` iff `d | |x|`
for positive d also preserves both parity classes for signed samples.

## Does a finite sample retain its probability law?

```sh
nietslov run finite-samples --output samples
```

No external dependencies. For five ranges, compare a subset count, a
labeled assignment count, a conditional mean for independent dice and a
probability for draws without replacement. An independent loop checks all
ordered triples. It counts only increasing triples for subsets and excludes
repeated values for draws without replacement.

The direct reader returned 0/20. The statement manifests returned 20/20
correct answers with native replay. Each case checks that a new clause
prevents reuse of the original certificate and that a smaller work allowance
leaves the search uncertified.

## Can a matrix observation retain the order of its products?

```sh
nietslov run matrix-statements --output matrices
```

No external dependencies. Diagonal matrices give independent values
for power traces, shifted determinants and products of two unknown
matrices. Centered spectra, pairs of elementary matrices and rotations
of two traceless blocks give the norm controls. Exhaustive signed
cofactor expansion checks every binary matrix through order four.

The installed predecessor solved 0/46 statements and 42/46 explicit
models. Translating the statements alone recovered those 42. A small
product had lost its factors, and three symmetric families missed the
rational equality example. Trying the factored model and a rotated
pair closed all four. An early small-model proof failed replay because
the verifier re-expanded its factors. Replay now follows the spectral
certificate into the factored reader. All 46 pass native verification
and withhold certificates at zero budget. Larger powers and arbitrary
matrix identities remain limited by expression size and search.

On Apple silicon the median of seven fresh release JSONL sessions
with ten passes over 46 statements rose from 8.2 ms for 460 unresolved
requests at `52f5c85` to 284.5 ms including proof output. Translation
without the new witness or retry took 305.3 ms. Direct models took
294.3 ms before and 261.2 ms after. All previous answers matched.

## Can a Euclidean question supply its own coordinates?

```sh
nietslov run vector-statements --output vectors
```

No external dependencies. In dimensions two through six, use independent
sharp constructions. A regular simplex gives the diameter sum, squared
separation, volume and reciprocal-distance controls. An orthonormal
basis gives the Gram determinant and its two copies minimize the sum of
squared inner products. Perpendicular unit vectors and normalized sums
and differences give the signed product control.

All 35 statements produced the expected result and passed native replay.
No zero-budget request received a certificate. An initial version wrapped
the entire sum, hiding its terms from the streaming reader. A positive
auxiliary variable also missed a small separation problem. Leaving the
outer sum visible and stating positivity as an inequality recovered both.

On Apple silicon the median of seven fresh release JSONL sessions with
ten passes over 35 statements rose from 12.1 ms at `b31c3de` for 350
unresolved requests to 119.3 ms including proof output. Explicit models
took 80.7 ms and gave the same 35 answers. Additional restrictions and
unproved bounds can still yield unknown.

## Can a question give a function directly?

```sh
nietslov run function-statements --output functions
```

No external dependencies. Thirty interpolation questions vary the
abscissas, coefficients and requested evaluations. Ten inverse questions
exercise nested squares and the two quadratic branches of an absolute
value equation. Five sequences test the explicit two-term recurrence.
Controls use the generating polynomial, exact real preimages and the
sixth term as a linear combination of the initial pair. A square inner
offset gives rational squared preimages. The first control incorrectly
expected the nested radical form in this case. The corrected control
computes the reduced squares directly.

All 45 statements produced the expected result with native replay,
up from 0 at `73d47c2`. The available direct mathematical requests
already gave 45/45. A further eight equation tables check recovery of
successive odd sums against the square of the index.

On Apple silicon, median of seven fresh release JSONL sessions with
ten passes over 45 questions, the earlier statement path took 11.2 ms
for unresolved requests. Explicit models took 47.7 ms. The new statement
path took 52.9 ms including inference, solving and proof output.

## Can a question supply its own declaration?

```sh
nietslov run inferred-declarations --output readings
```

No external dependencies. Four families vary an integer from 3 to 8.
They test a symmetric expression, constrained minimization, ordered
integer pairs and a quotient identity. The controls use the elementary
identities for squares of sums and direct counting of the free integer.
The general reader answered 0/24. Statement-only manifests recovered
24/24 with native replay and no certificates at zero budget. Each
inferred declaration is included for inspection.

Release JSONL, median of seven fresh sessions of 12 passes over the 24
unchanged statements on Apple silicon. Against `ab403a8`, manifest wall
time rose from 6.6 ms for 288 unresolved requests to 32.3 ms including
the solutions and proof output. Direct text requests took 5.9 and 6.0 ms.
The additional work is in reading and solving. Coverage outside this
grammar remains open.

## What does a declaration buy over a verbatim request?

```sh
nietslov run problem-manifests --output strings
```

No external dependencies. Twelve questions count binary strings of lengths
3 through 8 with a forbidden separation of one or two. The experiment
compares untouched prose, an indexed declaration and explicit coordinates.
Enumeration of bit masks supplies an independent control after discovery.

Prose yielded 0/12. Both mathematical forms returned 12/12 correct counts,
with identical search work and successful native replay. A budget one unit
short gave no certificate in all 12 cases. This gain measures what the
declaration can express. The prose reader is unchanged.

Release comparison with `6360a0a` on Apple silicon, median of seven fresh
JSONL sessions per form, 100 passes over the 12 cases per session including
startup and output. Prose went from 8.9 to 9.5 ms, explicit coordinates
from 115.2 to 115.4 ms. Declarations including input and compiled evidence
took 138.8 ms (20% more than the previous explicit form). The old release
had no declaration interface. All 3,663 separate regression responses
remained byte-identical.

## Which weighted points fit on a sphere?

```sh
nietslov run active-sphere --output selections
```

No external dependencies. Twelve configurations vary the radius, number
of sites, separation and dimension. Control cardinalities use the site
count, simplexes, signed axes, the circle bound and the published
[three](https://arxiv.org/abs/math/0410324) and
[four](https://annals.math.princeton.edu/2008/168-1/p01) dimensional
kissing theorems. Rewards increase by one across sites. The study checks
the sum of the largest feasible rewards, native replay, alteration and
interruption. The theorem-backed cases test reduction and construction.

Release medians over six alternating pairs against `ca4ff9a`. Additional controls randomize
weights, radii, names, order and sides of comparisons. Independent exact
radical arithmetic checks every norm, pair constraint and weighted reward.

| Workload at default work | Answered | Seconds |
|---|---:|---:|
| Installed study | 0 → 12 / 12 | 0.0085 → 0.0110 |
| Varied controls | 0 → 90 / 90 | 0.0422 → 0.0649 |

The additional proofs cost time. All returned answers replayed. Native
verification rejected all 90 changed answers. Both releases left 50
damaged configurations unanswered.

## Can transitivity recover a labeled order?

```sh
nietslov run order-relations --output orders
```

No external dependencies. For three through seven labels, independently
enumerate triangular zero-one matrices, reject failures of transitivity
and count the compatible permutations of each surviving matrix. This
restores the labels for both partial and total orders. Check native
replay, changes to the count and interruption one work unit short.

Release medians over six alternating pairs against `62d8e3a`, including
startup. Additional controls reorder variables and clauses, exchange
linear and product forms, and include repeated comparisons. Direct
assignment of reciprocal pairs supplies their reference counts.

| Workload | Answered | Seconds |
|---|---:|---:|
| Installed study, default | 5 → 10 / 10 | 0.0525 → 0.0057 |
| Rearrangements, default | 106 → 108 / 108 | 0.1287 → 0.0143 |
| Rearrangements, 256 KiB and ten million work units | 88 → 108 / 108 | 0.0597 → 0.0147 |

Both releases abstained on all 50 damaged inputs at default work.
For eight through twelve labels all 22 further counts matched factorials
and [Brinkmann and McKay, Table 2](https://users.cecs.anu.edu.au/~bdm/papers/posets.pdf#page=11)
and replayed at 100 billion work units. The published counts served only
as external controls.

## Can inequalities reveal complete rows and columns?

```sh
nietslov run latin-rectangles --output rectangles
```

No external dependencies. For widths three through five, assign symbols
cell by cell and count every completed row prefix. For two rows of widths
six through nine, use inclusion-exclusion on fixed points of the second
permutation. Check native replay, altered counts and interruption.
The matching recurrence for full decompositions is described in
[McKay and Wanless, Theorem 1(3)](https://arxiv.org/pdf/0909.2101#page=3).

Release medians over six alternating pairs against `8c46d08`, including
startup. The study uses ten million work units. Other controls shuffle
names, orientations, alphabet offsets and repeated comparisons.

| Workload | Answered | Seconds |
|---|---:|---:|
| Installed study | 2 → 13 / 13 | 0.0067 → 0.0087 |
| Rearrangements, default | 32 → 144 / 144 | 0.0465 → 0.0495 |
| Rearrangements, 64 KiB and ten million work units | 16 → 128 / 144 | 0.0159 → 0.0171 |

The extra counts cost time. Sixteen cases still hit the small table
limit. Neither release answered any of 60 damaged grids. A separate
three-row control used inclusion-exclusion for the last permutation,
grouping second permutations by cycle lengths. At ten million work units
the candidate answered 15 of 20 and at one billion all 20, up from zero.
All returned counts matched. A regression test separates two residual
graphs with equal distance profiles but different numbers of matchings.

## Can distance constraints recover a cycle through all binary words?

```sh
nietslov run cyclic-words --output words
```

No external dependencies. For lengths two through four, pin zero to
all or some initial bits of the first word, including the empty subset.
A direct walk from every allowed start supplies an independent count.
It neither orders the axes nor prunes forced moves. The study checks
native replay, a changed count and work exhaustion.

Single release batches against `d76498a` with process startup. Additional
controls shuffle variables, factors, comparisons, pinned positions and
values. All returned counts matched the independent enumeration.

| Workload | Answered | Seconds |
|---|---:|---:|
| Installed study, default | 7 → 12 / 12 | 0.455 → 0.009 |
| Rearrangements, default | 41 → 96 / 96 | 1.073 → 0.039 |
| Rearrangements, 64 KiB and ten million work units | 17 → 89 / 96 | 0.065 → 0.037 |

Seven small cases still hit the table limit. Both releases abstained
on 50 altered inputs, including disconnected cycles, missing inequalities
and inconsistent coordinate pairings. A separate conflicting pair of
bit assignments retained its existing count of zero.

## Can implications count functions under composition constraints?

```sh
nietslov run conditional-choices --output choices
```

The [study](conditional_choices.rs) compares with direct enumeration
of pairs of functions on three or four points. They satisfy different
composition identities at one argument or everywhere. The last case
counts tuples of commuting maps on two points. Of the four possible
maps, only the identity commutes with every other one. This supplies
a separate count. Every result must replay and reject both a changed
count and a replay one work unit below completion.

Single release batches against `0d9ff36`, including startup. The
first sixteen study inputs use 64 KiB and ten million work units.
The last uses standard table space and one billion work units.
Additional controls vary the selectors, omit individual entries and
swap factors. Full assignments supply their reference counts.

| Workload | Answered | Seconds |
|---|---:|---:|
| Installed study | 8 → 17 / 17 | 0.010 → 0.118 |
| Additional controls, 64 KiB | 135 → 210 / 210 | 0.044 → 0.047 |
| Additional controls, 16 KiB | 84 → 209 / 210 | 0.031 → 0.036 |

The new answers take more time. One 16 KiB case still exceeded
the table limit. Applying propagation first lost 53 earlier results
at default work. Preserving small frontiers recovered all 53. On the
same 234 default requests both releases answered 230 and charged the
same work. A separate 3,663 previous responses were byte-identical.
All additional counts matched, replayed and rejected alterations.

## Can forbidden triples reveal independent affine geometries?

```sh
nietslov run affine-caps --output caps
```

The [study](affine_caps.rs) combines independent components with free
choices. Direct subset search supplies the comparison through dimension
three. For dimension four the control is Pellegrino's published maximum,
as reported in [Partitions of AG(4,3) into maximal caps](https://www.sciencedirect.com/science/article/pii/S0012365X14003069).
Only the experiment uses this value. The engine reconstructs the lines,
finds a selection and rules out larger ones. See the [proof and limits](../docs/api.md#affine-caps).

Single paired release batches against `8319e71` including startup.
Additional controls permute variables, comparisons and summands,
reverse inequalities, duplicate lines and vary the component sizes.

| Workload | Work limit | Answered | Seconds |
|---|---:|---:|---:|
| Study | 16,384 | 6 → 16 / 17 | 0.436 → 0.014 |
| Study | 1 billion | 6 → 17 / 17 | 0.517 → 0.422 |
| Additional controls | 16,384 | 19 → 72 / 75 | 1.607 → 0.032 |
| Additional controls | 1 billion | 21 → 75 / 75 | 2.675 → 1.239 |

The four largest inputs exceeded default work. The dimension-four
study case took 466,356,934 units. All 92 answers replayed and
rejected changed maxima and underfunded checks. Both revisions agreed
on 80 further changes to the constraints, including 60 that invalidated
the original optimum. Another 3,663 previous responses were byte-identical.

## Can a selection meet coverage and capacity constraints together?

```sh
nietslov run binary-selections --output selections
```

The [study](binary_selections.rs) tests two representations. Sixteen
intersecting-edge families have an independent control. If every pair
of selected edges meets, they share a vertex or form a triangle.
Removing one coverage condition permits a full star. For sixteen
binary tables an independent scan checks every assignment, including
variants that fix a partial sum. The experiment requires replay,
rejection of changed maxima and abstention one work unit below completion.

Single release batches against `0d2e2b8`, including startup under
concurrent load. The last three sets are separate development controls.
Their larger limit is 10 million, compared to one million for the study.

| Workload | Default answered | Larger limit answered | Seconds at default | Seconds at larger limit |
|---|---:|---:|---:|---:|
| Study | 14 → 28 / 32 | 26 → 32 / 32 | 0.658 → 0.021 | 1.305 → 0.022 |
| Mixed conditions | 356 → 356 / 396 | 389 → 389 / 396 | 0.374 → 0.800 | 0.550 → 0.534 |
| Reordered tables | 20 → 31 / 48 | 45 → 47 / 48 | 0.141 → 0.047 | 0.708 → 0.142 |
| Regrouped products and equivalent comparisons | 180 → 210 / 240 | 240 → 240 / 240 | 0.436 → 0.020 | 0.898 → 0.027 |

Branching on individual variables lost 101 earlier default answers on
incomplete blocks and 12 on complete ones. Retaining frontier evaluation
for incomplete blocks and combining precomputed subsets for complete
ones recovered every earlier answer. The mixed batch was slower at
default limits. Seven mixed cases were infeasible and one reordered
table exceeded the larger run's table budget. All 676 additional answers
agreed with independent truth tables and replayed. Altered answers and
interrupted replays were rejected. A further 3,663 previous responses
were byte-identical.
## Can incidence determine an edge count?

```sh
nietslov run edge-counts --output edges
```

The [study](edge_counts.rs) checks 44 pairs of simultaneous statistics
by decoding every Prüfer word on five through eight vertices. Four
coloring problems use an independent enumeration of all 32,768 colorings
on six vertices and containment for larger graphs. Each answer must
replay, reject an altered count and stop one work unit below completion.

Paired release batches against `aa6d1d0`. Each time includes process
startup and one pass over identical JSONL requests. Times vary under load.

| Inputs | Work limit | Answered | Seconds |
|---|---:|---:|---:|
| Study | 16,384 | 36 → 48 / 48 | 0.371 → 0.009 |
| Study | 2,000,000 | 48 → 48 / 48 | 0.757 → 0.009 |
| Permutations and larger cliques | 16,384 | 30 → 48 / 52 | 0.579 → 0.032 |
| Same | 2,000,000 | 42 → 52 / 52 | 1.672 → 0.034 |
| Varied edge subsets and colorings | 16,384 | 187 → 196 / 216 | 0.968 → 0.064 |
| Same | 2,000,000 | 192 → 216 / 216 | 1.049 → 0.069 |

The last two sets are additional development controls. The first
prototype lost four earlier answers at the default limit. Complementing
large totals and precomputing the edges that would exceed each exponent
recovered all four. Some small instances cost more work. Total charged
work on the 216 controls at the larger limit rose from 700,920 to
4,389,136 including the newly completed cases. All 268 extra counts
matched, replayed and rejected alterations. Another 3,663 earlier
requests retained byte-identical responses.

## Which positive coordinates can contribute to the optimum?

```sh
nietslov run integer-support --output support
```

The [study](integer_support.rs) compares bounds before and after
changing coordinates. A finite square scan checks 36 scaled sums
on a short interval. It provides no information outside that interval.
The engine must independently check two positive witnesses in the
larger coordinate before taking exact preimages. The other 48
controls exercise exclusions by signs or by fourth powers. All
answers require attainment and all interrupted searches abstain.
See [the named mathematical inputs](../docs/api.md#which-coordinates-can-be-positive)
for the scope of native replay.

Release comparison against `222d741` with default limits. Timings
include startup and are medians of five alternating batches after
warmup.

| Requests | Answered | Total work | Median ms |
| --- | ---: | ---: | ---: |
| 84 study questions | 0 → 84 | 30,180 → 35,352 | 21.10 → 18.13 |
| 510 additional requests | 0 → 510 | 155,780 → 185,480 | 66.64 → 71.65 |

The additional checks vary scale, orientation, powers, and support.
All 594 certificates replayed. Verification rejected all 594 altered
values. Other controls remove a necessary positivity assumption,
change the coefficient powers, exclude the witness or omit one
of the intermediate roots.

## Does each projected root lift through the entire polynomial?

```sh
nietslov run polynomial-lifts --output lifts
```

The [study](polynomial_lifts.rs) has two possible source values per
question and evaluates the objective independently at their lifts.
In 32 cases zero is feasible but suboptimal. The old reader silently
kept just one power of a polynomial, so a valid nonzero root could
vanish during both discovery and replay. The full polynomial now
determines each candidate. Multiple target terms cannot supply a
unique lift through this method.

Release comparison against `e18e4eb` at default limits. Timings
include startup and are medians after warmup over five alternating
study runs and three additional batches. These adversarial cases
deliberately exercise the defect and do not estimate its frequency.

| Requests | Correct | Incorrect | Unanswered | Total work | Median ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64 study questions | 0 → 64 | 32 → 0 | 32 → 0 | 25,888 → 28,592 | 12.68 → 18.82 |
| 450 varied powers and coefficients | 0 → 450 | 164 → 0 | 286 → 0 | 181,963 → 201,112 | 49.23 → 57.96 |

The earlier verifier accepted all 196 wrong certificates. The new
one rejected all 196 and all 514 altered values. Every corrected
answer replayed. A separate set of 3,663 earlier requests produced
byte-identical replies.

## Can descending one coordinate count a finite integer variety?

```sh
nietslov run vieta-descent --output descent
```

The [study](vieta_descent.rs) compares search on sorted solutions with
direct enumeration of labeled tuples in three to seven dimensions.
It varies the product coefficient, imposes asymmetric ranges, and
compares unrestricted, ordered and unequal coordinates. All 90
counts matched. Each certificate replayed and each interrupted
search stopped without an answer.

Release comparison against `b90bf77` at the default budget. Median
times include startup across five alternating batches after warmup.

| Requests | Answered | Total work | Median ms |
| --- | ---: | ---: | ---: |
| 90 direct controls | 52 → 90 | 753,603 → 10,527 | 74.6 → 23.5 |
| 240 reordered and rescaled cases | 85 → 240 | 639,167 → 10,182 | 92.3 → 37.1 |

The second control independently enumerates the short ranges and
solves a single quadratic for the remaining coordinate. It includes
disjunctions, unequal lower bounds and up to eight coordinates.
The first prototype recognized only 92 of these 240 because it
required declaration order to match polynomial order. Matching range
endpoints by variable name recovered the others. All previously
answered counts were unchanged. Native replay rejected all 330
altered counts.

## Can adjacent fractions bound an unbounded integer search?

```sh
nietslov run integer-rays --output rays
```

The [study](integer_rays.rs) varies both signs of a quadratic
difference, unequal coefficients, signed objectives and filters that
exclude the first positive solution. Three families attain the smallest
allowed second coordinate. A separate integer square scan checks the
fourth. All 64 optima passed native replay and interruption checks.

Release comparison against `d08edee` at default limits. Timings
include startup and are medians of five alternating runs after warmup.

| Requests | Answered | Total work | Median ms |
| --- | ---: | ---: | ---: |
| 64 study questions | 0 → 64 | 19,952 → 22,032 | 9.09 → 10.08 |
| 714 additional requests | 125 → 714 | 805,905 → 259,518 | 116.77 → 70.28 |

The extra controls use 206 direct scans with unit difference, 400
with varying differences and 108 requests with powers or a feasible
axis. They include shared factors and permutations. Of the 125 earlier
answers, 124 replies remained identical. One quartic minimum kept its
value and assignment and changed from a two-root projection to a
fraction proof, using 362 work units instead of 629. The prototype
taking one mediant at a time ran out of work on eight requests. Whole
continued fraction steps closed all eight. A separate 2,500-request
check found 190 solutions within the first 500 second coordinates.
All 190 minima matched. A finite scan supplies no exclusion beyond
that interval.

## Can remaining requirements determine the count?

```sh
nietslov run exact-covers --output covers
```

The [study](exact_covers.rs) counts pairings with four or five copies of
each choice. Two independent bipartite components give a squared factorial
control. Complete graphs on even and odd numbers of vertices give a
double factorial control and zero respectively. Each pair contributes
its own choice of copy. All 30 answers matched and replayed natively.
The study also checks interrupted search and exhausted table space.

Release comparison against `22e95df` used 10 million work units per
request and the default table budget. Times include startup and are
medians of five alternating study runs and three extra batches after
warmup. The previous release declined every study input at its size limit.

| Requests | Answered | Total work | Peak retained bytes | Median ms |
| --- | ---: | ---: | ---: | ---: |
| 30 study questions | 0 → 30 | 0 → 17,445,318 | 0 → 3,199,440 | 7.5 → 73.0 |
| 27 grid and pairing requests | 22 → 27 | 6,408,600 → 7,748,890 | 33,551,076 → 33,551,076 | 636.4 → 632.6 |

An earlier prototype took precedence over existing folds and solved
only 25 of the 27 requests. Keeping the original folds first preserved
every previous answer and its resource report. A separate subset
calculation checked 160 systems with repeated choices, unused positions
and inconsistent requirements. All matched and all 160 altered counts
failed native verification.

## Can incidence reveal a hidden order?

```sh
nietslov run finite-orders --output orders
```

The [study](finite_orders.rs) encodes directed tours and pairwise
comparisons with fixed precedences on seven or eight objects. Five
cost assignments vary the objective, direction and declaration order.
A separate control enumerates permutations on the original objects.
All 20 values matched and passed native replay. Removing one work unit
or one byte of retained storage prevented both discovery and replay.

Release batches against `1d00f0a` used 2 million work units per
question and the default storage limit. Elapsed times include startup.
The table reports five runs of the study and three of the extra checks
after warmup, under concurrent workloads.

| Requests | Answered | Total work | Peak retained bytes | Median ms |
| --- | ---: | ---: | ---: | ---: |
| 20 study questions | 15 → 20 | 758,779 → 74,150 | 33,552,288 → 65,536 | 921 → 27 |
| 96 shuffled costs, names and constraints | 83 → 96 | 1,198,605 → 208,686 | 33,553,568 → 65,536 | 832 → 73 |

All 116 altered results failed replay. A separate set of 170 full and
damaged systems used direct enumeration, including questions where a
missing cut or triangle inequality changes the optimum.

## Can ordered streams count equal sums without storing every pair?

```sh
nietslov run sum-streams --output streams
```

The [experiment](sum_streams.rs) varies the domain on three families.
Diagonal lengths in a square control the three-variable count and their
squared lengths control the four-variable count. Jacobi's four-square
formula controls a nonlinear family with signed domains. Only the
experiment uses these controls. Native replay checked all 60 answers.
One fewer work unit or one byte below the reported peak stopped both
discovery and replay.

Nine alternating release measurements after warmup against `a78d0e7`
used the same default work and storage limits, including startup.

| Requests | Answered before → after | Total work | Peak retained bytes | Median ms |
| --- | ---: | ---: | ---: | ---: |
| Previously answered | 20 → 20 | 230,850 → 65,620 | 13,600 → 10,944 | 14.6 → 16.5 |
| Whole study | 20 → 60 | 505,252 → 379,458 | 95,680 → 17,152 | 30.4 → 29.0 |

The previously answered subset took longer despite fewer visits. Timing
varied under concurrent builds. The improvement is in coverage and space.
The original 20 certificates were identical. Further checks covered
90 signed and repeated domains by enumeration and 108 polynomial queries
by independent counts. The latter went from 16 to 43 answers. The
remaining 65 exhausted the work budget.

## Which partial assignments leave the same finite question?

```sh
nietslov run finite-frontiers --output frontiers
```

The [experiment](finite_frontiers.rs) varies the number of binary axes
from 13 through 24. It measures the average size of independent sets on
a cycle, balanced signed sums, coverage of triples, a product under pair
constraints and cyclic implications. Independent counts and extrema
supply controls only. All answers replayed natively. Removing one work
unit from each discovery left all 60 without a certificate.

| Same 60 requests, default work | Answered | Total work | Median elapsed |
| --- | ---: | ---: | ---: |
| `e3472b5` | 6 | 73,728 | 12.0 ms |
| [Finite frontier](../docs/api.md#finding-a-finite-frontier) | 60 | 81,458 | 16.2 ms |

Nine release batches per revision included process startup. The extra
work and time cover 54 additional answers. The six old certificates
were identical. In separate checks, 480 generated queries over signed,
repeated and mixed domains improved from 240 to 480 exact results.
An initial order heuristic ran out of table space on six of those
queries. Considering the order in shared expressions recovered all six.
Another 420 reordered and perturbed cases agreed with independent
controls. All 900 forged answers failed native replay.

The same study also includes 12 products across six to eight binary
axes. Summing a factor `k+x` over one axis gives `2*k+1`. Multiplying
these one-axis sums gives an independent control without expansion.
All twelve answers replayed and each stopped one unit below its cost.

| Default work, release against `009dc04` | Answered | Median time |
|---|---:|---:|
| Product extension | 4 → 12 / 12 | 4.84 → 5.29 ms |
| Separate enumeration controls | 144 → 288 / 288 | 42.94 → 64.80 ms |

Six alternating pairs include process startup. The additional results
cost time. The separate cases vary signs, repeated positions, filters,
aliases, ordering and six aggregate operations. All earlier answers
were unchanged. All 288 altered values failed native replay.

## Can a few integer witnesses exhaust an unbounded problem?

```sh
nietslov run complete-projections --output projections
```

The [study](complete_projections.rs) varies polynomial roots, quartic
coefficients and scaled simultaneous squares. Its five families use
12 parameters each. All 60 results matched the independent objectives
and replayed within 256 work units. One unit below each discovery cost
every search stopped without a certificate. See the [projection rules
and theorem assumptions](../docs/api.md#proving-an-integer-projection-is-complete).

After warmup, five alternating release batches compared the same
default-budget requests against `57e9c5a`. Times include startup while
other jobs were running. Additional work tests positive candidates
and lifts the survivors after simpler bounds failed.

| Cases | Answered before → after | Total work before → after | Median elapsed before → after |
| --- | ---: | ---: | ---: |
| Installed study | 0/60 → 60/60 | 26,880 → 33,998 | 19.6 → 26.1 ms |
| Univariate equations with varying powers, lifts and filters | 8/160 → 160/160 | 76,552 → 85,008 | 24.1 → 34.3 ms |
| Shuffled and rescaled simultaneous squares and quartics | 0/130 → 130/130 | 80,580 → 123,257 | 26.5 → 25.2 ms |

The tests also reject duplicate roots, a feasible but suboptimal
witness, changed hypotheses, and a single hit when two are needed.
The separate 3,567-request regression archive was byte-identical.

## Can positive ratios reveal a bound after scaling and permutation?

```sh
nietslov run ratio-sums --output ratios
```

The [study](ratio_sums.rs) varies the length from 3 to 26, reverses
row order and uses nonuniform scales. It tests a single successor,
two successors and all other vertices, counting identical cases once.
Equal source values independently predict an attainable value. The
positive controls require a global lower bound, a witness, native
replay and a failed search one unit below completion. The eight
out-of-range cycles must stay open. The tests include explicit rational
counterexamples for lengths 14 and 25.

Seven alternating release batches after warmup used the same requests
and default work against `482f80b`. Times include startup on a shared
machine. The rejected cycles require extra work to check the graph.

| Cases | Answered before → after | Total work before → after | Median elapsed before → after |
| --- | ---: | ---: | ---: |
| Attainable bounds | 0 → 63 | 74,413 → 52,341 | 34.5 → 28.4 ms |
| Out of range | 0 → 0 | 0 → 6,688 | 17.9 → 15.9 ms |

A separate set of 68 shuffled, rescaled and disconnected cases gained
68 exact answers. All 26 negative controls stayed open. See
[proof obligations and the trusted theorem](../docs/api.md#eliminating-positive-ratios).

## Can a sign matrix realize a candidate Gram determinant?

```sh
nietslov run determinant-bounds --output volume
```

The [installed study](determinant_bounds.rs) searches binary maxima and
sign minima at orders 4 through 11. It compares with
[OEIS A003432](https://oeis.org/A003432) after accounting for the border.
Reference values are confined to the experiment. Native replay verified
all 16 witnesses under 500 million units per question. Reducing the work
allowance to one unit below each observed search cost left all 16 open.

Five alternating release batches after warmup compared the same queries
with `9c1bec8`. Other jobs were running. Times include process startup.

| Orders | Work limit per query | Solved before | Solved after | Total work before → after | Median elapsed before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4–11 | 16,384 | 0/16 | 9/16 | 1,500 → 54,136 | 7.6 → 9.9 ms |
| 6–11 | 500,000,000 | 0/12 | 12/12 | 1,371 → 290,440,447 | 8.5 → 1,164 ms |

The earlier release rejected these products before enumeration. The
additional work includes proving that large candidate Gram matrices
cannot be realized. A separate exact elimination checked the determinants
of all 16 witnesses. All 1,870 historical replies were unchanged. See
[the method and limits](../docs/api.md#certifying-determinant-extrema).

## Can a tangent on a face prove a global quadratic bound?

```sh
nietslov run convex-faces --output faces
```

With Lean 4.37.1 the [experiment](convex_faces.rs) checks minima and
maxima on closed half-spaces, including cross terms, simultaneous
contacts and an affine equality. The earlier solver proved one of
six by simplex squares. That proof remains in use. The other five
now have tangent certificates. Each witness must attain the reference
value, replay within the discovery budget, pass Lean and fail with an
extra negative multiplier. See [the proof and limits](../docs/api.md#quadratic-bounds-on-affine-faces).

## Can Lean check dense rational tangent bounds?

Run `nietslov run tangent-arithmetic --output tangent-proofs` with
Lean 4.37.1. The [experiment](tangent_arithmetic.rs) varies the
dimension from three to eight and alternates minima and maxima.
The last residual is fixed at one. Triangular back substitution can
make all earlier residuals vanish, so the signed final weight gives
an independent control.

Both releases found the same six native certificates. Lean previously
verified five and reached its recursion limit on the largest. With
[shared denominators and separate sign proofs](../docs/api.md#verifying-rational-tangent-bounds-in-lean)
it verifies all six under the same limits.

## Can a bound on a subspace prove a quadratic extremum?

Run `nietslov run quadratic-sections --output sections`. The
[study](quadratic_sections.rs) uses the public Rust API and native
certificate replay. Independent product bounds, comparisons of square
coefficients and equal-coordinate witnesses give the controls.
No external solver is required.

At the default work limit the previous release proved one of 13 cases.
The new release proves nine, preserving the earlier ordered proof.
The four abstentions cover an irrational endpoint, two unbounded
objectives and inconsistent equations. The engine makes no claim of
infeasibility on abstention. See the [derivation and witness format](../docs/api.md#certifying-quadratic-extrema-on-linear-subspaces).

## Can a few touching constraints prove a global bound?

Run `nietslov run quadratic-contacts --output contacts` with Lean 4.37.1.
The [experiment](quadratic_contacts.rs) checks one to four active sites,
unequal offsets, a rescaled metric and a reversed objective. Diameter
bounds control the intervals and opposing sites. Positive barycentric
weights give independent bounds for the triangle and tetrahedron.

The previous release answered none of the eight queries. The five
rational optima now pass native replay and Lean verification. A missing
lower branch restriction, strict tangency and an irrational optimum
leave the three remaining queries open. See the [proof](../docs/api.md#proving-bounds-from-touching-quadratic-constraints).

## Can a few constraints certify sharp moment bounds?

Run `nietslov run affine-duality --output moments`. The
[study](affine_duality.rs) gives the public API one model at a time.
Probability weights live on 12, 16, 20 or 24 consecutive integer sites
starting at zero. At three prescribed half-integer means per grid it
requests both second-moment extrema and an affine observation. The
independent controls use the chord joining neighboring sites for the
minimum and the chord joining the two endpoints for the maximum.

At the default allowance the previous release proved six observations
and no extrema. All 36 requests now have matching answers and native
replays. The original six retain their dense proofs. See the
[dual checks and limitations](../docs/api.md#proving-affine-bounds-by-duality).

## Can a finite distribution attain the next moment bound?

```sh
nietslov run moment-quadrature --output quadrature
```

For each degree from two through nine, the [experiment](moment_quadrature.rs)
constructs independent examples for a minimum and a maximum. The
engine receives the interval, lower moments and objective. It must
prove the bound and provide an attaining distribution using no more
than the declared slots. Each result must replay within its discovery
budget and fail after removal of the leading node coefficient.
See the [certificate and proof](../docs/api.md#certifying-bounds-on-the-next-moment).

## Can a projection certify a least-squares matrix fit?

```sh
nietslov run rank-approximation --output fits
```

The [experiment](rank_approximation.rs) uses ten rectangular targets
with orthogonal columns, rotating pairs of coordinates and varying the
inner dimension. Dropping the shortest columns gives an independent
attainable loss. The solver receives only scalar products in a real
model and must prove optimality. Each certificate must replay within
the discovery budget and reject the feasible zero product at its true
loss. See the [projection argument](../docs/api.md#certifying-a-least-squares-matrix-fit).

## Can symmetry reduce cubic extrema to multiplicities?

```sh
nietslov run cubic-moments --output cubics
```

The [experiment](cubic_moments.rs) varies the size of a symmetric
matrix and the support of a nonnegative vector. Each of the nine
questions goes to the public engine as an ordinary real model.
Independent examples give attainable values. The engine must prove
matching bounds, replay within the discovery budget and reject each
altered value. The [derivation](../docs/api.md#certifying-symmetric-cubic-extrema)
describes the two ways a cubic can reduce to multiplicities.

## Can a convolution prove a sharp coefficient bound?

```sh
nietslov run coefficient-bounds --output coefficients
```

The [experiment](coefficient_bounds.rs) varies degree and coefficient
position over twelve real systems. Expanding a product of complex
linear factors independently gives an attainable value. The engine
receives only the coefficient equations and objective, recovers
the structure and must prove a matching upper bound. Each proof
must replay within the discovery budget. Removing the multipliers
must invalidate it. See the [derivation](../docs/api.md#certifying-bounds-on-polynomial-coefficients).

## Can one rank identity certify three different geometric bounds?

```sh
nietslov run gram-projections --output projections
```

The [experiment](gram_projections.rs) varies the dimension, number
of points and objective. Independent controls use repeated simplex
vertices for a diameter bound, equal nonzero eigenvalues for a frame,
and oriented edges of a simplex for signed correlations. Each result
must pass native replay within the work used for discovery. See the
[proof and representation](../docs/api.md#certifying-bounds-by-gram-projections).

## Can a Gram matrix certify the largest attainable volume?

```sh
nietslov run gram-volumes --output volumes
```

The [experiment](gram_volumes.rs) asks for three maxima in each
dimension from two through four. It uses mutually orthogonal points,
a fixed squared length of their sum, and a simplex on the sphere.
Direct evaluation of the three attaining matrices gives independent
controls. Each answer must include a witness and pass native replay.
See the [bounds and input requirements](../docs/api.md#certifying-volume-bounds-on-a-sphere).

## Can a Gram matrix prove an inverse-power energy minimum on a sphere?

Run `nietslov run spherical-energy --output energies`. The
[study](spherical_energy.rs) requests 18 minima using only the public
API. The first 16 compare even powers with independently computed chord
lengths of centered simplices and signed axes in dimensions two through
five. Two reciprocal-distance cases require a global inequality on the
zero-sum unit sphere. Their controls use the lengths within orthogonal
regular simplices and between them. The solver receives only the
coordinate equations and the requested sum. All certificates must
replay within their reported work. See the [proof and limits](../docs/api.md#certifying-inverse-power-energy-on-a-sphere).

## Can distances determine a configuration without choosing coordinates?

```sh
nietslov run spherical-distances --output distances
```

[The study](spherical_distances.rs) uses the installed engine alone.
In dimensions 2 through 6 it compares the results with centered simplices
and signed coordinate vectors. A regular hexagon and an icosahedron
supply two further chord-length controls. Every model has a second
version with one strict comparison, outside the supported representation.
Those controls check that the reduction declines incomplete evidence.
They make no claim about the existence of another optimum.

On 24 requests the release built from `9235c0e` returned no answers.
The new search certified all 12 supported maxima with native replay and
abstained on the 12 strict variants. Total work fell from 33,057 to
24,709 units. Median time was 12.4 ms before and 10.2 ms after across
five alternating release JSONL runs after warmup. A separate set of
88 variations of dimension, radius, term order and malformed comparisons
went from zero to 52 verified answers. Work rose from 0 to 50,136 units
and median time from 18.3 to 21.5 ms. All 1,870 historical replies were
unchanged. See the [proof and representation](../docs/api.md#certifying-optimal-separation-on-a-sphere).

## Can a target lead back to a useful question?

```sh
nietslov run backward-questions --output backward
nietslov verify --verifier lean - < backward/certificate0.json
```

[This study](backward_questions.rs) requires Lean 4.37.1. For each k
from 1 through 12 it asks five questions. The first three require an
observation absent from the requested expression. The other two have
varying objectives with an attainable endpoint. The solver receives
only the model and request. The study checks the following results
independently and replays every answer natively and in Lean.

| Request | Independent control | Before | After |
| --- | --- | ---: | ---: |
| Find y on the circle of radius k with x ≥ k | y = 0 | 0/12 | 12/12 |
| Find z = x²y² given k ≤ xy ≤ k | k² | 0/12 | 12/12 |
| Maximize v = 3z + 2 with the same constraints | 3k² + 2 | 0/12 | 12/12 |
| Minimize x²y² + z with k ≤ xy ≤ k and −1 ≤ z ≤ 2 | k² − 1 | 0/12 | 12/12 |
| Maximize 2x²y² − 3z + 1 with those bounds | 2k² + 4 | 0/12 | 12/12 |

Both builds abstained on all 36 controls. Lowering the circle cutoff by
one allows different values of y. Raising it by one leaves no point.
Opening the lower endpoint of z removes the minimum. The direct search
is an additional control in the installed study.

On these 96 default requests, release `788da20` used 754,119 work units
and the new search used 762,513. Median elapsed time increased from 152
to 159 ms across five alternating JSONL runs after a warmup. The previous
144 reduction requests returned identical results including work. Across
517 literal requests from earlier studies all 360 completed certificates
were preserved. Total work rose from 380,627 to 390,651 units. These
related examples measure specific capabilities and provide no estimate
of general problem coverage.

## Can a prover discover its own intermediate questions?

```sh
nietslov run target-reductions --output reductions
nietslov verify --verifier lean - < reductions/certificate0.json
```

[The study](target_reductions.rs) requires Lean 4.37.1. For k from 1 through
12, the first three families each include a fixed target, a relaxed guard
admitting two answers and a tightened guard admitting no point. The other
three families test a different sign condition, a change of scale and a
chain of two independently proved facts. The engine receives only the
model and target. The study checks the expected answers separately.

| Fixed cases | Useful observation | Before | With reductions |
| --- | --- | ---: | ---: |
| Sum of cubes, fixed sum of squares and product, nonnegative sum | x + y | 0/12 | 12/12 |
| Circle of radius k with x ≥ k | x | 0/12 | 12/12 |
| Square of a product with coincident product bounds | xy | 0/12 | 12/12 |
| Replace the nonnegative sum with x > 0 | x + y | 0/12 | 12/12 |
| Replace y with 2y and retain x > 0 | x + 2y | 0/12 | 12/12 |
| Coincident bounds on both product and sum | xy, then x + y | 0/12 | 12/12 |

All 36 variable controls returned two feasible points that agree on a
candidate and disagree on the target. All 36 empty controls stayed open.
The study replays each answer natively and in Lean and times the default
and direct searches separately. These families test particular mechanisms.
They do not estimate coverage on unrelated problems.

For the release comparison, the same default requests ran on `91bf52b`
and the proposed engine with 16,384 work units per request. Median elapsed
times below cover five alternating JSONL batches, including process startup
and serialization. Other builds were active. The direct search in the
installed experiment is a separate control.

| Batch | Work before | Work after | Before, ms | After, ms |
| --- | ---: | ---: | ---: | ---: |
| First three fixed families | 79,042 | 122,992 | 282 | 461 |
| Sign rewrite | 72,154 | 87,454 | 173 | 199 |
| Scaled and two-step cases | 75,934 | 125,378 | 372 | 289 |
| Variable and empty controls | 158,094 | 261,605 | 709 | 824 |
| 511 distinct literal requests in earlier experiments | 206,268 | 211,308 | 1,576 | 1,757 |

The earlier requests retained all 358 answers and all unknown reasons.
Eleven open requests did additional work. The original search runs first.
For `Model real r,s; 12=r*s; s^2+r^2=25; 0>=r; find s^3+r^3`
it uses up the default budget. With 32,768 work units the chain proves
−91. Reversing the equations lets the same proof fit at the default.

## Can one counted graph answer many conditional questions?

```sh
nietslov run conditional-access --output conditional
```

[The study](conditional_access.rs) uses only the standalone package.
It builds one 20-node graph for x + y = 63 with all three coordinates
between 0 and 63. It tests three signed linear observations at eight
values of z. Seven restrictions give 64 points each and one gives none.
All 24 counts and endpoint pairs agreed with address enumeration and the
closed form from substituting y = 63 − x. Both witnesses of each nonempty
query were members with the requested z and claimed value.

In a local release run, projecting all 24 queries took a median 0.040 ms.
Reading the 4,096 addresses once, caching the points and scanning them
for the same queries took 6.75 ms. Both paths reuse the prepared graph
and exclude setup. The timing depends on graph size and machine load.

## Can successive readings replace richer arithmetic?

In [continuation](../continuation/README.md), one snapshot with rational drive
recovered the linear decoder for only 5 of 112 six-site networks. That
study used algebraic numbers to carry several independent values in one
snapshot.

The [new experiment](observations.rs) keeps the rational drive.
It gives Nietslov all six readings at each step, starting from rest. When the
current decoder cannot reconstruct a reading, the difference supplies the
next independent site and its reconstruction weights. The decoder stores only
the selected sites and their weights. The experiment passes only that model
from one step to the next, testing whether a new caller can resume it.

| Observations since rest | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reference decoders recovered | 5 | 24 | 57 | 84 | 104 | 112 |

At step four, keeping only that snapshot recovers 5 decoders. Learning from
all four recovers 84. At each step the recovered networks match exactly
those in the [earlier control](../continuation/controls.json) at the corresponding
algebraic degree. This agreement holds for these 112 networks.

We check that the learned and reference spaces have equal dimension and
that every reference basis vector can be reconstructed. After six observations
we freeze the decoder. Reading only its selected sites reproduces all six
values at step seven in every network.

## Can a new combination be ruled out before we learn it?

[Two sensors](joints.rs) report whether their source is at the
low or high end of a three-position range. Both streams have the same six
initial readings, including an unrelated bit. Both then show the two sensors
on together for the first time, once for each value of that bit.

| Decoder input | Linear rank before and after | Readings rejected | Joint tests learned |
| --- | ---: | ---: | ---: |
| Readings alone | 4 | 0 | 0 |
| Two laws sharing one source | 4 | 2 | 1 |
| Same laws with independent sources | 4 | 0 | 0 |

Run `nietslov run joints` after installing the package. The decoder
gets each sensor's law separately. It receives no joint feature or error flag.

`Decoder(sites, relations=[left, right])` takes finite tables. Each row is a
dictionary of simultaneous assignments. Integer keys and decimal strings
index sites from zero. Other strings name hidden variables. Values are
rational. Each table allows any of its rows. Omitted keys are unconstrained. All tables must allow a
common assignment. Supply complete alternatives for each law. Treating a
sample as a complete table would turn missing data into false exclusions.

`observe(values)` learns a compatible reading as before. Otherwise it leaves
the linear decoder unchanged and returns a `Conflict`. Its `terms` exclude
the reading even with all other sites free. Dropping any one term permits
a completion, recorded in the corresponding entry of `witnesses`. This
gives one inclusion-minimal explanation. Other explanations may exist.
The decoder reuses that joint test on subsequent observations. You can
also call `conflict.matches(values)` directly. `read` remains linear and
does not certify feasibility.

The search can be exponential in the number of tables. It establishes
incompatibility relative to the supplied laws. It cannot infer from the
stream alone whether the sources are shared or which reading to change.

The same experiment inserts 16 independent hidden bits between the two
sensor laws. There are 65,536 assignments to these bits. Earlier, for a
fixed incompatible source, the search retried the last sensor for every
assignment. Now it tries just one. If a row adds no binding that a later
table can read, a failure further down cannot be repaired by choosing a
different row here. The excluded pair is unchanged.

Pass the same tables to `decode`, `nietslov decode --relations`, or the JSON
agent. For example, these laws copy a shared bit to two sites.

```sh
nietslov decode '[[0,0],[1,0],[1,0]]' --relations '[[{"0":0,"x":0},{"0":1,"x":1}],[{"1":0,"x":0},{"1":1,"x":1}]]'
```

The two rejected rows share a single conflict. Each entry in `rejected`
pairs a zero-based observation index with an index into `conflicts`.
Pass the returned model to resume with the same laws. The conflict cache
and rejection indices are local to each batch.

## Can a linear model rule out every impossible observation?

Run `nietslov run implications`. In each of the 256 functions on four sites, a lit
site requires its successor to be lit. Train only on the four smallest
closed readings obtained by following each site forward. Then test every
binary reading against the original implication rule.

| Method | Systems classified exactly | Impossible readings admitted |
| --- | ---: | ---: |
| Linear reconstruction alone | 24 / 256 | 1,288 |
| Same training plus the implication tables | 256 / 256 | 0 |

The [experiment](implications.rs)
also compares the complete set of admissible readings with the join of the
tables and with an independently addressed polynomial relation. The laws
are supplied. The agreement does not establish that the linear observations
alone reveal those laws.

## Which consequences can the engine discover?

Run `nietslov run exploration`. The [experiment](exploration.rs) uses the
same 256 four-site systems as `implications`. Only the apparatus sees the
transitions. The learner can activate a set of sites and observe its least
settled superset. An independent check enumerates legal readings from the
hidden transitions and intersects those containing the seed.

| Evidence | Proven impossible | Proven settled | Undetermined |
| --- | ---: | ---: | ---: |
| Four settled responses with seeds removed | 0 | 1,138 | 2,958 |
| The same responses paired with their singleton seeds | 2,512 | 1,138 | 446 |
| Engine chooses probes from scratch | 2,512 | 1,584 | 0 |

All 1,288 false positives of the linear decoder are among the 2,512
exclusions. The 446 open readings really are settled in these systems,
but the singleton evidence also fits systems with additional joint
requirements. After just the first two probes, six systems already have
two unseen two-site readings for which the engine proves opposite verdicts.
The [API example](../docs/api.md#learning-from-probes) shows how.

For an observed pair A → B, every settled superset of A must include B,
and B itself must be settled. Repeatedly applying those implications
gives the least compatible closure L. Intersecting observed settled
supersets gives the greatest U, taking the full set when there are none.
Both constructions reproduce every consistent pair. This makes the
bounds attainable, including when they disagree. The engine asks for an
X with L(X) = X and U(X) larger. If none exists, U fixes every L(X),
so L(X) ⊆ U(X) ⊆ U(L(X)) = L(X) everywhere.

Starting fresh, the engine needed 4–12 probes per system. It asked for
2,003 responses and inferred the other 2,093. All 4,096 matched the
control. Searching large sets first took 2,077 probes. Trying the empty
set early raised that to 2,113. Testing nonempty lower endpoints reduced
it to 2,000. Discarding redundant premises changed the search order and
cost three extra probes. The retained version also finishes both 64-site
controls within 128 probes each. No optimality claim follows.

On one release run, the median time per prepared batch of 4,096 readings
was 3.11 ms for the decoder with supplied tables and 39.8 µs for learned
bounds after singleton probes. Both identified the same exclusions.
These are seven warmed samples, excluding training, probe selection and
I/O. The decoder also maintains a rational projection and caches conflicts.
The narrower binary operation assumes an extensive, monotone, idempotent
response on up to 64 sites. Passive observations alone cannot exclude a
reading because the identity operator fits all of them.

## When does a history become a set?

Run `nietslov run histories`. The [engine](../src/history.rs) receives a
finite transition table, its starting state and the output at each state.
It receives no candidate sets or settled responses. Two histories have
the same consequences if every common continuation gives equal outputs.
The empty continuation counts. Starting with equal output labels, the
engine splits classes whenever an action enters different classes.
When splitting stops, induction on continuation length proves equivalence.

An action a can be recorded by presence alone exactly when, in every
reachable class, aa has the same effect as a and ab has the same effect
as ba for every b. These tests are necessary because each pair would
have the same record. They suffice because a can then move to the end
of any word and duplicate occurrences can collapse. A failure supplies
a prefix reaching the class, the two alternatives and a continuation
that exposes their difference.

Fix the ordered remainder of a history and let S be its set of movable
actions. Let C(S) contain every movable action that leaves the resulting
class unchanged. Each member of S can move to the end and repeat silently,
so S ⊆ C(S). Every silent action stays silent after further actions because
it commutes with them. Thus C is monotone. Appending all silent actions
preserves the class, so C(C(S)) = C(S). **Closure follows from which
distinctions the machine can still express.** The conclusion concerns
final and future outputs. It does not reconstruct the past trace.

The [experiment](histories.rs) checks every labeled three-state table
with two actions, a fixed starting state and one output bit. For each
action a separate control defers that action to the end and uses
`finite::distinguish` to compare every possible word. All classifications
agreed and every negative witness replayed.

| Actions retained as a set | All machines | Machines with varying output |
| --- | ---: | ---: |
| Neither | 2,712 | 2,712 |
| One | 296 | 296 |
| Both | 2,824 | 448 |

### Can a single bit reveal a whole closure?

A positive control hides the 256 successor systems from `exploration`.
A contact records a site and updates an internal phase that depends on
order and repetition. The only output is the parity of the number of
legal readings containing all contacted sites. Order independence of
the output is built into this control. The unrestricted test above
checks whether the engine rejects that shortcut where it fails.

If an extra site is forced, every surviving reading contains it. Otherwise
choose an inclusion-maximal surviving reading missing that site. Contact
all sites of this reading. Now exactly one surviving reading lacks the
extra site, so adding it flips parity. This argument works for the family
of fixed sets of **any finite closure**. The tests exercise all 61 closures
on three sites. The construction is an existence result and can require
exponentially many states.

All 4,096 inferred sets matched independent graph reachability. Using
only immediate equality of the output would have falsely declared 2,112
individual actions redundant. In one installed release run, classifying
all four actions on the 256 machines took a median 3.31 ms with shared
classes and 30.65 ms with separate comparisons across seven warm samples.
The measurement excludes construction of the control machines and I/O.

## When does unbounded arithmetic have a finite description?

Run `nietslov run arithmetic`. Given integer updates x → ax + b and
observations x < t, the [engine](../src/affine.rs) works backwards. For
a positive a and t > b, the observation after that update is equivalent
to x < ⌈(t − b)/a⌉. Otherwise the observation is constant. Every new
boundary is at most its parent, so only finitely many can arise on the
nonnegative integers.

Once no new boundaries appear, each update sends an entire interval to
a single interval. Each boundary comes from a test after some finite word.
Consequently any two intervals can be distinguished, and keeping only
the reachable intervals gives the smallest machine for these observations.

The [experiment](affine.rs) independently runs a register that stores
every value below 64 and one state for all larger values. The chosen
updates keep that last region intact or reset to a digit. Machine
comparison checks all continuations from each seed and finds a separating
word for every pair of discovered states.

| Update with digit b | Seeds | Tests x below | Reachable register states | Discovered states |
| --- | --- | --- | ---: | ---: |
| b | 0 | 1, 64 | 2 | 2 |
| x + b | 0 | 1, 64 | 65 | 65 |
| 2x + b | 0 | 1, 64 | 65 | 8 |
| 3x + b | 0 | 1, 64 | 17 | 6 |
| 3x + b | 0 | 1 | 17 | 2 |
| 3x + b | 0 | 1, 32, 64 | 17 | 9 |
| 3x + b | 0, 2 | 1, 64 | 29 | 9 |
| 3x + b with b in {0, 1, 2} | 0 | 1, 64 | 65 | 9 |

Digits are binary except in the final row. For tripling from zero the
first 1 takes the machine out of zero. After three more digits it lies
between 27 and 40. The next digit takes it to at least 81. These six
states preserve every future test. They lose the exact integer and its
history. Passing this six-state machine to `history` shows that neither
digit can be reduced to presence alone.

In an installed release run, building the tripling machine took 2.20 µs
at 64 and 3.26 µs at 4,096. Running `History` on a prebuilt register took
10.66 µs and 222.71 µs respectively. Medians use seven warmed samples.
The forward path also classifies actions. Both methods agree on class
counts and future outputs. Counting shows that compression can disappear.
The number of boundaries can grow linearly with the largest threshold.

## When is a list of roots complete?

Run `nietslov run complete-roots --output roots` with Lean 4.37.1 on PATH.
The [study](complete_roots.rs) passes ten questions to the public engine.
The previous release answered none. The new engine solves four equations
and factors two polynomials. Lean checks all six, including signs, scale
and repeated roots. A separate control generates 91 expanded quadratics
and checks the exact answers against the roots used to generate them.

On (x − 13)(x² + 2) = 0 the index finds 13. After exact division the
residual degree is two. The solver withholds the list. The other three
misses are a multivariate polynomial, the zero polynomial and an equation
with irrational roots. The latter is now solved by the square preimage
extension below. Inspect `roots/result.json` or run
`(cd roots && lean Proof2.lean)` to check the repeated root case separately.

The median release time per ten requests through `agent --jsonl` rose
from 207 µs to 833 µs in seven samples of 100 batches. These times include
the process and serialization, excluding Lean. The former engine only
reported unknowns. The new search took 665 µs per batch inside Rust.

## Which changes of coordinates preserve every solution?

Run `nietslov run inverse-images --output inverse` with Lean 4.37.1 on PATH.
The [experiment](inverse_images.rs) asks 20 questions, including eight
controls that must remain unanswered. It checks every answer natively
and in Lean. Run `nietslov verify --verifier lean - < inverse/certificate0.json`
to verify the first independently. For a square preimage the experiment
records the expected center followed by the positive squared distances.

The first request gives only a polynomial definition and a composition.
The solver recovers (w+2)² and proves both signs for each of 4 and 10.
An independent control generates 63 expanded quartics from seven centers
and nine pairs of squared distances. It submits only coefficients and
checks the exact center, both branches and their multiplicities.
The other cases test positive denominators, constrained real witnesses,
matrix powers and rejection of missing or conflicting domains.

## Can the solver prove a bound and construct a point attaining it?

Run `nietslov run attained-optima --output optima` with Lean 4.37.1
on PATH. The [study](attained_optima.rs) uses 17 independent inputs.
It checks each answer against an exact control and verifies its
certificate natively and in Lean. Replay a proof with
`nietslov verify --verifier lean - < optima/certificate0.json`.
The timing covers discovery alone.

The previous build at `fd5f06d` answered two. The new build answers nine,
including a simplex bound, a quadratic minimum, a weighted product,
a polynomial chain, a conic, a product matrix and an ordered draw.
The eight unresolved controls include an open endpoint, an indefinite
objective, inconsistent equations and a pole outside a filter. One
is a genuine miss. The five-strategy cyclic game has value 3 by uniform
mixing and averaging its constraints, but projection exceeds its limit.
An unresolved case makes no assertion about feasibility.

## Which reductions preserve the observation and its domain?

Run `nietslov run certified-reductions --output reductions` with Lean
4.37.1 on PATH. Replay an exported proof with
`nietslov verify --verifier lean - < reductions/certificate0.json`.
The [experiment](certified_reductions.rs) asks 24 independent questions
through the public solver. It compares exact results and checks every
answer natively and in Lean. The study tests power sums with repeated
roots, signed quadratic forms, interpolation, rational systems, symmetric
extrema, ellipsoid sections, radical sets, integer counts and matrix traces.
On the first 20 questions, `c2ceb5a` answered two and the following
release answered eleven. Nine controls remain unresolved, including a
pole, a sign ambiguity, an impossible sign condition and an unbounded
integer axis. An unanswered
control makes no claim about whether its solution set is empty.
The reported time covers discovery only.

The last four questions test cancellation before substitution. They add
three complete images and one ambiguous value request, for 14 answers
in 24 cases. For the first added case put Q = 2x² + 3y² + 5z². The
equations Q = 130, 2Q + x − y = 260 and 3Q + x − z = 394 force
x = y = z + 4. Substituting x = t + 2 leaves 10t² = 90, so the two
values of xy + z are −4 and 26. The other images have a mixed quadratic
and a repeated cubic root respectively. The final request asks for a
unique value despite the two branches. The solver must abstain.

On 0.2.5 these four controls also gave three answers. Work fell from
15,525 to 3,654 units in total. The median for all four via the release
agent fell from 15.57 to 2.76 ms of CPU time on arm64, excluding Lean
(seven alternating samples of ten batches after warm-up).

The proof exporter clears a common denominator from both sides of the
projection identity before Lean checks the polynomial. This changes
only the proof text. The rational certificate is still independently
replayable. If the common denominator exceeds 1,024 bits, the exporter
keeps the original rational form.

## Which exact observations survive a change of representation?

Run `nietslov run exact-observations --output exact` with Lean 4.37.1
on PATH. [The study](exact_observations.rs) supplies 21 requests through
the public solver. It checks every answer natively and with Lean, then
exports each certificate and proof. For example, run
`nietslov verify --verifier lean - < exact/certificate0.json` to replay
the reciprocal sum. The prior build answered two requests. The new
build answers twelve, including two extrema, two sets of roots, a
subset count and the seventh power trace of an unknown matrix.

Nine controls remain unanswered, including a removable pole, an
unattained infimum, a negative discriminant and inconsistent matrix
layouts. A separate control generates 40 power traces from four
diagonal matrices, gives only the three invariants to the engine and
checks the results against direct sums of powers. These generated
checks use native verification. Timing in `result.json` covers discovery
on the 21 requests and excludes verification.

## When does the domain determine the answer?

Run `nietslov run finite-goals --output integer-goals` with Lean 4.37.1
on PATH. The [study](finite_goals.rs) starts with r + s = 1. Over
nonnegative integers the engine infers both upper bounds, finds two
assignments and verifies that both yield r·s = 0. Changing the sum to
three leaves that product undetermined. Removing the domain also loses
the conclusion.

An assignment satisfies a finite list of equalities precisely when the
negative sum of squared residuals is nonnegative. This lets the solver
reuse its existing counted decision graph. Two additional counts compare
a separable form and a coupled form with full enumeration. Lean checks
both by quadratic sections. Eleven of fifteen requests receive certificates
checked by Lean. The four misses distinguish a missing
field conclusion, a varying quantity, a missing bound and inconsistent
premises. Run `(cd integer-goals && lean Proof1.lean)` to check the
first integer result separately.

The last three controls have 4, 30 and 0 solutions. They test chained
equalities, two independent components and a forced coordinate outside
the box. Lean proves that restricting each forced coordinate to its
only possible value preserves the entire list of satisfying assignments.
The original predicate still checks every retained candidate.
On an arm64 release build the three count requests took 8.45 ms per
batch against 8.61 ms on 0.2.5. The three proof exports rose from
8.48 to 8.51 ms. Both comparisons use seven alternating CPU samples,
ten batches per sample after warm-up, and exclude Lean. The benefit is
in Lean, where the three boxes now need at most 17, 121 and 13 complete
assignments checked instead of 83,521, 161,051 and 28,561.

For 5h + 7k = b, compare direct enumeration, a manually specified index
and the new search. The two index paths agree with enumeration. The
local release medians include construction of the index and exclude Lean.

| b | Points | Supplied test and bounds | Automatic |
|---:|---:|---:|---:|
| 14 | 1 | 18.5 µs | 27.8 µs |
| 70 | 3 | 114.1 µs | 124.4 µs |
| 350 | 11 | 331.8 µs | 341.1 µs |

The extra work pays for parsing and deriving the test and bounds.

## Can a finite distribution retain the operands of an exact expression?

Run `nietslov run finite-expressions --output expressions` with
Lean 4.37.1 on PATH. Replay an answer with
`nietslov verify --verifier lean - < expressions/certificate1.json`.

Choose x and y independently from 0 through 3. Given that their sum
leaves remainder one modulo three, what is the expected maximum?
The [study](finite_expressions.rs) supplies the condition and target.
Of 16 pairs, five survive. Their maxima sum to ten. The answer is
**2**. The engine can also group differences before taking their
absolute value. Lean enumerates original positions independently.

Two further controls test early filtering of total congruences in a
32,768-point product and rejection of a partial modulus operand.

The original release answered 12 of 18 controls, up from two on
4e0e8a1. The existing answers are unchanged. All 12 pass native replay
and Lean. Six controls exercise invalid domains, empty conditioning and
nonconstant targets. Another 140 generated cases check sums against
direct enumeration. The 18-request release batch took 329 µs before
and 560 µs after, including ten new solves. Seven previously supported
finite requests returned identical responses in 421 and 284 µs.
Measurements use medians of seven alternating samples of 100 batches
after warmup and exclude Lean. Concurrent work can affect these times.

## Can irrational inputs attain a rational observation?

Run `nietslov run quadratic-witnesses --output witnesses-real` with
Lean 4.37.1 on PATH. Replay an answer using
`nietslov verify --verifier lean - < witnesses-real/certificate1.json`.

The [study](quadratic_witnesses.rs) asks whether an observation forced by
the equations is actually attained. Given a + b = 7 and ab = 11, the
only possible fourth-power sum is 487. The engine intersects the line
with the product constraint and constructs an exact pair using √5.
Lean checks existence in an ordered field with square roots of
nonnegative elements and checks that every feasible pair yields 487.
Changing the domain can invalidate existence. The study also checks
90 generated conjugate pairs against direct even-power identities.

The installed release answered ten of 16 controls, up from two on
09163b2. The two existing answers were unchanged. All ten passed
native and Lean verification. Six remain unanswered, including missing
real solutions, inconsistent constraints, an integer restriction, an
unrestricted field and a varying observation. The batch increased from
1,645 to 2,354 µs including eight new answers. Six unchanged controls
gave identical responses in 454 and 368 µs. Local medians use seven
alternating samples of 100 batches after warmup and exclude Lean.

## Can a product determine a finite integer domain?

Run `nietslov run product-bounds --output products` with Lean 4.37.1
on PATH. Replay `nietslov verify --verifier lean - < products/certificate1.json`.
The [study](product_bounds.rs) supplies only equations and the domain of
nonnegative integers. The engine can bound both coordinates by forming
a nonzero product of two shifted factors. It passes those bounds to the
existing integer index. Lean checks the factorization, containment of
all solutions and the count by independent enumeration.

At f18a1b5 the engine answered two of 17 fixed requests. Product bounds
raised this to 12. Version 0.2.5 proves an additional empty count because
(u + 1)(v + 1) cannot vanish for nonnegative integers. Four requests
remain open, including uv = 0 with a free axis. All 13 certificates pass
native replay and Lean. The study also checks 150 generated cases against
independent enumeration of signed divisors. Both signs matter because
nonnegative coordinates can yield negative shifted factors.

The release agent took 464 µs before and 2,272 µs after per 17 requests,
including ten new index constructions. Six unchanged controls gave
identical responses in 365 and 345 µs respectively. Medians use seven
alternating samples of 100 batches after warmup and exclude Lean.

## How much of a periodic domain must be examined?

Run `nietslov run periodic-observations --output periods` with Lean
4.37.1 on PATH. Replay the first certificate using
`nietslov verify --verifier lean - < periods/certificate0.json`.

Between 12 and 1,000,000,011 inclusive, how many integers have exactly
one of two properties, a remainder of 1 modulo 13 or divisibility by 15?
The [study](periodic_observations.rs) supplies the interval and predicates.
Nietslov finds a period of 195. Each block contains 26 matches, and the
last 25 positions add four. The result is **133,333,334**. Lean proves
the period and the count over the original interval. The study also
compares 216 generated polynomial filters with direct enumeration.

Across the 16 fixed requests, the preceding release (0bf4eb3) answered
two and this version answers eleven. The two old answers agree. All
eleven certificates pass native replay and Lean. The other five requests
cover incompatible constraints, a zero modulus, an unsupported exclusion
and two missing upper bounds. The installed release agent took 179 µs
before and 247 µs after per 16 requests, including the nine new solves.
Six unchanged requests returned identical responses in 376 and 374 µs.
These local medians use seven alternating samples of 100 batches after
warmup and exclude Lean.

## Which bounds on the observation can be attained?

Run `nietslov run observation-bounds --output bounds` with Lean 4.37.1
on PATH. The [study](observation_bounds.rs) supplies the original equations,
inequalities and objective to the public engine. Replay a proof using
`nietslov verify --verifier lean - < bounds/certificate5.json`.

The solver projects inequalities onto the requested quantity. In one
case (x + y)² = 49, x ≥ −4 and y > −3. The last two conditions rule out
−7 together. Relaxing the last condition to y ≥ −3 leaves both signs
possible. In another case the solver constructs the identity

```text
3a² + 3b² + 1 − 205 = 3(a + b + 10)(a + b − 10) + 6(16 − ab)
```

when a + b = 10 and ab ≤ 16. The witness (8, 2) attains 205.
For the related minimum of a² + b² with ab ≤ 40, the projected bound
is loose. Version 0.2.5 uses (a − b)² ≥ 0 and a + b = 10 to prove
the minimum 50, attained at (5, 5).

On the same 22 requests the preceding release at `b45ab42` answered two.
The original study preserved both and added twelve. From 0.2.3, the
integer bound `x<=5/2` also gives the attained maximum 2. With the new
quadratic minimum, native and Lean checks cover all sixteen answers.
Six controls stay open,
including a strict real endpoint and an unbounded objective. A second check varies the slopes and sizes of triangles with
integral vertices. All 150 optima agree with independent enumeration of
the integer lattice, including constant objectives and optimal edges.

On this machine the median release time per batch of 22 requests through
`agent --jsonl` rose from 1.032 to 2.106 ms. The previous binary rejected
the new extrema at input. A control batch of six unchanged requests gave
byte-identical replies in 0.331 and 0.332 ms respectively. Timings use
seven alternating samples of 100 batches after warmup and exclude Lean.
The installed study also measures search without serialization.

## Can a forced observation be attained inside the allowed region?

Run `nietslov run affine-witnesses --output witnesses` with Lean
4.37.1 on PATH. The [study](affine_witnesses.rs) gives the engine
the equations, restrictions and requested observation. It checks all
returned certificates natively and verifies the fixed answers in Lean.
Replay one with `nietslov verify --verifier lean - < witnesses/certificate0.json`.

On the same 16 requests the preceding release at `63009df` answered
one. Reusing the affine basis to find a permitted example preserves that
answer and adds nine. All six controls remain open. They include a varying
observation and regions with no admissible point.

The independent control varies the three lower bounds on a plane with
a fixed coordinate sum. If their sum equals the plane's constant, the
only possible point lies on all three boundaries. Making even one bound
strict excludes that point. Of 96 generated cases, 36 have an answer and
60 do not. The study checks all 96 and measures search separately from
verification.

## Which quantities does the question leave implicit?

Run `nietslov run implicit-quantities --output implicit` with Lean
4.37.1 on PATH. The [study](implicit_quantities.rs) supplies only
original questions to the public engine. It checks each result against
an independent expectation, replays the recovered statement when
available, and checks each fixed certificate natively and in Lean.

The fixed cases cover observation in both directions. The geometric
mean can determine a product, or the product can determine a geometric
mean. In a separate pair of cases the average of two squares fixes
one square while leaving its signed base open. A quotient must be
defined on every feasible assignment.

On the same twenty questions, the preceding release at `345eb5a`
answered one. The new engine preserves it and answers eleven more.
Eight requests stay open for missing information, inconsistent premises,
unsupported qualifications, ambiguous answers or a zero denominator.
For 33 independently generated pairs the study checks four observations
per pair against direct arithmetic. The reported search time excludes
verification. Recheck a single proof with `(cd implicit && lean Proof0.lean)`.

## Can several possible values force one answer?

Run `nietslov run composed-observations --output composed` with Lean
4.37.1 on PATH. The [study](composed_observations.rs) compares
`goal::discover_direct` and `goal::discover` on twelve requests under
the same work limit. Direct search answers one. Composition preserves
it and answers seven more. Both leave four open for ambiguity, an
undefined root, an inconsistent system and an unbounded operand.

In the fifth request, three sums A, B and C have possible values ±3,
±7 and ±9. The original equations also require AB = 21 and BC = 63.
Two of eight sign choices survive. Both give A³C³ = 19,683. The
certificate records the three projections. Replay checks every choice
and an assignment satisfying the original equations. Check the full
conclusion with either verifier.

```sh
nietslov verify --verifier native - < composed/certificate4.json
nietslov verify --verifier lean - < composed/certificate4.json
```

All eight certificates pass native and Lean verification. A separate
control enumerates signed pairs for 33 systems and checks three
observations per system. All 99 native results match. In seven local
release samples the median search time for the twelve requests fell
from 16.98 ms to 12.04 ms. The timing excludes proof verification and
the generated controls. An individual request can cost more when the
direct search fails and additional projections are attempted.

## Can the possible answers be finite when the state is not?

Run `nietslov run observable-images --output images` with Lean 4.37.1
on PATH. [The study](observable_images.rs) supplies only requests. It
asks for a single forced value in 16 nonlinear systems, then for every
attainable value in 16 more. Eight further requests test ambiguity,
inconsistency, unresolved factors, missing witnesses and undefined operations.

For an observation q the engine appends t − q to the original residuals.
It reduces leading terms in lexicographic order, eliminating the old
coordinates first. When two leading monomials share a factor, it constructs
multiples whose leading terms cancel. Every row tracks its representation
in the input rows. A polynomial in t alone bounds the possible answers.
The first such bound can be too wide. Discovery continues if a candidate
root lacks a witness. Only a complete factorization and an original
assignment per distinct root establish the exact image.

At 10d9d819 none of the 40 requests returned a result. The first 16
already used the published determination language. The next 16 introduce
a new request. The updated engine answers all 32 with native and Lean
checks. The eight controls return unknown. Check a single stored proof
with `nietslov verify --verifier lean - < images/certificate16.json`.

A separate population mixes the sum and product of two hidden numbers
by an invertible linear change. The two possible orderings have the
same fifth power sum but may have different signed differences. The
engine recovered all 64 forced values and all 64 sets of differences.
It also recovered 64 sets of products over infinite families and
withheld 64 varying differences. These 256 controls use exact independent
formulas and native certificate replay. They are separate from the 40
requests and external measurements.

Across seven alternating release samples of 100 batches with the installed
agent, the median time per 40 requests rose from 2.67 to 17.33 ms. The
40 preceding matrix requests had byte-identical responses with medians
of 1.63 and 1.45 ms. These timings include startup and exclude Lean.

## Which matrix observations share a representation?

Run `nietslov run matrix-observations --output matrices` with Lean
4.37.1 on PATH. The [study](matrix_observations.rs) asks for different
conclusions from exact matrix data. Rank uses the independent rows of
the shared factorization. Inversion asks for all identity rows in those
coordinates. A dependent row supplies a left kernel vector when the
matrix is singular. Factoring the columns gives the nullspace. Run
`(cd matrices && lean Proof8.lean)` to check a complete parametrization.

For unknown entries, the determinant and trace become expressions
in the original variables. The same determinant expansion on tI − A
gives a characteristic polynomial. Eigenvalue discovery must account
for its entire degree, including repeated factors.

The previous release answered none of 40 independent requests. This
version answered 29, all checked by Lean. The other eleven include
invalid shapes, undefined entries, a specified field or method and
incomplete factorizations. For every two-by-two matrix with entries in
{−1, 0, 1}, independent formulas check determinant, rank, nullity and
the inverse or singularity decision. All 324 controls agreed.

Over seven alternating samples of 100 batches, the median time per
40 requests through the installed release `agent --jsonl` interface
rose from 417 to 1,541 µs. On the preceding 30 calculus requests the
median moved from 554 to 551 µs with byte-identical responses. These
measurements exclude Lean.

## Can one polynomial representation prove slopes and integrals?

Run `nietslov run polynomial-calculus --output calculus` with Lean
4.37.1 on PATH. The [study](polynomial_calculus.rs) uses the same
polynomial coordinates as the finite sum experiment. Dropping the
constant and scaling coordinate k by k gives a diagonal map. Inverting
it recovers every coefficient except the constant. Definite integrals
cancel that free coordinate.

For a direct external check, run `(cd calculus && lean Proof14.lean)`.
The [Lean library](../lean/Calculus.lean) builds a bounded quadratic
remainder by induction on Horner form. It proves the difference
quotient limit and bounds the error of a sum over arbitrary tagged
subintervals. Each exported file includes the library and a proof
that the original expression agrees with the discovered model.

The previous release answered none of 30 independent requests. The
new version answered 22, each checked natively and by Lean. The
remaining eight include mismatched variables, an undefined function,
ambiguous scope, a singular integral and a degree above the limit.
Independent controls apply the chain rule and a change of variable
directly to powers of affine functions. All 120 slopes and 120 definite
integrals agreed with those controls.

Across seven alternating samples of 100 batches, the median time per
30 requests through the installed release `agent --jsonl` interface
rose from 241 to 559 µs. On the preceding `question-roles` requests it
rose from 946 to 957 µs. All responses on that batch were byte-identical.
These measurements exclude Lean. The shared degree check now reports
`polynomial degree or coefficient limit` for the degree-17 sum. It still
withholds the answer.

## Does a change of wording preserve the requested quantity?

Run `nietslov run question-roles --output roles` with Lean 4.37.1 on
PATH. The [study](question_roles.rs) resubmits each successful
interpretation as a separate request and checks that its entire answer
matches. Run `(cd roles && lean Proof2.lean)` to check the given sum
and requested observation. The proof covers the mathematics after
translation.

For each of 81 pairs of integers the study generates four requests.
The sum and difference together determine the product. Removing the
difference leaves the product free but still fixes the square of the
sum. The fourth request describes one unknown without naming it. All
324 results agreed, including 81 refusals to assert a unique product.

On 30 separate questions the previous release answered none. This
version answered 22. All 22 interpretations replayed and Lean checked
each conclusion. The eight abstentions include ambiguous scope,
unresolved pronouns, a zero base, a mismatched variable and a required
method. Across seven alternating samples of 100 batches, the median
time per 30 questions through the release `agent --jsonl` interface rose
from 243 to 1,335 µs. On the separate 30 requests from `exact-scalars`
the median rose from 654 to 691 µs with byte-identical responses.
Measurements exclude Lean.

## Can an exact value feed different representations?

Run `nietslov run exact-scalars --output scalars` with Lean 4.37.1 on
PATH. The [study](exact_scalars.rs) embeds closed operations in equations,
observations, integer counts, polynomial identities and finite sums. Run
`(cd scalars && lean Proof0.lean)` to check the binomial coefficient
and the forced observation together.

Independent controls count subsets by size for sets of 0 through 10
elements, including one impossible size per set. They also construct
121 squares of nonnegative rationals and 11 integers strictly between
consecutive squares. All 209 controls agreed. No control values enter
discovery.

On 30 separate requests the previous version answered none. This
version answered 22, all checked by Lean. The other eight include a
zero modulus, unsupported roots, a double factorial and an additional
rounding requirement. The local release median per batch through
`agent --jsonl` rose from 352 to 962 µs over seven alternating samples
of 100 batches, excluding Lean. The later composition experiment also
settles `Determine sqrt(x) given x=4`, bringing this set to 23 answers.

## Which statistics survive an unknown translation?

Run `nietslov run finite-observations --output readings` with Lean
4.37.1 on PATH. The [study](finite_observations.rs) supplies lists and
constraints through the same public request as any polynomial.
The solver represents variance using the sum and sum of squares. Lean
instead uses deviations from the mean. Run
`(cd readings && lean Proof3.lean)` to check the free-translation case.

For each of 81 pairs of differences a and b, the study asks for three
observations of r, s and t subject to r − s = a and s − t = b.
An independent control uses the sum of squared pairwise differences
a² + b² + (a+b)². Dividing by 9 gives population variance and by 6
gives sample variance. The engine found both values in every case and
declined all 81 means. These controls supply no input to discovery.

On 30 separate requests the previous version returned no answers.
The new version answered 22, all checked by Lean. The eight abstentions
include ambiguous or missing conventions, inconsistent dimensions,
unsupported domains and insufficient constraints. The median time per
batch through the installed `agent --jsonl` interface rose from 344 to
1,141 µs across seven samples of 100 batches, excluding Lean.

## Can an identity reveal the solution space?

Run `nietslov run polynomial-operators --output operators` with Lean
4.37.1 on PATH. Replay the first proof with
`(cd operators && lean Proof0.lean)`. The [study](polynomial_operators.rs)
gives the identity, point constraints and requested observation. The
[solver](../docs/api.md#unknown-polynomial-functions) infers the degree
bound from the first nonzero operator weight. It factors the identity
and constraint rows together with coordinate rows. Extra independent
coordinates can vary freely. An answer must be independent of all of them.

Seven of twelve cases return a value. Lean verifies all seven, including two
observations that stay fixed across infinitely many solutions. A tenth derivative tests a 15-coordinate witness with only six
visible coordinates. Lowering the derivative of the observation makes it
undetermined. The five abstentions cover a varying observation, inconsistent data, a vanishing
operator and a representation exceeding the coordinate limit. Direct
evaluation agrees on 90 independently generated polynomial identities.

For f(x+2) − f(x) + f′(x) = 9x² + 2 with f(0) = 1, the solver finds
f(4) = 107/3. A separate control provides the cubic coefficient equations
to `Solve` and obtains the same value. Local release medians over seven
samples of 25 calls were 36.7 µs for discovery from structured terms and
67.1 µs for parsing and solving those supplied equations. These measure
different inputs and exclude verification.

Through `agent --jsonl`, revision 427b5ff rejected all ten structured
requests in 96 µs per batch. Discovery and serialization took 349 µs.
Four existing requests covering the assisted control, summation,
differentiation and a constrained observation gave byte-identical results
in 186 and 188 µs respectively. Medians use seven alternating samples
of 100 batches per binary after warmup.

## Which sums have a uniform formula?

Run `nietslov run polynomial-sums --output sums` with Lean 4.37.1 on PATH.
The [study](polynomial_sums.rs) supplies the summand and interval. A
degree d polynomial can be represented in the basis of differences
xᵏ − (x − 1)ᵏ for k from 1 to d+1. Nietslov factors these rows and
expresses the summand in their coordinates. The constant term follows
from the empty prefix. Run `(cd sums && lean Proof0.lean)` to check a
symbolic result independently.

Ten of fifteen requests receive certificates, up from zero. Lean verifies
all ten. The five unresolved cases cover a rational function, an unbound
variable, an index reused as a bound, excessive degree and ambiguous
scope. Direct addition agrees on 196 generated examples. In seven
samples of 100 batches, median time for the fifteen requests through
`agent --jsonl` went from 93 to 362 µs, excluding Lean.

For the sum of 3j² − 5j + 7 starting at 4, the direct control uses
machine integers within range. Discovery includes parsing, exact
factorization and evaluation of the resulting polynomial. Local
release medians exclude serialization and verification.

| Upper endpoint | Direct addition | Discovery |
|---:|---:|---:|
| 10 | 0.033 µs | 17.9 µs |
| 1,000 | 1.36 µs | 18.6 µs |
| 1,000,000 | 1,301 µs | 20.0 µs |

## Which observations survive a change of coordinates?

Run `nietslov run observables --output observations` with Lean 4.37.1 on
PATH. The [study](observables.rs) asks 15 questions. The previous release
answered none. The new one answers ten, all independently verified in
Lean. It declines a varying observation, inconsistent premises, a free
variable in a definition, an undefined argument and an unparsed request
for an explanation. Run `(cd observations && lean Proof6.lean)` to check
the case with one free parameter.

For 264 generated controls the equation is 3x + 3my = 3t. As y varies,
(x + my)ᵏ stays at tᵏ, while (x + (m+1)y)ᵏ varies. The solver receives
only the equation and the observation. It identifies exactly the 132
constant cases. No sample of the solution set is used to prove constancy.

For 3u + 6v = 15, compare (u + 2v)ᵏ at degrees two through six. The
previous release settled two of five and used 24–151 work units per
question. Substitution settles all five with four units each. Median
release time per five requests fell from 535 to 302 µs. On the separate
15-question workload, time rose from 212 to 616 µs as ten answers
became available. Both measurements use seven samples of 100 batches
through `agent --jsonl`, including process startup and excluding Lean.

## Which quantity is determined?

Run `nietslov run goal-discovery --output goals` with Lean 4.37.1 on PATH.
The [study](goal_discovery.rs) supplies 16 independent requests. The
release before text goals rejected all 16 inputs. Nine are now settled
without multiplying equations, including two by substitution on an
affine line and one by the root index. Multiplication by single variables
settles one more and products of two variables settle another.
Lean verifies all eleven statements
independently. Run `(cd goals && lean Proof6.lean)`
to check the two-variable example without Nietslov.

For p·q = 63 and p²·q = 441, the two monomials initially behave like
independent quantities. Multiplying the first equation by p relates
them and forces p. A further product determines q. The solver checks
the point against both original equations. In another case the equations
force t = 3 and t² = 8. The linear representation is consistent, yet
the original equations have no solution.

The solver returns no value for inconsistent premises or a variable
difference when only a sum is known. It also leaves a product constraint,
division by a variable and a restricted integer domain unanswered.
These five cases remain in the evidence.

The control repeats each input with only enough work for its initial
representation, including the full cost of a root index where used.
Before root discovery, local release medians per batch were 159 µs for the
control and 348 µs for the full search, excluding Lean and I/O. Both
paths include parsing and preparation. The external evaluation set is
kept separate from this study.

## Can the solver discover a construction from the question alone?

Run `nietslov run constructions --output families` with Lean 4.37.1 on PATH.
The [experiment](constructions.rs) gives [the engine](../docs/api.md#discovering-infinite-families)
each question independently. No examples, reduced equation, residue,
formula or recurrence enter the search.

| Question | Result |
| --- | --- |
| Infinitely many triples of cubes summing to 2 | A cubic polynomial family |
| Infinitely many positive starts with minimum cube counts 2, 3, 4, 4, 3, 2 | A growing recurrence |
| The same question with 1 prepended | Seven observed starts, infinitude unknown |

For the first question, the previous finite index and the new sampler each
find three ordered triples with bases in [−4,4]. Stopping after the 81 pair
probes yields no construction. Given room to continue, the solver recovers
the bases 1−6t³, −6t² and 1+6t³. The local release medians over seven
batches were 1.59 ms to build the finite index, 1.77 µs to sample the first
box and 26.2 ms to discover and check the family natively. Only the index
supports subsequent address queries. Lean verification runs outside the
measured loop.

For the six counts, the engine keeps positions 0 and 5, derives the
interior rows by adding unit cubes and infers the update
(x,y) ↦ (1+x+4y, x+5y) starting at (0,0). The first starts are 2, 56
and 1946. Modulo 9, shorter representations miss every required residue.

For the seven counts it independently chooses positions 0 and 6.
The final round reaches base radius 1536. It tests 112 ordered histories
for polynomials and 35 triples for recurrences. None yields a proof.
The search is bounded and leaves this question open.

`result.json` includes the rounds and timing samples. Each success writes
a portable certificate and a proof. Run `(cd families && lean Proof0.lean &&
lean Proof1.lean)` to check the two quantified claims without Nietslov.

## Which questions can the solver invent?

Run `nietslov run auxiliary-questions --output evidence` with Lean 4.37.1
on PATH. The [experiment](auxiliary_questions.rs) takes all 36 nonempty
windows of 1, 2, 3, 4, 4, 3, 2, 1 and asks the 32 distinct cube questions
independently. The default solver receives only the power, the requested
counts and the standard 8,000,000 work allowance. It has no access to the
surrounding sequence, other answers or control runs.

For example, ask for 4, 4. Both positions exceed the two-term sampler.
The solver finds a relation of the form a³ + b³ + 5 = c³ + d³. It moves
b³ to the right as (−b)³, then adds three units on the left and subtracts
one on the right. The results are consecutive and each has four terms.
The certificate proves growth and rules out shorter sums for the new pair.

| Search | Cubes / 32 | Squares / 340 | Fourth powers / 340 | Cube work | Cube median |
| --- | ---: | ---: | ---: | ---: | ---: |
| Direct, as in #21 | 13 | 17 | 7 | 14,017,528 | 116 ms |
| First feasible extension | 25 | 26 | 10 | 42,139,314 | 330 ms |
| Enumerate extra counts | 25 | 26 | 10 | 42,146,020 | 333 ms |
| Unit extensions only | 25 | 26 | 10 | 42,144,790 | 351 ms |
| Automatic, including signed moves | 29 | 26 | 10 | 14,241,124 | 115 ms |

These are local release medians over seven batches of all 32 questions,
excluding Lean and I/O. The time difference from direct search is small.
Separate CLI runs over all 32 requests peaked at 29 MiB for the previous
binary and 33 MiB for the new one. Each proposal, child search and
projection shares the original allowance.

Of the 16 additional claims, 12 use the same source question
`[2,3,4,4,3,2]`. The other four use `[2,3]`, `[2,3,4]` twice and
`[4,3,2]`. The first two of these shorter questions share the same
polynomial bases 1 ± 3x. Counting source questions separately still
overstates the number of independent constructions. The two length-seven
windows and the full length-eight window return `unknown`.

The even-power controls cover every list of one through four counts in
1–4, including existing examples. The solver was fixed before that sweep.
Unit extensions suffice for all 12 additional successes there. Total work
grew from 9.32 to 9.49 million for squares and from 85.22 to 154.20 million
for fourth powers. Stopping at the first feasible extension took 147.45
million for fourth powers. These controls give no evidence that the extra
trials improve coverage on even powers. The signed move has only been
tested on the original cube questions.

`result.json` records each strategy's [success, work] pair in `strategies`
order, plus the default search's auxiliary questions and certificates.
All successes are checked natively. Lean checks the 65 default successes
against their original claims. Each has a numbered certificate and proof.
Run `(cd evidence && lean Proof0.lean)` to check the first independently.

## Can Lean independently prove the result for 1/4?

Run `nietslov run quarter --output quarter` with Lean 4.37.1 on PATH.
The [experiment](quarter.rs) compares the original exclusion proof with a
fresh [portable certificate](../docs/api.md#portable-certificates) after a
JSON round trip. Both start at zero and allow x → x/3 or x → (x+2)/3.

The reachable values stay in [0, 1]. Within this interval the only
predecessor of 1/4 is 3/4 and the only predecessor of 3/4 is 1/4.
Neither is the seed. A first visit to either would require an earlier
visit to the other. Yet the second action followed by the first gives
(x+2)/9. Each repetition divides the distance to 1/4 by nine.

The [Lean theorem](../lean/Limit.lean) proves both conclusions for any
accepted witness. Lean and the native checker accepted the discovered
certificate. Both rejected it after removing 3/4 and, separately, after
reversing the cycle. The first change breaks exclusion, the second
breaks convergence to the stated target.

The output includes `certificate.json`, `Proof.lean`, `lean-toolchain` and
`result.json`. Run `(cd quarter && lean Proof.lean)` to check the theorem
without Nietslov. The report times discovery and certification on a
prepared system over seven batches of 100 searches each. On one arm64
release run, median times were 6.11 µs and 6.18 µs per search. A separate
Lean check took 1.46 s including process startup. Timing does not affect
the verdict.

## When can an event be excluded forever?

Run `nietslov run absence`. Start at zero and allow x → x/3 or
x → (x+2)/3 in any order. The [engine](../src/exclusion.rs) asks which
values could precede the target. It follows every possible last action
backwards, discharging predecessors outside a derived invariant interval
or lattice. A seed or a matching constant action gives a concrete word.
Otherwise a closed list of predecessors excludes its own first occurrence.
A first occurrence would have to follow an earlier one.

For a point q with predecessor p under x → ax + b, distances obey
|ax + b − q| = |a| |x − p|. Starting from the seed and boundary distances,
the engine reduces bounds until every inequality holds or it finds a
cycle whose product of absolute slopes is below one. The cycle supplies
a sequence approaching the target. Replaying a proof needs only the local
inequalities or exclusions and the indicated word.

The [control](absence.rs) removes middle thirds six times. On the grid
i/729 the surviving intervals have width one grid unit. Their 64 left
endpoints are finite words. Their 64 right endpoints require infinitely
many trailing twos. The other 602 points lie in gaps. Each result must
pass verification and each lower bound must fit the independently measured
gap. The first possible hit of 2/3¹⁰²⁴ takes 1,024 actions. A budget of
32 must leave that question open.

With x → 2x/3 or (2x+1)/3, the two images cover [0,1]. Every point
admits arbitrarily long inverse paths, so the forward orbit from zero
comes arbitrarily close. Every finite denominator divides a power of
three. The engine excludes 1/2 by finding the forbidden factor two.
Changing the slopes to 3/4 and the offsets to 0 and 1/4 invalidates
that proof. The two predecessors of 1/2 are now 1/3 and 2/3.
Both require the forbidden factor three. Adding a reset to 1/6 to the
first system instead admits both primes. At 64 backward points the
search for 1/2 returns `unknown`.

The timing comparison uses the common integer domain, starting at zero
with 3x and 3x+2. For each integer t from 0 to 729, the existing `affine`
engine tests equality using the two cuts t and t+1. Both paths must agree
with the ternary digits of t before timing. Each sample measures one batch
of 730 queries, excluding setup and verification.

### Discovering impossible events without naming them

The same `absence` experiment gives `System::exclusions` just the seed
zero, 3x and 3x+1, and a budget of 4,096 residue states. The engine
reduces the updates at successive moduli and closes each finite graph
from the seeds. It retains exclusions modulo 3, 9, 27 and 81. A proof
lists the reached residues in discovery order and their complement.
The verifier checks that each reached entry follows from a seed or
earlier entry, and that every successor stays in the list.

As an independent control, reduction modulo 81 retains four ternary
digits. Each digit can be zero or one, so exactly 16 remainders occur.
The experiment compares all 81 results with direct digit inspection and
with the preceding point search on 0 through 80. The timing compares
one complete discovery with 81 separate point searches. On this domain
each reachable residue is itself reachable as an integer.

The excluded remainders include 64. Adding a reset to two invalidates
the old proof. The new system must admit the route 0 → 2 → 7 → 21 → 64,
and none of its discovered exclusions may rule that route out.

## Which states and interactions do the readings require?

Run `nietslov run induction`. The [engine](../src/induction.rs) receives
one ordered record. A representation assigns state labels to positions
and action labels to gaps. Equal states must emit equal readings. Equal
source states with equal actions must give equal successors. Conversely,
if both conditions hold, the assignments define a partial deterministic
machine that replays the record. This characterizes the entire space on
observed occurrences. It cannot settle which untried actions are possible.

For each state assignment up to renaming, group the steps by source and
destination. An action can be reused on the same edge, borrowed from a
different source or introduced for the first time. If k names have been
used, u at this source and v on this edge, those choices have multiplicities
v, k − u and 1. The engine stores these counts and shares the computation
across assignments with the same edge boundaries. It can recover an
individual explanation by following one path through the counts.

Two extremes also follow directly. With one state per reading, the
largest number of different successors of a reading is the minimum
action count. With just one action, the first repeated state forces the
remaining suffix to agree with an earlier occurrence. The longest such
suffix, including overlaps, gives the earliest possible repeat. Both
constructions run in linear expected time.

The [experiment](induction.rs) checks every reading pattern through
length six up to relabelling. An independent control tries every pair
of partitions, rejects violations and compares the surviving set to
every address. It also checks both extremes. There are 278 patterns
and 93,887 compatible assignments across them.

For `A B A C A D`, the existing `Sweep` receives all 6,070 deterministic
assignments of six positions and five gaps before seeing the readings.
It filters them using unequal readings and counts the remaining size
pairs. The new engine starts with only the record. Timing excludes
construction of the supplied table and requires identical counts.
The minimal pairs of state and action counts are (4,3), (5,2) and (6,1).

For 41 distinct readings every partition of the 40 gaps works. The
experiment checks the total against the Bell triangle and reads the
last address in each size pair. Finally, a proposed model that merges
both departures from A in `A B A C` must fail verification.

## Which interactions have the same effect?

Run `nietslov run interactions`. The [control](interactions.rs) computes
x → (ax + u) mod m from zero, reporting only whether x is zero. It tries
(a,m) = (1,2), (2,3), (3,4) and (5,3). The [learner](../src/interactions.rs)
starts with the word [0,1,2,3] and its binary outcome. It sees neither
the formula nor a state bound. The control answers the learner's requests
and shortest unobserved challenges until all words through length three
have been tested. There are 86 trials in each case, including the initial
four-token word.

A state is identified provisionally by its responses to common test
suffixes. If replay disagrees with a trial, the engine replaces successive
prefixes with their candidate state representatives. The first changed
response reveals a suffix that distinguishes two histories previously
merged. The resulting access histories and suffixes witness a lower
bound on predictive states. The fitted machine realizes the bound.
Tokens can share a column when every state gives the same successor
and permission signal. A difference in either has a distinguishing
context in the recorded trials.

The four systems give 2, 3, 4 and 3 predictive states and equally many
action classes. The two modulo-three systems are indistinguishable.
The control expands learned columns to the original tokens and checks
the product of the learned and generating machines for any separating
word. This all-length comparison uses access to the generator only in
the experiment. It also checks all 4,096 words of length six. The second
and third systems return true 1,366 and 1,024 times, with 580 in common.

Timings compare predictive class recovery from the full supplied machine
using `History` with the final fit from the 86 trials. They exclude data
collection. The modelled tasks use different inputs. In particular,
learning includes replay and finding separating experiments.

## Can one history supply its own trials?

```sh
nietslov run renewal
```

[The experiment](renewal.rs) gives the engine one uninterrupted sequence
of readings with one opaque token per step. No restart, state count,
transition table or trial boundaries are supplied. A hidden counter t
increases forever. At odd steps the reading is the current binary token
plus one. At even steps it is zero. No word can bring opposite phases
to the same phase, so the system has no global reset word.

### What comes back

The engine enumerates partial deterministic explanations by increasing
numbers of visited states. It intersects the visits to the current state
in every smallest explanation. Each interval between consecutive common
visits can be traversed again in all those explanations. No recovered
word can be a proper prefix of another. Such a prefix would have created
an intermediate common visit.

The engine then tries to break repeatability with successively larger
explanations. Starting at the final state of each fit, it applies every
trial from each reachable trial boundary. It checks every intermediate
response and includes the resulting boundary states in the search.
Closure proves agreement for every finite composition by induction on
the number of trials. This permits drift in the hidden state. A missing
transition or a different reading yields a finite obstruction. A state
per position always leaves the last state without an observed exit.
The bound concerns visited transitions in the model class. No finite
record rules out that last explanation.

As a negative control, the readings A B A C A under attempts 0 1 0 1
have two minimum four-state explanations. They disagree on which earlier
A is the present one. The engine withholds the trial.

### Observation and control

In eight autonomous streams the token at positive step t is the parity
of the number of set bits of kt, for odd k from 1 to 15. Doubling a
multiplier gives the same stream. The experiment records each missing
probe after 32 steps and lets the system run unchanged for another 32.
Six probes enter the learner's measured evidence. The two remaining
probes stay open at this horizon. The control checks the actual token
windows independently at the generator's known phase. These counts
describe the eight chosen streams.

For k = 1, the first twelve steps already supply all four two-step
trials. The learner requests 000. Every three consecutive positive
integers include a pair 2j, 2j+1 whose bit parities are opposite.
This source can never supply 000. An alternative source with the same
history accepts future attempts. In that case the engine proposes
00 followed by 01. The first three steps run the probe. The fourth
completes the trial. The experiment executes six successive plans on
the same growing stream and checks every reading.

Across all 4,096 twelve-token words, 1,560 yield machines matching the
three-state response rule for every continuation, checked by product
traversal. Two histories contain just one token type. The other 2,534
produce requests for missing evidence. The experiment checks each
proposed plan for the requested prefix and return phase.

### Autonomous readings and cost

With a single step type, the first repeated state fixes a periodic tail.
For n readings, a k-state fit with k < n and period d exists exactly when
the final n − k readings match those d positions earlier. The reversed
Z array gives all such lengths in linear time. Shared visits lie on
every minimum cycle, separated by a common multiple of the periods.
A competing period preserves every future reading exactly when it is a
multiple of the repeating block's primitive period and its whole block
lies within the matching periodic suffix. The longest match violating
this condition gives a smallest dissenting orbit.

On 4,097 alternating readings, two states suffice and every fit through
4,096 states continues the alternation. Across five release runs the
median of the reported medians was 39.0 µs for renewal and 105.2 µs for
the earlier induction extremes, which supplies the minimum state count.
On the twelve-token example, recovery and learning took 8.7 µs versus
3.2 µs for fitting the same seven already separated observations.
The experiment checks equality of the learned results before timing.
These workloads exclude gathering observations and measure different
amounts of work.

## Which consequences transfer?

```sh
nietslov run transfer
```

[The experiment](transfer.rs) gives the engine six complete tables without
outputs, paired starts, shared action names or a proposed connection.
It returns twelve links. Only the six-state and nine-state tables support
two-way transfer, in two distinct readings.

The finer reading groups the six states in pairs and the nine in triples.
On the left, check whether action 0 changes the start, then whether
repeating it changes the endpoint again. On the right, compare action 1
with doing nothing and with action 2. These different experiments reveal
the same three levels. A direct drop on the right takes two steps on the
left. Motion inside a level can translate to the empty word. For example,
once either side enters the bottom level it can never return to a higher
one. Independent reachability searches check the implied inclusions for
all 112 matched pairs of starts across the twelve links.

### Why the search works

From a state x, let K(x) contain all pairs of words with equal endpoints.
Run words in parallel from two starts. The first collision on only one
side supplies a separating test. If none occurs, the paired endpoints
form a bijection of the two reachable parts that respects every action,
so no such test exists. At most n − 1 successful tests separate all
distinct K values on n states. Prefixing both words by the same action
shows that starts with equal K values still agree after each action.

Any reading determined by these experiments must group states with equal
K values. The engine merges classes and propagates each merge through all
actions. This reaches every stable coarsening, since merges within a
desired stable partition can only force further merges within it.
For each alignment of equal-size readings, every source action must act
like one destination word on the entire reading. This condition suffices
by concatenation. Searching the finite set of simultaneous effects avoids
a maximum word length.

Two negative controls matter. State numbers can label the phases of a
cycle but no endpoint comparison can tell them apart. Also, two constant
resets can take **each** start to either state. They can never exchange
both states with **one** word. The only possible effects are the identity
and the two constants. The one-way link records this closed set and the
missing swap for independent replay.

### Approach versus attainment

Starting at one, multiply by a digit divided by five. The digit sets
{1,2,4} and {0,3,4} have the same mean and largest digit. Both processes
approach zero, and only the second can reach it. The control supplies a
finite encoding of the numerator product modulo five. For these digits,
zero modulo five is equivalent to an actual zero product.

The search separates the singleton zero from the other residues on both
sides. Only the first system's actions transfer to the second, since all
three preserve the reading while the second system also has a reset.
Both alignments survive, so assigning the singleton the same arithmetic
meaning on both sides needs separate justification. The experiment checks
the original rationals with `exclusion`. Discovery receives neither the
rational problem nor a designated zero.

### Cost

The earlier `History` operation gives one class with blank outputs.
Given the three levels as outputs it reproduces the discovered partition
on each table. Ten alternating release runs gave median times of 3.5 µs
for those two supplied-output fits, 17.4 µs for discovery on the same pair,
34.3 µs on all six systems and 1.5 µs for replaying the three-level link.
These are local medians of seven batches of 100 calls per run. Discovery
also finds the tests, coarser readings, alignments and translations.

Looking up complete alignments by effect took about 6% longer on this
small pair than scanning effects in the prototype. On a five-state cycle
with a swap and a collapse, the lookup finished all 120 alignments under
the default budget. The scan stopped after 39. With a larger budget the
certificates agreed.

## What do the measurements hide?

```sh
nietslov run blindspots
```

[The audit](blindspots.rs) starts with the same six- and nine-state
tables. Both earlier transfers still work. Now the engine also discovers
a limit in each direction. For **every** sequence w in the six-state
system, repeating w twice and four times gives the same raw effect.
The nine-state system has a rotation that breaks that equation. Every
sequence on the nine-state side gives equal results after two and five
repetitions. A swap on the six-state side breaks that equation. The
three-level reading misses both differences.

### How the audit challenges its own measurements

Take the finest classes used by `transfer`. Compare two action histories
from each common start. Equal final classes mean no subsequent action
followed by a local endpoint test can separate those results. But the
two histories can still lead to different endpoints when compared
directly. The engine finds such a pair and uses the start where they
disagree to add an experiment. Only equality between outcomes from
the same start matters.

With one table, each added experiment compares the effects of words
at a start that was previously unnecessary for distinguishing states.
At most one such experiment per start suffices. The resulting graph
has one row per distinct action effect. An arbitrary number of identical
disconnected copies of a state with only self-loops needs just one row.

With a second table as reference, the engine can replace each target
action by any reference word, including the empty word. It reuses the
reference's own graph of effects to try these substitutions. When one
exposes a collision it adds that experiment and searches again. If none
works, the colliding histories form an equation valid for every reference
substitution and false in the target. No combination of those experiments
can repair this loss. Different probes may use different substitutions.

Each successful refinement separates two previously identical records.
There are finitely many starts and substitutions by effect. If a search
completes without a remaining collision, the returned graph gives a
finite proof. It starts at the empty word, contains every next step, and
has a unique raw effect for each combined reading. Induction covers any
word length. This guarantee requires complete tables and access to
endpoint comparisons from a common start.

### Controls and cost

On five- and ten-position cycles, moves of 4 and 8 give five effects
each. Adding a move of 1 leaves every position indistinguishable within
each cycle. The effects now number five and ten. Repeating any word five
times restores every five-cycle start. Five unit steps on the ten-cycle
violate that law. For 144 ordered pairs of unit-step cycles through size
twelve, reference period p hides an obstruction on target period q
exactly when q does not divide p. All 109 such obstructions were found.

Six permutations and a six-cycle have equally many effects. The audit
finds that changing the order of two actions matters only on the
permutation side. Another control uses two buttons that individually
stop changing the state after one press. Their composition can act as
a swap and is needed to separate a pair of words.

On the expanded five- and ten-position pair, the earlier transfer
search took 5.4 µs. Auditing both systems and both directions, including
the recovered graphs, took 209 µs. Checking the obstruction took 7.4 µs.
These are local medians of seven release runs, each reporting the median
of seven batches of 100 calls. The earlier search returns no links in
either version of the cycle example and remains available unchanged.

## Which distinctions can a changing record ignore?

```sh
nietslov run necessity
```

[The experiment](necessity.rs) gives the Rust engine one table at a time.
The earlier audit recovers the effect of every word. The new operation
asks what else would disappear if a record treated two effects as equal.
Every result must reproduce the earlier effect graph and pass independent
replay. No marker, protected effect or action pairing enters the search.

On ten positions, moves of four and eight generate five effects. Any
record that changes must distinguish all ten pairs. Add a move of one.
**Every one of the ten earlier distinctions becomes optional.** The
engine supplies a record with two values. Both old moves preserve its
value and the new move exchanges the values. Of the 45 pairs now
available, 20 are required for any change. All 45 survive every common
continuation.

A reset gives the converse. Any changing record distinguishes the
empty word from a reset, but another reset erases that difference.
Fixed points alone generate just one effect. Five independent switches
and a button flipping all five generate 32 effects. Each of the 496
differences can be ignored individually while retaining 16 classes.
The 496 possible omissions cannot all be made together in a changing
record.

On cycles of length n from 1 through 16 with a single unit step, the
independent arithmetic control checks 680 pairs. Identifying i and j
forces precisely the residue classes modulo gcd(n, j − i). This follows
by translating the pair around the cycle and joining the resulting edges.

On the expanded ten-position table, the previous single-system audit
took 10.0 µs, discovery of all 45 conditional records took 28.0 µs and
independent checking took 10.6 µs. These local release figures are
medians over seven runs of seven batches of 100 calls. The new search
runs only when requested.

## How far do small examples generalize?

```sh
nietslov run reductions --output reductions
(cd reductions && lean Proof.lean)
```

[This study](reductions.rs) requires Lean 4.37.1. Use one shortcut step
for an odd update and its forced halving. Among 999,999 starts from 2
through 1,000,000, direct iteration leaves 17,083 that fail to fall
below their start within 24 steps. Allow a smaller start up to 24 extra
steps to meet the original path. Learn rules on each prefix separately,
then apply them to all 17,083 cases.

| Last training start | Rules | Later cases covered | All cases covered |
|---:|---:|---:|---:|
| 100 | 4 | 8,055 of 17,077 | 8,060 |
| 1,000 | 9 | 8,426 of 17,063 | 8,441 |
| 10,000 | 35 | 9,666 of 16,920 | 9,781 |
| 100,000 | 182 | 9,628 of 15,402 | 10,789 |
| 1,000,000 | 1,146 | No later cases | 12,003 |

The engine records the earliest visit to each state by a smaller start.
For a path of length a, adding a multiple of 2ᵃ to the start preserves
each parity choice. Adding exactly 2ᵃ moves the endpoint by the product
of the branch multipliers. Match the shifts on both paths using their
greatest common divisor, then move back as far as strict ordering and
positivity allow. The same derivation works with d branches and dᵃ.

Every shorter run must reproduce a prefix of the full certificate.
The study checks all 1,146 rules in Rust and Lean. Applying them to
the direct control must leave precisely the same 5,080 starts as discovery.
27 is the first such case. A missed reduction says nothing about eventual
convergence. The result file includes those starts and timing samples.

A negative control selects the first positive multiple of 3⁵ one less
than a multiple of 2⁵. This gives 1,215. At depth five with five extra
steps, a separate enumeration of every smaller start rules out any
meeting in budget. Discovery must leave 1,215 unresolved. It falls below
its start at step 13.

Local medians over seven release runs were 4.3 ms for direct descent
and 268 ms for discovery including native verification. Discovery pays
for indexing earlier paths and deriving reusable rules. These timings
exclude Lean, serialization and the separate coverage checks.

## Which questions can we skip?

Run `nietslov run questions --output questions` with Lean 4.37.1 on PATH.
[The study](questions.rs) bundles 14 coefficient lists from 420
Math-in-Steps prompts. We took literal integer polynomials in x set
equal to zero or appearing as denominators. Each asks whether the
polynomial vanishes at one shared complex input. This isolates algebra
inside the prompts. The full exercises have different goals and domains.
Only coefficients reach discovery. No solutions, methods, problem numbers,
input values or proposed links enter the search.

The cubic in item 106 stays intact alone. Adding items 98 and 107
exposes its three factors, x − 3, x − 1 and x + 2. Yet both other
tests are false at 0 and 1 while the cubic changes answer. Shared
factors do not guarantee that the answers transfer.

With the denominators in items 103 and 272, the engine finds

    x³ − 2x² − 5x + 6 = 0  ↔  x² − x − 6 = 0  or  x² + x − 2 = 0.

The four inputs 0, 1, 3 and −2 realize all combinations. The existing
`factor` operation, even with a constant row, finds no affine rule on
those answers. The discovered rule recovers all four. Changing 6 to 7
makes the answer ambiguous when both denominators are nonzero.

Across all 14 tests, 10 coprime factors give 11 distinct answer patterns.
There are 15 shortest rules for individual targets, four from repeated
polynomials. Some point back to one another. The engine retains eight
tests and recovers the other six directly from them. A separate count
over all 16,384 subsets of columns finds two sufficient sets of eight
and none smaller. Lean checks all polynomial identities and recovery
rules. The subset count checks minimality separately.

Across seven local release runs the median affine check took 3.34 µs
on the four precomputed evaluations. Discovery from the three
polynomials took 6.96 µs. Replaying the certificate and answering the
four rows together took 3.79 µs. Discovery on all 14 took 96.6 µs.
These medians exclude Lean, input conversion and the independent checks.

## Where does zero come from?

Run `nietslov run spectrum --output spectrum` with the standalone binary.
[The experiment](spectrum.rs) reuses the 14 coefficient lists in
[questions](questions.rs) to build an environment. Only its transition
table goes to the engine. Rows and action columns are relabeled.

Take the four residues 1, 3, 5 and 6 modulo seven. They realize all
four combinations of the two denominator tests from the earlier study.
A hidden state consists of four field elements. An action multiplies
each element by the value of its polynomial at the corresponding residue.
This gives 2,401 states. The engine receives no factorization of that
state space, coordinate names, field, formula, sample inputs or zero labels.

It finds 1,321 different effects of action sequences and four points.
The study checks the value at each point against the hidden multiplier
for every effect, up to renaming. All 56 individual answers agree with
direct evaluation. Items 103 and 272 together recover all 14 answers
on this domain, including the inclusive OR for 106. Over the complex
numbers, the earlier experiment needs eight. These are different domains.

The choice of four residues matters. The study also runs all 35 subsets
of size four, allowing 150 million work units per subset.

- Five recover every answer. A control that waits for the entire local
  transformation to become absorbing succeeds on only two of those five.
  In the other three, a distinction can disappear while a smaller context
  survives. The engine detects that no return to the original context
  can contain this action.
- The other 30 include 0 or 4, where none of the polynomials vanishes
  modulo seven. The engine finds no common zero test. A sequence of
  nonzero multipliers cannot reveal the missing loss at those positions.

At all three residues modulo three, keeping the coefficients and switching
from multiplication to addition replaces three points with one reversible
context. It has no zero test. On the multiplicative table the earlier
`necessity` operation and `spectrum` agree on all 21 effects and their
successors. The former reports implications between differences. The
latter constructs local values and answer rules.

Local release medians over seven samples were 249 µs for `necessity` and
112 µs for `spectrum` on that smaller table. On 2,401 states discovery took
302 ms. Applying the result to all four partial rows took 0.26 µs.
Timings exclude table generation, serialization and the separate sweep.

## Which relationships determine an observation?

Run `nietslov run relational-models --output models` with Lean 4.37.1
on PATH. [The study](relational_models.rs) sends 40 formal statements
through the public solver. It compares each result with an independent
expectation and checks every certificate natively and with Lean. The
questions cover scalar domains, unknown polynomials, bounded recurrences,
plane geometry and locally defined relations. Each group includes six
positive controls and two expected abstentions.

The previous release accepts none of the new statements. The new one
proves 30 values. Ten receive no answer. Among these are inconsistent
givens, ambiguous observations, an impossible sequence reference and a
distance without a rational witness. An abstention does not establish
nonexistence. A separate set of 216 native checks varies the unknown,
names and order of premises and compares against direct scalar equations.
The timing sample measures discovery alone. The result measures
formal statement handling. No prose interpretation is supplied by the
experiment.

## Can one reading preserve each premise and the requested observation?

Run `nietslov run statement-recovery --output reading` with Lean 4.37.1
on PATH. [The study](statement_recovery.rs) sends 40 original statements
to `goal::discover`. It changes quantifiers, domains, word order, the
referent of a group and the operation being requested. It withholds
the expected result until after discovery. Every answer must reproduce
from the concatenated model statements at the original work budget
and verify natively and in Lean from the original question.

The preceding release answered none of the 40. The new reader recovers
30 models. Twenty-four give the expected value. Six leave the observation
unresolved or lack a valid witness. Ten inputs yield no model, including
an ambiguous thousands separator and a pronoun with competing antecedents.
The 216 generated checks vary the given numbers and the questions,
including changes that must cause refusal. They run native verification.
The study records seven timings of five passes through the 40 controls,
excluding proof replay. These are designed controls. They do not measure
coverage of unrestricted English.

## Which attributes do the observations determine?

`nietslov run definition-closure --output definitions` with Lean 4.37.1
on PATH reproduces [40 controls](definition_closure.rs). The study varies
which attributes of one object are observed, connects different objects,
introduces local types and checks the effect of hidden domain violations,
conflicting observations and cyclic definitions. A five-purchase case
contains 15 scalar fields before substitution. The existing limit of
eight free coordinates is unchanged.

The prior release declined all 40 requests. The compiler now produces
34 models and proves all 27 intended values. The remaining 13 controls
require refusal. The initial result was 26/27. Two nested squares imply
a fourth power of 16 with a positive input. The measured objects study
introduced a certificate that the remaining factor is positive, closing
the earlier miss. Each success replays the compiled Model at the original
work budget and verifies the certificate natively and in Lean.

A further 216 native checks cover 36 pairs of side lengths, each in
three directions and two separate representations. A small arithmetic
control checks both results after discovery. The solver never receives
the alternate representation or expected answer. Seven samples of five
passes measure discovery alone. This study measures the defined
mathematical input language. Generalization to external questions
requires separate evidence.

## Which assignments have identical continuations?

Run `nietslov run conditioned-spaces --output spaces` with Lean 4.37.1
on PATH. [This experiment](conditioned_spaces.rs) varies the domain,
sampling order, multiplicities, conditions and requested observation.
It also conditions on the domain of a mathematical object.

All 40 statements were unsupported in the preceding release. The
new solver gives 32 exact answers verified natively and by Lean. The
other eight controls require abstention. Another 216 generated comparisons
independently enumerate positions, including repeated values. The solver
receives only the mathematical request.

For a separate stress test, the solver finds the probability that eight
independent six-sided dice sum to 28. Each step retains the coefficients
of the remaining expressions and the available positions. Partial
assignments with the same state share the rest of the computation.
The experiment compares the result from 189 states and 888 attempted
transitions against visiting all 1,679,616 tuples. The independent count
is 135,954, giving 7553/93312. This larger check uses native replay and
explicit enumeration. It exceeds the Lean export limit.

Seven timed samples of each method measure the median per question.
The solver timing includes parsing and preparation. The direct loop
is specific to the control. Neither timing includes certificate replay.

## Does an expression keep its meaning in a larger question?

Run `nietslov run expression-closure --output expressions` with Lean
4.37.1 on PATH. The study puts the same 26 closed expressions in four
contexts. Each independent control supplies a target for comparison
only after discovery. A second group asks 12 combined questions. For
example, a recurrence may have an unknown first term and an observed
last term. The solver expands the dependencies and seeks the requested
statistic over all admissible sequences.

| Context | Previous verified | Current verified |
|---|---:|---:|
| Evaluate | 26/26 | 26/26 |
| Model | 10/26 | 26/26 |
| Theory | 9/26 | 26/26 |
| Space | 9/26 | 26/26 |
| Combined questions | 0/12 | 12/12 |

The previous version is commit `36d469dbbf3bf3e996bb281d8594f98a66fd15ae`.
Each of its other requests was unanswered. To repeat the comparison, send
the `problem` of each case in `result.json` through the previous installed
`construct` operation. Check every returned certificate natively and with
Lean. The current study requires all 116 checks to pass on both verifiers.
These are designed checks of expression composition. They cannot establish
a general solve rate or accuracy on English questions.

## Which measurements determine the requested quantity?

Run `nietslov run measured-objects --output measurements` with Lean
4.37.1 on PATH. The [80 controls](measured_objects.rs) include direct
questions, unit conversions, shared observations, locally defined types
and sign restrictions. Each accepted result must match both its exact
value and its unit. The study also requires the original request in the
certificate and checks the certificate natively and in Lean.

On the same requests, the preceding engine answered only the local type
control. This revision gives 56 checked values and abstains on all 24
negative or unresolved cases. These include requests that mix dimensions
and ones where the engine cannot prove a unique value. In the earlier
definition experiment, the previously unresolved pair of nested squares
now has a proof. These controls measure the specific mechanisms above.
They do not estimate coverage on unseen questions.

## Do equivalent requests preserve operands, domains and answers?

Run `nietslov run equivalence --output equivalents` with Lean 4.37.1.
The [study](equivalence.rs) sends each question to the typed Rust API
and the shared request API. It checks exact values against arithmetic
or enumeration, replays translations, verifies every certificate natively
and checks its proof in Lean. The case records include the request, control,
translation, work, reason and certificate. A null control requires abstention.

For each i from 1 through 20, use 1000+i and 2000+2i for sums, products
and averages, with and without thousands separators. Compare four expressions
of a positive square root, two expressions of a square's perimeter and four
ways of asking for i·r·s+i when r+s=1 over the naturals. Nine more cases
cover prose, explicit lists, signed and fractional scales and insufficient
or inconsistent conditions.

| Same requests | Correct answers | Incorrect answers | Abstentions |
| --- | ---: | ---: | ---: |
| 427b5ff | 141 | 60 | 128 |
| 0bf4eb3 | 223 | 60 | 46 |
| 0.2.1 | 264 | 0 | 65 |

The intervening bounds change in 0bf4eb3 resolves 80 root and perimeter
observations and two scaled observations. Against that baseline, 0.2.1
adds 40 natural models and one prose answer. All 60 ambiguous requests
now stop before construction. Five inconsistent or underdetermined models
still require abstention. These controls measure the specified equivalences
only.

Both installed distributions produced identical CLI and agent responses
on all 329 requests. To repeat the timing comparison, pass the first 320
`cases[].problem` strings from `result.json` to `goal::discover` at the
default budget. In release mode on Apple Silicon with Rust 1.100.0,
alternate the builds for five runs each, 50 sweeps per process. Median
CPU time per sweep rose from 18.17 to 18.68 ms. This includes parsing
and discovery and excludes replay and Lean.

| Group | 0bf4eb3 (ms) | 0.2.1 (ms) |
| --- | ---: | ---: |
| 60 ambiguous requests | 0.487 | 0.015 |
| 60 plain lists | 0.358 | 0.374 |
| 80 model and domain controls | 6.144 | 6.248 |
| 80 equivalent roots and perimeters | 9.295 | 9.107 |
| 40 newly resolved natural models | 1.122 | 2.305 |

The plain lists and model and domain controls kept the same work counts.
Using the normalized coordinate directly reduced work on the 80 equivalent
roots and perimeters from 12,848 to 7,608 units. The additional cost comes
from building and checking the integer index for the natural models.
Group timings are separate measurements subject to scheduling noise.

Trying the index before projection could spend the budget of an existing
proof. For `Model natural x,y; x+y=1; x*y=0; find (x^2+y^2)/2` that order
needed 137 units and failed at 132. Trying projection first retains the
original 132-unit proof of 1/2. The index receives only the remaining budget.

The installed `statement-recovery` study exposed a second budget difference
on 4e0e8a1. With product 4 and sum 4, the square of the sum was proved
in 189 units from prose. Its translated model needed 193 because it tried
a quadratic extension before elimination exposed the rational point.
Waiting for a leading power on every hidden coordinate restores replay in
189 units. All 106 `quadratic-witnesses` controls retained identical replies
and work counts. Using the same release timing method, median CPU time
for those controls rose from 20.79 to 21.08 ms per sweep. The prose and
its translation together took 0.194 ms, down from 0.202 ms.

### Do inspection, discovery and replay retain the same question?

The 0.2.2 run extends `equivalence` in place. The first 329 requests stay
in order. The next 560 compare explicit real declarations on the 20
nonsquares from 2 to 24, equivalent nonnegative integer domains, scalar
targets, absolute values, decimal punctuation and four forms of each
natural upper bound from 1 to 20. The controls use exact arithmetic and
the two admissible assignments of x+y=1. The study also compares the
zero-work reading and replays every interpretation, including abstentions.

| Same 889 requests | Correct answers | Incorrect under intended reading | Abstentions |
| --- | ---: | ---: | ---: |
| 0.2.1 | 504 | 60 | 325 |
| 0.2.2 | 684 | 0 | 205 |

For the 60 shorthand decimals the intended operands are consecutive
half-integers. The older reader interpreted them as four list entries.
The new reader declines ambiguous prose and answers each decimal-point
control. All 504 earlier correct answers remain. The 180 new answers
comprise 40 real declarations, 40 equivalent domain constraints, 40
finite scalar targets, 20 changes of verb and 40 integer extrema.

The 205 abstentions include the original 65, the 60 shorthand decimals
and four groups of 20. Three groups lack a fixed value or an admissible
point. For the fourth, positive irrational inputs, the value is fixed
but the quadratic witness method does not handle sign restrictions.
These are limits of the method. The controls do not estimate accuracy
on unrelated questions.

Use the same timing method as above with seven alternating process pairs
and five batches per process, repeating each group floor(3200 / group size)
times per batch. These are median CPU milliseconds per sweep on Apple
Silicon with Rust 1.100.0. Groups were timed separately.

| Requests | 0.2.1 | 0.2.2 |
| --- | ---: | ---: |
| Original 329 | 23.44 | 23.27 |
| Additional 560 | 24.03 | 30.41 |
| 240 previously correct follow-up cases | 13.44 | 13.37 |
| 180 newly answered cases | 5.55 | 11.54 |
| 60 ambiguous decimals | 0.53 | 0.02 |
| All 889 | 47.11 | 52.69 |

The full sweep took 11.9% longer. Work increased from 5,876 to 9,678
units on the 180 newly answered cases. The original 329 kept all 14,667
work units and the 240 previously correct follow-up responses were
identical. Ambiguous decimals now stop at zero work.

#### Mixed-installation control

This part uses the optional research environment. From outside the
checkout, set `older` and `matching` to the Python interpreters for the
two installations. Use fresh output paths. The old runner must fail
before it creates evidence. The matching run must record the CLI revision.

```sh
if NIETSLOV_PYTHON="$older" nietslov run interpretation --output mixed; then exit 1; fi
test ! -e mixed
NIETSLOV_PYTHON="$matching" nietslov run interpretation --output matched
nietslov describe | "$matching" -c 'import json,sys; assert json.load(sys.stdin)["revision"] == open("matched/revision.txt").read().strip()'
```

With a 0.2.1 CLI the 0.2.0 interpreter ran the study and left only the
CLI revision in the evidence. The 0.2.2 CLI rejected both 0.2.0 and
0.2.1 interpreters before writing anything. The installed binding test
also varies the version and revision independently.

### Can the same evidence support the same answer after translation?

Run `nietslov run equivalence --output equivalents` with Lean 4.37.1.
Version 0.2.3 appends 200 requests to the 889 above. The study checks
the result against an independent value and unit, inspects the request
with zero work and compares the answer and unit on replay. The native
and Lean verifiers check the original certificates.

For each k from 3 to 10 the [experiment](equivalence.rs) uses four groups of controls.

- With x+y = 2k and xy = k²−d, the pair is k ± √d. Compare the inferred
  and explicit declarations for d = 4, 2 and −2. The sum of squares is
  2(k²+d) when the roots are real. Inferred slots require a rational
  witness even on replay.
- Two cubes have the same numerical volume in different units. Two
  journeys test explicit and inferred speed units.
- The two roots of x² = k² have the same magnitude. Both nonnegative
  integer pairs summing to one have the same gap. For a sum of two,
  excluding (1,1) leaves a gap of two. Removing every feasible point
  must prevent an answer.
- Equivalent strict and scaled inequalities have the same integer
  maximum. A negative endpoint checks the direction of rounding.

| Same 1,089 requests | Correct | Incorrect | Abstentions | Changed answer or unit on replay |
| --- | ---: | ---: | ---: | ---: |
| 0.2.2 | 740 | 0 | 349 | 40 |
| 0.2.3 | 844 | 0 | 245 | 0 |

All 889 earlier replies were identical, including 37,235 units of work.
The extra 104 answers cover 40 absolute values, 32 integer maxima and
32 constrained gaps. Replay previously dropped 32 measurement units and
turned eight abstentions into answers. Of the 40 new abstentions, 32 have
no admissible assignment and eight require irrational witnesses in inferred
slots. These targeted inputs do not estimate general accuracy.

Using the alternating release timing method above, the median CPU time
per sweep of the original 889 changed from 50.23 to 49.96 ms. The added
200 took 12.08 and 17.99 ms as work increased from 10,200 to 16,676 units.
The combined sweep rose from 65.49 to 69.95 ms (6.8%). Proof checking
and serialization are excluded.

### Can the solver use what it has already proved?

Run `nietslov run equivalence --output equivalents` with Lean 4.37.1.
Version 0.2.4 adds 520 requests to the 1,089 above. For each k from 5
through 24 the [experiment](equivalence.rs) checks four families.

- Among natural pairs with x+y = k, x > k−2 and x ≠ k, only (k−1, 1)
  remains. Compare x and xy with their absolute values. Restate the
  domain with integer bounds, then exclude the last feasible pair.
- The positive root of z² = (k²−1)² gives z+1 = k². Evaluate a square
  root and reciprocal with and without a redundant absolute value.
  Removing the sign condition leaves the square root undefined on one branch.
- Give t² as k², a product, the square root of k⁴ or the square of a
  binomial coefficient. Both signs give |t| = k. A negative radicand
  must prevent an answer.
- Put r² strictly between two consecutive squares at k²+1. Compare
  the polynomial, its absolute value, its quotient by itself and its
  floor. An integer declaration rules out both roots.

| Requests | Count | Correct in 0.2.3 | Correct in 0.2.4 | Abstentions in 0.2.4 |
| --- | ---: | ---: | ---: | ---: |
| Earlier controls | 1,089 | 844 | 844 | 245 |
| Filtered integer pairs | 140 | 60 | 120 | 20 |
| Positive root | 160 | 80 | 140 | 20 |
| Calculated premises | 120 | 60 | 100 | 20 |
| Irrational witnesses | 100 | 20 | 80 | 20 |
| Total | 1,609 | 1,064 | 1,284 | 325 |

Neither version returned an incorrect answer. All 1,064 previous answers
retained their certificates and work counts. Of the 1,089 earlier replies,
1,060 were identical. Only work changed on 29 abstentions. The solver
declined all 80 new negative controls. These results cover the forms above.
The new scalar step requires one provably unique rational input, even when
the assignment that produces it is irrational.

Trying finite enumeration first exhausted the budget for
`Model integer x,y; x+y=50000; x>0; y>=0; find abs(x+y)`.
Keeping projection first for this case restored the answer in 57 units
of work. A regression test checks that budget.

With the alternating release timing method above, the median CPU time
per sweep of the original 1,089 rose from 71.48 to 73.25 ms (2.5%).
Work rose from 53,911 to 54,977 units. The new 520 took 114.24 and
151.75 ms as work rose from 93,326 to 126,884 units. The combined sweep
rose from 182.08 to 217.22 ms (19.3%). These timings exclude proof
checking and serialization.

## Can one representation prove a global bound and attain it?

Run `nietslov run sharp-bounds --output sharp` with Lean 4.37.1 on PATH.
The [study](sharp_bounds.rs) contains twelve controls. Eight have exact
optima and four remove feasibility, attainment or closedness. The 0.2.6
build abstained on all twelve. All eight optima now pass native and Lean
verification. The four negative controls still receive no certificate.

The three separation controls change the center, spread, normalization
and direction. The last adds a constant to the objective. Bounded sums
that exceed the expansion estimate combine like terms before applying
the same 4,096-term limit.
After removing translation, three orthogonal contrasts have squares with
fixed sum S. Subtract their least member. The remaining two values x and
y satisfy x+y ≤ S. Writing a = x+y, the difference between a⁶ and
108(xy(x−y))² factors as (a²−6xy)²(a²+12xy). Equality requires the least
member to vanish and xy = S²/6. Inverting the contrasts constructs the
attaining coordinates. The other controls test polynomial square identities,
linear objectives on orthogonal frames and dual weights for a dense system
of inequalities. Every answer requires equality at an admissible point.

## Can hidden relations determine an observation?

Run `nietslov run hidden-relations --output relations` with Lean 4.37.1
on PATH. The [study](hidden_relations.rs) compares twelve requests.
The original 0.2.6 release answers one. Eight now have native and Lean
certificates. Two weighted sums change the declaration order. Two cubics
reverse the sign of a root. Two complete correlations ask for different
observations and require all signs and scales. Removing the guard from
either cancellation, inconsistent data and an incomplete correlation
give four abstentions. Replay the first result with
`nietslov verify --verifier lean - < relations/certificate0.json`.

## Can matching bounds determine an observation?

Run `nietslov run matching-bounds --output matching` with Lean 4.37.1.
The [study](matching_bounds.rs) asks for x in five models for each k
from 1 through 12. It uses the public direct strategy as a control.
For every returned value it checks the original question, native replay
and an independent Lean proof of equality and attainment.

| Conditions | Direct answers | Default answers |
| --- | ---: | ---: |
| x + y = 2k, x ≥ k, y ≥ k | 0/12 | 12/12 |
| x ≥ k, x ≤ k, y = 4 | 0/12 | 12/12 |
| x² + y² = k², x ≥ k | 0/12 | 12/12 |
| x + y = 2k + 2, x ≥ k, y ≥ k | 0/12 | 0/12 |
| x + y = 2k − 1, x ≥ k, y ≥ k | 0/12 | 0/12 |

In the first two groups a single elimination supplies both inequalities.
In the third the upper bound follows from a tangent to the circle. The
fourth permits x = k and x = k + 1. The last admits no assignment.
Neither control group warrants a determined value.

For a separate release comparison against d51580f, we sent 50 repetitions
of each group per JSONL process, alternating build order over ten rounds.
The table reports median elapsed milliseconds per batch, including
transport and serialization. The last group uses the first three families
with targets x + y, y and x² + y² respectively.

| Batch | d51580f | Matching bounds |
| --- | ---: | ---: |
| 36 newly determined observations | 0.989 | 2.593 |
| 24 variable or inconsistent observations | 0.711 | 1.940 |
| 36 previously determined observations | 1.504 | 1.512 |

Additional search costs time even when it yields no answer. The 36 prior
results retained identical certificates, trials and work counts. Of 479
distinct literal observation requests extracted from the existing Rust
experiments, all 332 prior successes were unchanged. Five abstentions
used additional work and recorded additional trials. No answer changed.
These generated cases measure this inference rule only.

## When is a quadratic edge optimum global?

Run `nietslov run simplex-bounds --output simplex` with Lean 4.37.1.
The [study](simplex_bounds.rs) varies the objective, the orientation
and weights of the constraint, and the number of coordinates. It checks
seven attained bounds natively and in Lean. Four controls exercise a
better interior point, an excluded optimum, a missing nonnegativity
assumption and an integral domain. The edge candidate is insufficient
in each control. Replay with
`nietslov verify --verifier lean - < simplex/certificate0.json`.

Write y for the rescaled nonnegative coordinates and S for their sum,
which is one. Homogenize the objective using S and negate it for a
maximum. Subtract the candidate times S² to get the quadratic gap H.
For each i take dᵢ = Hᵢᵢ and bᵢⱼ = min(1, Hᵢⱼ/dᵢ). Strict improvement
over all vertices gives dᵢ > 0. Expand

    S (yᵀ H y) − Σᵢ dᵢ yᵢ (bᵢ · y)².

Every cubic coefficient must be nonnegative. Native replay reconstructs
this identity from the original question. Lean proves the polynomial
identity, signs and attainment independently. For example, on the unit
simplex xy + yz + zx reaches 1/4 on an edge, but the center gives 1/3.
The negative coefficient of xyz prevents accepting that edge bound.

## Can equal-sum partitions count draws without replacement?

Run `nietslov run balanced-draws --output groups` with Lean 4.37.1.
[The experiment](balanced_draws.rs) asks for ordered assignments of all
nine positions. Rust counts unlabeled partitions and restores their
multiplicities. Lean independently sums one unused position at a time.
The installed CLI saves the bound certificates and generated proofs.

| Constraint | Count |
| --- | ---: |
| Three equally valued triples using 1 through 9 | 2,592 |
| Three equally valued triples using three copies of −1, 0 and 1 each | 46,656 |
| Two crossing partitions using −4 through 4 | 72 |
| Two crossing partitions and one transversal | 24 |
| Two crossing partitions and two intersecting transversals | 8 |
| Three groups whose total is indivisible by three | 0 |

## Can a draw reduction be certified before the count is known?

Run `nietslov run draw-reductions --output reductions` with Lean 4.37.1.
[The study](draw_reductions.rs) supplies just the equalities and draw
positions. For each input, Lean checks the forced total, the complete
catalog of eligible subsets and the multiplicity of each representative.
The output includes `result.json` and one standalone theorem per case.
Run `lean reductions/Reduction3.lean` to recheck the last case.

| Draw | Forced sum | Eligible subsets | Solutions per representative |
| --- | ---: | ---: | ---: |
| Three triples, three copies each of −1, 0 and 1 | 0 | 28 | 6 |
| 3 × 3 with both diagonals | 15 | 8 | 8 |
| 4 × 4 with both diagonals | 34 | 86 | 32 |
| 5 × 5 with both diagonals | 65 | 1,394 | 32 |

The previous Lean count checker stops above nine positions. The new
proof applies beyond that limit and leaves the number of compatible
representatives to be determined. On 5 × 5, kernel evaluation of the
recurrence exceeded a 16 GiB test limit, including when restricted to
the first of 25 branches. The numerical count remains uncertified.

## Can Lean count through partitions?

Run `nietslov run partition-proofs --output partitions` with Lean 4.37.1.
[The experiment](partition_proofs.rs) exports a standalone theorem for
each case and records its scope in `result.json`. To replay the last
case, run `lean -DwarningAsError=true partitions/Reduction4.lean`.

| File | Question | Kernel result |
| --- | --- | --- |
| Reduction0 | Two pairs from two copies each of −1 and 1 | Full count 16 |
| Reduction1 | 3 × 3 with both diagonals, values 1 through 9 | Full count 8 |
| Reduction2 | 5 × 5 with both diagonals, signed control | Full count 32 |
| Reduction3 | 5 × 5 with both diagonals, values 1 through 25 | Exact recurrence |
| Reduction4 | Same draw, first contributing pair of partitions | Subtotal 48 |

The signed control uses a deterministic linear combination of the
nullspace basis of the line-sum matrix. Sorting the input discards
the generating arrangement. There are 13 eligible subsets for this
control and 1,394 for the original draw.

The previous reduction proved a count by extending positions one at
a time. The new proof first searches through disjoint covers and
intersects the sets of possible transversals. Only then does it count
labelings. For the original 5 × 5 problem, the first pair has four
eligible transversals. Its subtotal fixes both cover roles. The full
numerical computation exceeded a 16 GiB test limit and remains open.

## Can shared constraints recover the requested minimum or count?

Run `nietslov run factored-search --output factored`. The
[study](factored_search.rs) gives the public solver only the declarations,
constraints and requested output. It replays every certificate natively.
The independent controls enumerate small boxes after choosing the questions.
No control supplies a bound to the engine.

| Question | Independent calculation | Result |
| --- | --- | ---: |
| Least common upper bound on four positive legs with adjacent pairs forming integral right triangles | Enumerate all four legs from 1 to 8 | 4 |
| Least positive target whose square equals three positive squares weighted by 1, 2 and 3 | Enumerate the four variables from 1 to 8 | 3 |
| Three distinct sums of disjoint bit pairs with three free bits | Enumerate all nine bits | 96 |
| Largest determinant of a binary three by three matrix | Expand six signed products for every matrix | 2 |

The first two controls cover every smaller possible minimum because
the target bounds the inputs. A one-unit budget must leave the first
question open. The graph has no Lean exporter.

The same study checks explicit budgets from 10 million through 100 billion
in powers of ten that fit the host. A product of `k` ten-value axes and
two fixed positions has exactly `10^k` tuples. One unit below that size,
the solver rejects the product without visiting any tuple. At the exact
size, evaluation starts and intentionally exceeds signed 128-bit arithmetic
on the first tuple. Both requests must abstain. On 64-bit hosts the former
32-bit ceiling prevented admission at 10 billion and 100 billion.

## Can a change of orbit order turn a finite count into interval lengths?

Run `nietslov run orbit-intervals --output bracelets`. The
[study](orbit_intervals.rs) counts four-position bracelets subject to
two strict polynomial inequalities. The input compares a word with all
rotations and reflections. An independent control visits every tuple,
applies the original inequalities and stores one array per orbit.
The two methods agree on 35, 3, 812, 35, 0 and 6 orbits. Among these,
137 have repeated maximum labels. The previous reader declined all six
short requests. The interval scan completes each within 4,096 units
and replays each result natively.

With one unit less than needed, each count stays open. With no table
space, five stay open and one still proves zero because every block
fails its guard before storage. The experiment needs no external tools.

## Can modular constraints keep a minimum search within a small table?

Run `nietslov run power-windows --output windows`. The [study](power_windows.rs)
gives the solver ten weighted sums of three positive powers with exponents
four, six and eight. Each asks for the least natural target. Discovery
receives only the equation and a 350,000 unit budget with 64 KiB for
tables. An independent enumeration checks every feasible triple through
target 256. All ten minima lie inside that box. The solver receives no
ceiling or proposed solution.

At the same allowance the previous release completed three and ran out of
table space on seven. The new search completes all ten and replays all
ten natively. With a larger table the previous search produces the same
certificates. Each one-unit-short run and each zero-table run must stay
open without excluding the true minimum. This study needs no Lean
installation. Sublevel certificates currently have native replay only.

## Can search limits change independently?

Run `nietslov run resource-budgets --output limits`. The
[study](resource_budgets.rs) uses only the installed engine. Each control
is computed independently and successful results undergo native replay.

| Resource varied | Control | Observation on a 64-bit host |
| --- | --- | --- |
| Work | Maximum four-digit base-12 number | Default and 22,619 units abstain. Exactly 22,620 prefix visits give 20,735. |
| Table bytes | Enumerate positive triples of cubes through the first cube sum | 1,151 bytes abstain. At 1,152 bytes the minimum is 6. |
| Workers | Enumerate two disjoint ordered triples of sum 15 among 1 through 9 and permute within triples | One and up to two workers both count 2,592 orderings in 155 units. |

The storage threshold is measured again on each platform. In the previous
release a request for 25,000 units stopped at 16,384 on the first problem.
The two other controls retain the original answers. The experiment also
records the excluded range and the first table entry that did not fit.

## Can ordering the values or the coordinates prove an exact extremum?

Run `nietslov run ordered-representations --output ordered`. The
[study](ordered_representations.rs) supplies the original equations and
objective. Each successful answer must pass native replay. None of the
four questions had a certified answer in the preceding release.

| Question | Independent check | Result |
| --- | --- | --- |
| Least shared value of 2a² + b³ on positive pairs with distinct first coordinates | Count all positive pairs for consecutive values | 99 |
| Minimum of 2(a²c² + b²d²) + a²d² + b²c² given ac + bd = 3 | Twice the objective minus 3(ac + bd)² equals (ac − bd)² + 2(ad − bc)² | 27/2 |
| Minimum sum of five fourth powers given a sum of squares of seven | Cauchy applied to the squares with equality at equal squares | 49/5 |
| Minimum of (ac)² + (bd)² + (ad)² given ac + bd = 3 | The infimum 9/2 would require ac = bd = 3/2 and ad = 0. Take a = 1, c = 3/2, b increasing and d = 3/(2b) to approach it. | Open |

The experiment also repeats each successful request one unit below its
measured work. All three must abstain. These proofs use native arithmetic
and have no Lean exporter.

## Can overlapping sums share counts of continuations?

Run `nietslov run partial-sums --output totals` with Lean 4.37.1.
The [study](partial_sums.rs) asks only for counts. Each result must
match an independent value and pass native and Lean verification.

| Space | Independent check | Count |
| --- | --- | ---: |
| Five selected positions among twelve | Binomial coefficient | 792 |
| Ten signed steps, nonnegative path returning to zero | Fifth Catalan number | 42 |
| Five rows and columns each containing one unit | Permutations of five indices | 120 |
| Two overlapping six-bit sums | Sum of cubes of 1, 3, 3, 1 | 56 |
| Two ones among nine positions with two distinct zeros | 36 × 2⁷ | 4,608 |
| One fixed digit among 48 base-four digits | 4⁴⁷ | 19,807,040,628,566,084,398,385,987,584 |
| Incompatible bounds on a shared sum | Empty intersection | 0 |

Assignments agreeing on every still-needed subtotal have identical
continuations. A cache entry depends only on the subtotals read by its
block. Counts include unused choices and duplicated domain entries.
Lean checks a separate sum over individual positions without reading
the solver’s transition table. Replay with
`nietslov verify --verifier lean - < totals/certificate0.json`.

## Which observations are fixed before naming a target?

Run `nietslov run observable-basis --output basis` with Lean 4.37.1.
The [study](observable_basis.rs) uses twelve positive integer scales k.
For x + y = 2k + d with x ≥ k and y ≥ k it requests a basis and six
observations for each d in {0, 1, −1}. At zero both variables are fixed.
At one only their sum is fixed among the six targets. At minus one no
assignment exists. For a + b + c = 3k with a ≥ k and b + c ≥ 2k the
study asks five more questions per scale. The product a(b + c) is
fixed even though b and c vary. The expression ab + c is constant
only at k = 1. This gives 312 requests, including 36 without targets.

The study checks independently derived values and bases, replays each
certificate natively and verifies it in Lean. It also runs the public
direct strategy for every named target. The evidence includes the
requests, answers, controls, work counts and abstentions. Replay the
first basis with `nietslov verify --verifier lean - < basis/certificate0.json`.

A separate release comparison used the same inputs against c647643
with matching bounds. The table gives median milliseconds per batch
over ten rounds with alternating build order and ten repetitions per
JSONL process, including transport. The previous build rejected the
new syntax, so the basis row includes the cost of recognizing it.

| Batch | Previous answers | New answers | Previous ms | New ms |
| --- | ---: | ---: | ---: | ---: |
| 73 previously open fixed targets | 0 | 73 | 9.441 | 14.524 |
| 48 previously proved targets | 48 | 48 | 3.553 | 3.533 |
| 36 basis requests | 0 | 24 | 1.039 | 2.269 |
| 155 variable or infeasible targets | 0 | 0 | 16.692 | 19.873 |

The 48 prior results were identical, including proofs and work. Work for
the 73 new determinations rose from 71,784 to 89,558. The 155 abstentions
rose from 108,264 to 117,094. All 332 previously answered requests among
479 distinct literal requests in earlier Rust studies were unchanged.
One abstention, the product of two nonnegative variables summing to one,
used 629 work units instead of 606. These cases measure affine models only.

### Composable search

```sh
nietslov run composable-search --output search
```

The [experiment](composable_search.rs) uses the installed engine without
external dependencies. It compares symmetric reciprocal counts to direct
ordered multiplicity calculations, tests the same constant through a
minimum, and checks rectangular selections and partial matrix objectives
against explicit attaining values. One-sided deductions have separate
replay and tamper checks. The remaining controls exercise variation and
objectives with extra terms. A partial bound never counts as an answer.
The [API guide](../docs/api.md#composing-exact-searches-and-one-sided-deductions)
gives the deductions and their verification requirements.

## Can a real model use its power sums directly?

```sh
nietslov run model-moments --output moments
```

No external dependencies. Shift the poles of a sum of reciprocal
squares across four known multisets, including repeated and negative
entries. The independent control evaluates the original entries
directly. The solver receives only their first four power sums.

All 24 cases exhausted the default budget before the change. All now
agree with direct evaluation and replay. At 100 billion units both
versions solved all 24, and the new verifier replayed both sets of
proofs. Total work fell from 1,210,287 to 828 units. Across five
release runs of 24 JSONL requests, median high-budget time fell from
850.2 to 18.3 ms for statements and from 856.4 to 16.0 ms for the
compiled models. Default statement time fell from 271.8 to 17.5 ms.

## Do YAML line breaks preserve mathematical inputs?

```sh
nietslov run manifest-spacing --output wrapping
```

No external dependencies. Compare 18 block scalars with their
single-line controls. Use repeated spaces, newlines and indented
continuations in questions with permutation inverses and polynomial
subscripts. Compare the compiled mathematics before search.

All 18 wrapped inputs now match their controls, up from zero. The
single-line inputs retained identical replies. Across seven release
batches of 180 zero-budget JSONL requests, median time for the blocks
rose from 6.6 to 22.4 ms as they began compiling. The single-line
controls took 21.6 and 21.1 ms.

## Can discovery and replay reuse independent work?

```sh
nietslov run execution-plans --output plans
nietslov describe construct | jq '.orbit_replay_example' | nietslov agent
```

The experiment has no external dependencies. The second command uses
`jq` to run the threshold case alone. Compare the sum of eight disjoint binary
pair products with and without a redundant guard and require an
attaining assignment. The maximum is eight at all ones. Four equal
pairs over four positions admit 4⁴ assignments. For diameter 13,
check three work limits against independent labeled enumeration,
the Cayley–Menger determinant and vertex relabeling. A block diagonal
matrix of 32 copies of 2I + J must give identity weights. Every probe
bisects 64 rows even with 63 fixed factors. The report times the
public calls separately from these checks.

Compared with `78a843b`, both the unguarded maximum and its witness
fell from 65,536 work units to 48, matching the guarded value.
The count of 9,888 orbits uses 6,248 units and 3,276 table bytes
at default work, 13⁶ − 1 and 13⁶. Previously the last case needed
38,296,752 bytes and default replay failed. On a tied optimum the
frontier preserves the first assignment in the old enumeration order.

Release comparison on an Apple M1 Max, median process CPU time over
nine alternating pairs. Use the compiled questions in the primary
`cases` arrays of `conditional-samples`, `cyclic-positions`,
`finite-families`, `finite-frontiers`, `finite-transitions`,
`indexed-sums`, `integer-simplices` and `state-values`. Time
`discover_with_resources` at default limits including parsing and
certificate construction. Time `linear::factor` on prepared rows and
`Sweep::next_probe` on prepared tables. Exclude transport and replay.

| Workload | Previous | New |
|---|---:|---:|
| 210 questions | 181.51 ms | 56.26 ms |
| 8 integer simplices | 70.56 ms | 7.89 ms |
| 36 conditional samples | 70.90 ms | 6.55 ms |
| 256 × 256 block matrix | 42.75 ms | 4.26 ms |
| One dense 32 × 32 block | 7.44 ms | 7.30 ms |
| 63 fixed factors, one active | 64.95 µs | 18.88 µs |
| One active factor alone | 19.21 µs | 18.99 µs |

The dense block and single active factor showed little change.
All 210 questions and four extended simplex counts at 20 million
units retained identical answers and certificates. All replayed.
The 104 available Lean sources matched byte for byte. No case needed
more work or table space. Labeled diameter 5 now fits default work.
Labeled diameter 6 still needs 22,932 units.
