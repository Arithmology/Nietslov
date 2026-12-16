# Order, continuity and a present recovered from compatibility

[Findings](README.md) · [Interactive experiment](experiment.html) · [Milfoil evidence index](replay.json)

## 1. What is given

Use the binary field of the [previous experiment](https://github.com/mikkokotila/nietslov/blob/ca71818f080cbae9c1a1628f94245a4b89261778/arrow/METHOD.md). An elementary interaction consists of one site and its four axial neighbors. Their bits sum to zero modulo two. All sums below are binary except counts, distances and dimensions. No site has a clock, private state or update program.

Let E(p,r) be the five sites centered at p with spacing r. The previous classification proved two facts on the infinite plane.

* Any four distinct sites are freely assignable. The only restricted five-site sets are E(p,r) with r a power of two.
* For every such spacing, the equations at r imply the equations at 2r and the converse fails.

The coordinates in the derivations are a way to verify the result. The incidence decoder receives only anonymous sets of positions. The [smaller end-to-end trials](unlabeled.py) start one step earlier, from randomly scrambled columns of a spanning set of field differences. A spanning set describes alternatives. A single field alone need not reveal the constraints.

## 2. Recovering a direction and a place

Call a collection of distinct interactions a cancellation if every position occurs an even number of times in the collection. This is a linear dependence between equations. The smallest cancellations contain six interactions, and all have the following form.

* Five interactions at spacing r are centered at the five positions of E(p,r).
* The sixth is E(p,2r).

To prove this, use the previous Laurent polynomial f = 1 + x + x⁻¹ + y + y⁻¹. Each interaction is a translated copy of fʳ. In a cancellation divide through by the smallest power fᵃ. The terms of smallest spacing become a nonempty sum of distinct monomials divisible by f, since every other term still has a factor f. If all spacings were the same no cancellation would be possible. By the previous minimum-weight proof there must be at least five terms at the smallest spacing. With six terms there is exactly one larger term at b. The five monomials equal a translate of f raised to b−a. Its extreme exponents and the five-term classification require b−a to be a power of two. Both a and b are powers of two, forcing b = 2a. Squaring in characteristic two proves the converse.

**One cancellation by itself has no preferred member.** All six share site p. After removing p, the other twelve sites are shared pairwise in the pattern of an octahedron. All six positions are equivalent under its 48 symmetries.

Now count how often each pair in the cancellation occurs together in another minimal cancellation. Two members at spacing r with neighboring or diagonally adjacent centers occur together twice in total. Opposite arms occur together once. Members of different spacing can occur together only once. The numbers of partners with a second occurrence are therefore

    0    3    3    3    3    4

The member with zero is the larger consequence. The member with four is the smaller interaction at the same center. There are eight remaining symmetries, all fixing both members. The [Milfoil role tests](roles-checks.json) ask which relabelings are possible using each matrix. [Direct enumeration](roles.json) checks all 720 permutations separately.

This recovers the link E(p,r) → E(p,2r) without a designated center, time index or position labels. Every interior interaction has a unique such continuation. Its shared site persists. Its other four sites change. No one site is selected as the observer.

### Why the sign agrees with implication

Join two interactions when they occur together in at least two cancellations. On the plane a connected component contains exactly the spacing-r equations with centers in one translate of the lattice rℤ². Repeated partners cannot leave that class, and all axial neighbors within it are connected. The shared positions in one component constitute that same translate.

The equations of a component entail the equations of four components at twice the spacing. Their position sets partition its set into four residue classes. Each has one parent. This entails a direction even without choosing a sign for a coordinate. An unrelated component on disjoint positions has no such implication. A child cannot enforce the parent equation everywhere, since it leaves the other residue classes free. Thus the direct links in the implication order are precisely these parent-child links. The number of links gives an interval in logical steps. It gives no physical duration.

With integer positions, the finest scale gives a lower boundary. Allowing all dyadic positions and the compatible refinements from the previous study removes that lower boundary. Any finite cancellation can be checked on the finest grid needed for its positions. There is then no first step. This extension uses infinitely many degrees of freedom. It is unnecessary for the finite results.

### Tests after erasing labels

[The decoder](blind.py) uses sets and their overlaps. For widths up to eleven it compares all triples of equations by their symmetric differences. It verifies there are no smaller cancellations. A second search tries every site as the possible common position. Both methods agree wherever both were run. Larger runs use the common-position theorem.

* At width eleven the [scrambled field search](unlabeled.json) recovers 139 interactions and 58 cancellations. It identifies 25 ordered links. Missing neighbors make the remaining 33 ambiguous to this local test.
* The [33 × 33 trial](erasure.json) instantiates the [previously discovered supports](prior.json), permutes all site names and shuffles the interactions. It finds 2,717 interactions and 1,756 cancellations. The decoder recovers 1,251 ordered links and their centers with no errors and abstains on 505. Every supported assignment is scored against the withheld key.
* [Component reconstruction](tree.json) on the same width gives 21 nonsingleton components and 20 direct implications, arranged in levels of 1, 4 and 16. The finite window leaves singleton checks and incomplete boundary coverage. We compare row spaces for candidate components whose supports are nested. The full partition claim above concerns the plane.

## 3. What actually changes?

Write c for the common bit, aᵢ for the four arms at r, bᵢ for the four arms at 2r and dᵢ for the diagonal between arms i and i+1 at the smaller spacing. The pairing of inner and outer arms is already carried by the four side interactions. Clockwise labels are for display. Indices wrap modulo four.

    c = Σ aᵢ = Σ bᵢ
    aᵢ + bᵢ = c + dᵢ₋₁ + dᵢ.

The second equation is just the original five-site relation at the corresponding side. So the center and diagonals determine all four change bits without either arm pattern as input. For fixed c and d, every a of parity c is allowed. Each gives a different b and the same change. The change has even parity. Each of the eight possible changes is produced by exactly two complementary diagonal patterns at fixed c.

Conversely, every pair a,b with the same parity is possible. Any initial diagonal bit determines the other three by the equations, and consistency around the cycle is exactly the equality of parities. The radius-two diamond has eight free bits by the proof below, so all 256 local assignments extend to the plane. [All assignments](field.json) and [Milfoil checks](transition-checks.json) are retained.

**The common bit does not register a tick.** For m consecutive dyadic contexts at a fixed point, the rank of the center and all the arms is 1+3m. Adding one larger set of arms introduces two new horizontal extremes in the free center row. One vertical arm introduces a new extreme in the second free row. The other vertical arm is then forced. This follows directly by substituting the nearest-neighbor equation, whose two furthest horizontal terms each have coefficient one. Every sequence of contexts with fixed center is possible, including every reversal.

Under uniform weight on the admissible patterns at a fixed center, d gives three bits about the change and zero about either separate context. If c is also hidden, d alone gives two bits about the change. The [information comparisons](information.json) include skewed priors. An additional order test used equal priors on two directions. Two successive contexts without roles give zero bits. Two overlapping ordered pairs (a,b), (b,e) distinguish their order except when a=e, with probability 1/8 under independent uniform contexts. This gives 0.875 bits per pair presentation and depends on already having the inner and outer roles. It is not a way to infer an arrow from bare values.

## 4. Remove the present

Place the interaction of interest at spacing two and hide all its five sites. The union of the five antecedent interactions contains 13 sites. Removing the present leaves eight, the four a and four d. Call their joint pattern P. The five immediate consequences contain 21 sites. Removing the present leaves 16. Call their joint pattern F. These sides have no sites in common. No discarded value enters the compatibility grouping.

For a concrete reconstruction, take unit directions eᵢ. P gives c and b by Section 3. In F write uᵢ for the value at 4eᵢ, vᵢ for the value at 6eᵢ and wᵢ± for the values at 4eᵢ ± 2eᵢ₊₁. The spacing-four equation at the origin and the spacing-two equations at 4eᵢ give

    c = Σ uᵢ
    bᵢ = uᵢ + vᵢ + wᵢ₋ + wᵢ₊.

These two independent reconstructions are a check on the anonymous calculation. The site labels and these formulas are withheld during grouping.

[Enumeration](empty.py) expresses the sites as linear forms on two free rows. It projects onto just the 24 exterior bits, retaining all 65,536 distinct admissible words. There are 256 different P values and 4,096 different F values. Make a link between two patterns exactly when they extend to one valid field. The graph splits into 16 complete bipartite components, each with 16 earlier and 256 later vertices. Every pair inside a component works and no cross-component pair works.

Two earlier patterns are equivalent precisely when their sets of possible later patterns coincide. The same definition on the later side yields the same components. These classes are the unique smallest exact description of compatibility, up to renaming. Merging two classes would introduce a forbidden pair. Splitting a class adds no predictive distinction. This conclusion requires no distribution or chosen scalar score. It uses the set of possibilities, rather than a single realization.

Only after grouping do we restore the hidden sites to score the result. Each component has exactly one hidden word and every possible word occurs. The present is thus recoverable as a relation between its exteriors. A change to an earlier pattern within its class leaves every later option unchanged. A change to a different class replaces the entire set of permitted later patterns. This is a counterfactual compatibility test. It does not show that changing one site dynamically forces a later site to move.

### Could an analyst have drawn an arbitrary boundary?

We scrambled the 24 exterior columns and independently complemented their binary conventions. The decoder uses only the affine set of exterior alternatives. It enumerates the 255 nonzero constant parities and reveals which sites first participate as support size increases. There are no checks on five or fewer sites. Two checks of size six involve twelve sites. Four checks of size seven add four more sites. Nine checks of size eight add the last eight. Those eight are exactly P. The nine shortest mixed checks have five distinct restrictions to P. One occurs once and the other four occur twice. With the original bit conventions their values are c and the four c+bᵢ. These recover all five hidden values. Anonymous bit inversions preserve the classes, while their literal bit names require the convention. The [17 trials](empty.json) include one reference and sixteen independent scramblings.

[Every eight-versus-sixteen split](controls.json) was also tested without the support-size procedure. The shared dimension is rank(P)+rank(F)−rank(P,F). The same division was unique among 735,471 with shared dimension four. The rest had dimensions five through eight. [An independent count](partitions.json) obtained the same result from the dual equations across all 8,388,607 nonempty unordered splits. Smaller parts can trivially share fewer bits. Equal-size comparison matters.

A linear space typically produces complete bipartite components under projection. The distinctive findings here are the uniquely recovered split at its size, the match to the original interaction and the result at all depths. We did supply the 24-site neighborhood obtained from the adjacent cancellations. Blinding its two sides does not eliminate that choice. With only exterior equations on at most seven bits the two sides are unconstrained relative to one another. The [Milfoil comparisons](bridge-checks.json) test when mixed constraints become necessary. Hiding the present while retaining its consequences differs from removing its constraints from the theory.

## 5. Why the answer remains four bits at every depth

Take k ≥ 1 earlier steps. In units of the finest spacing used, let R = 2ᵏ, so the present is the spacing-R cross. Write Sᵣ for the five cross offsets and Dᵣ for the diamond |x|+|y| ≤ r. Sums of position sets below mean all pairwise vector sums. The earlier cone has support

    S₁ + S₁ + S₂ + … + S_(R/2) = D_R,

because S₁ + S₁ = D₂ and Dᵣ + Sᵣ = D₂ᵣ. Every site in the later cone is on the subgrid Rℤ², regardless of how far the cone extends. The cones meet exactly at S_R. Each exterior can reconstruct the hidden cross using its nearest layer, so removal leaves its information span unchanged. More distant layers contain the nearest ones since each offset set includes zero.

We prove that no other shared reading exists. Use Laurent variables x and y for translation. Reducing the field equation to the free rows at heights zero and one gives each finite parity a unique form A(x)+yB(x). Reduction of a parity supported inside D_R stays in D_R. A step toward the free rows moves at most one column sideways. The full diamond therefore spans 4R independent bits, with A supported in [−R,R] and B in [−R+1,R−1].

A later reading on the subgrid can first be reduced at spacing R to a(xᴿ)+yᴿ b(xᴿ). Write P = 1+x+x⁻¹. The coefficient of y in the reduction of yᴿ is P raised to R−1. This follows by the recurrence F₀=0, F₁=1, Fₙ₊₁=PFₙ+Fₙ₋₁ and F₂ₙ=PFₙ². The extremes of P raised to R−1 are ±(R−1). For a reading to fit in D_R, multiplying by b(xᴿ) must leave both extremes within that same interval. Hence b is constant or zero. Subtract the corresponding yᴿ term, which already belongs to S_R. The remaining a(xᴿ) can only use exponents −R, 0, R. Thus the intersection is precisely the span of S_R, of dimension four.

If the two sides agree on those shared values, they extend to a joint field. Indeed, any extra obstruction would be a linear dependence between the two sets of readings outside their common span. Equivalently, two linear functionals agreeing on their shared subspace extend to its sum. This proves full compatibility for all finite depths and also rules out extra nonlinear distinctions. [Exact rank checks](depth.json) cover 19 combinations of depths, with separate cone counts through six layers.

## 6. What remains external

The construction starts with binary alternatives and the prior geometry. The order derives from the incidence of constraints and the direction in which they entail one another. Calling the corresponding equivalence class a present is an operational interpretation. There is no independent witness, serial execution or privileged worldline in the model. The same relations hold at every site. A completely constant field is legal and has no contrast to register. Nor does the model choose one history from the alternatives, produce elapsed seconds, or demonstrate phenomenal awareness.

A separate [Milfoil inquiry](milfoil-inquiry.json) returned twelve hypothetical experiments with the original claim envelopes. In the empty-house example, equal entering and leaving quantities make the final inventory insensitive to passage. A retained difference can matter when it changes the next response. The feedback, latch, wear and shift-register examples already supply sequential transitions. The relaxation comparison also illustrates why a residual alone cannot give a duration without a rate. These model results motivate the controls and do not establish an origin of awareness.

## 7. Reproduction

The [direct replay](replay.json) reproduced all 824 constraint checks, comprising 433 supported statements and 391 counterexamples to tested alternatives, plus 19 information comparisons. The [binding](lib.py) checks each returned counterexample by rational arithmetic. The comparisons use equal costs of one presentation, with priors and likelihoods in [the saved requests](rankings.json). There were no conflicts. The general claims use the proofs above. The solver runs check finite instances.

Use a copy of the directory, Python 3.13.2, Milfoil 0.1.0.dev50 and Z3 5.5.0. The [prior search result](prior.json) and conversational inquiry are frozen inputs. The following regenerates the data and the viewer.

```sh
shasum -a 256 -c SHA256SUMS
for step in erase unlabeled tree field empty depth controls partitions information checks roles panel replay
do
    python3 "$step.py" || exit 1
done
shasum -a 256 -c SHA256SUMS
```

All generated data matched on a separate run. Different solver versions can select different valid witnesses.
