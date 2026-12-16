# Exact consequences of a reversible binary relation

[Findings](README.md) · [Interactive experiment](experiment.html) · [Evidence index](replay.json)

Throughout, addition is modulo two unless stated otherwise. The infinite model is a field X on the integer square lattice. An admissible field satisfies

    L₁ X(i,j) = X(i,j) + X(i+1,j) + X(i−1,j) + X(i,j+1) + X(i,j−1) = 0

at every site. Replace 1 in the offsets by r to define Lᵣ. A whole interaction is the ordered list of these five bits, with the center and four compass positions distinguished. No axis has priority in this definition.

## 1. Origin and controls

In all six saved [examples](direct.json) from [the previous study](https://github.com/mikkokotila/nietslov/commit/8d3fc60b0fc49baf8c8e59717490689d8c9ddd16), each of the six sites participates in two of four records. The six pairs are exactly the edges of the complete graph on those records. Give each record either of two labels and let each site report whether its pair disagrees. On three records the three comparisons contain zero or two disagreements. Every such triple occurs. This observation uses binary distinctions, without any preferred order of the records.

Join two independent copies of that three-place condition by a shared bit. The four remaining bits have even parity. Join a third copy at another terminal. Now the five remaining bits have even parity. The converse follows by solving for the internal bits successively. These are new connections between copies. The saved network establishes the comparison structure, not the physical occurrence of the tiling. [Enumeration](relations.py) and [Milfoil elimination](glue-checks.json) check the terminal words.

We tested the assumption from the other direction. There are 65,536 functions assigning the north bit from the center, east, south and west. Exactly 256 allow unique recovery of the south bit too. Each has the form

    north + south = g(center,east,west).

Only four also solve uniquely along the horizontal axis. Flipping any solvable bit must interchange allowed and forbidden words. The four relations are therefore

    north + east + south + west = a · center + b,     a,b ∈ {0,1}.

For a = 1, all five positions are solvable. Complementing the field interchanges the choices of b. For a = 0 the center plays no role. Both families are reversible. The difference in how they carry information is measured below. We chose the geometry and investigated the fully participating family. No claim is made that reversibility alone selects it.

The [scale search](scale.py) also checked all 256 rules at doubled spacing. For each, the five middle-row bits and three adjacent-row bits are free, giving 256 local assignments. Advancing once in each direction completes the doubled cross. Fourteen rules still gave a complete reversible north-south table and eleven gave their original table. Eighty allowed all 32 doubled words. Two constant g rules gave just eight words, so they lack a full input domain at that scale. This comparison uses actual admissible words, including hidden correlations.

## 2. A strict order without deleting sites

Let x and y denote the commuting unit shifts. The operator L₁ is multiplication by f = 1 + x + x⁻¹ + y + y⁻¹. In characteristic two, the square of a sum of commuting operators is the sum of their squares. Thus Lᵣ² = L₂ᵣ. In particular

    kernel(Lᵣ) ⊆ kernel(L₂ᵣ).

This is a property of entire fields. No sampling or replacement of a fine field occurs. To disprove the converse, set all bits to zero except on positions (2ri, 2rj). There set each row to repeating 110, with a one at the origin. On that residue class the two vertical contributions cancel and each horizontal triple sums to zero. On every other class the doubled rule sees only zeros. The original rule fails at the origin. This works periodically on a square torus of side 6r as well as on the plane.

The [whole-field counts](implication.json) use the exact binary rank of every translated equation on the same torus. On a side-six torus, the two solution spaces have dimensions 8 and 16. Milfoil found [27 independent constraint witnesses](reverse-checks.json) covering each tested center and each possible odd small-cross sum. These are distinct checks, with no requirement that witnesses be distinct fields.

For positive integer spacings r and s on the infinite plane, Lᵣ everywhere implies Lₛ everywhere exactly when s/r is a nonnegative integral power of two. If r divides s, apply the classification below on a residue class. Otherwise the five positions are split across independent residue classes modulo r. No proper subset of five distinct positions is constrained within any one class.

## 3. Discovering the shape without choosing it

Any two adjacent rows of the field can be assigned arbitrarily. The equation then fills all rows above and below uniquely. A finite set of cell readings is a linear image of finitely many of the free bits. Failure of full compatibility is therefore equivalent to some nonempty subset of those readings summing to zero on every field. This covers nonlinear tests of compatibility as well.

[The search](discover.py) wrote every cell of a 33 × 33 square as its bit mask on two free rows. Padding prevents wraparound. It found 1,089 distinct nonzero masks. All 592,416 pair sums were distinct and none equaled a single mask. This excludes dependencies of size at most four. Any five-term dependency is one mask plus two pairs. Translate to touch the first row and first column, pick the single mask in the first row and look up its sum with each pair. The 19,549,728 lookups cover all 12,646,333,676,592 possible five-element subsets. There were [2,717 placements of five shapes](discovery.json).

### Proof for all finite sets of at most five cells

Represent a finite parity by a Laurent polynomial p, one monomial per site. It vanishes on all admissible fields exactly when f divides p. To see the necessity, use translated copies of f to replace each cell in the highest row by cells in the two rows just below. Repeat until two rows remain. Since those rows are free, the remainder must be zero. Sufficiency follows by linear combination of translated equations.

Make the injective substitution x = UV, y = U/V. The generator becomes

    1 + (U + U⁻¹)(V + V⁻¹).

In any nonzero multiple the lowest and highest U columns each contain at least two terms. Each extreme coefficient is a nonzero multiple of V + V⁻¹, which vanishes at V = 1. The same applies to the two extreme V rows.

There must be at least three distinct U exponents. Otherwise, after a shift the polynomial is A(V) + Uᵃ C(V) with nonzero A and C and positive a. Take V transcendental over the binary field and take U solving the generator equation in an algebraic extension. Both U and V are transcendental over the binary field. Replacing U by U⁻¹ gives another solution, forcing U²ᵃ = 1, impossible. The same reasoning applies to V. Hence at least five terms are necessary.

With five terms, shift the U exponents to 0, c, a with 0 < c < a. The polynomial is A(V) + Uᶜ B(V) + Uᵃ C(V), with A and C binomials and B a monomial. Divide by Uᶜ and add the equation obtained by inverting U. This yields

    (Uᶜ + U⁻ᶜ) A(V) = (Uᵃ⁻ᶜ + U⁻⁽ᵃ⁻ᶜ⁾) C(V).

Inverting V alone also preserves the generator equation. Thus A/C is unchanged by that inversion. For binomials this means the two exponent sums coincide, since inverting a binomial just shifts it by minus its exponent sum. There are only three possible V exponents, so the two pairs coincide. It follows that A = C and a = 2c. Repeating the argument for the other axis leaves four corners and the center of a rectangle in U,V coordinates.

Translate its center to zero and call its positive half-widths h,k. The necessary identity is

    (Uʰ + U⁻ʰ)(Vᵏ + V⁻ᵏ) = 1.

Write Dₘ(z + z⁻¹) = zᵐ + z⁻ᵐ. These are polynomials given by D₀ = 0, D₁ = t and Dₘ₊₁ = tDₘ + Dₘ₋₁. For t = U + U⁻¹ the identity is Dₕ(t) Dₖ(t⁻¹) = 1. In a Laurent polynomial product the spans of nonzero factors add. Both factors must therefore be monomials of matching degree, so h = k.

Finally, D₂ₘ = Dₘ². For odd m > 1, the coefficient of degree m−2 is one by the recurrence, so Dₘ is not a monomial. The only possible h are powers of two. Returning to the original coordinates yields precisely the translated axial crosses of dyadic spacing. Section 2 proves all of them occur. The argument allowed arbitrary positions without assuming a center, angle or distance.

## 4. What a local reading cannot retain

Write a row as a binary sequence and z for translation by one column. Set P = 1 + z + z⁻¹. For an adjacent pair of rows the transformation and its inverse are

    T(a,b) = (b, a + Pb),       T⁻¹(a,b) = (b + Pa, a).

This is exact reversibility, with row exchange conjugating T to its inverse. Any adjacent pair can serve as the reference. The same transformation transports masks for linear readings because the matrix is symmetric and P is unchanged by reflection.

A window of width w reads two adjacent rows at w consecutive columns. Suppose some nonzero parity from a width-u window is also determined by a width-v window at separation t. Write the mask as V = (a,b), a pair of finite Laurent polynomials. Its transported mask TᵗV must fit in the other window. Use the invariant

    Q(V) = det(V, TV) = a² + Pab + b².

Q is nonzero for every nonzero finite V. Otherwise a nontrivial ratio a/b would solve λ + λ⁻¹ = P. Writing the ratio in lowest terms shows its numerator and denominator divide each other's squares and so are Laurent units. Their ratio would be zᵏ, impossible because P has three terms. The single nonzero component cases are immediate.

Let F₀ = 0, F₁ = 1 and Fₜ₊₁ = PFₜ + Fₜ₋₁. By the matrix recurrence, for t ≥ 1,

    det(V, TᵗV) = Fₜ Q(V).

Fₜ has extreme exponents ±(t−1). The determinant therefore occupies an interval of at least 2t−1 columns. The product of two masks in the proposed windows can occupy at most u+v−1 columns, regardless of their displacement. Consequently **2|t| ≤ u+v** is necessary for any shared nonconstant reading. Negative lags follow by exchanging the two rows.

If this bound fails, the joint linear map onto both windows has full rank. Otherwise a dependence of its rows would give just such a shared parity. Hence **every pair of patterns is possible**. No probability measure or restricted class of decoding algorithms is needed. Under uniform independent free bits this also gives exactly zero mutual information. The statement concerns one window at a fixed position, including the best position chosen in advance. It does not restrict a device that can inspect the whole field to decide where to look.

For equal widths w the cutoff is sharp. For odd w use the mask (1,0) at times −⌊w/2⌋ and ⌈w/2⌉. For even w use (1,z) at times ±w/2. Their endpoint widths follow by inspecting the leading and trailing terms of the recurrence. [Constructive checks](whole.json) cover widths 1 to 256.

With the center omitted, P = z + z⁻¹. Then T(1,z) = z(1,z). A two-column reading can travel intact. This is the control in the viewer.

### Even scattered readings have a cost

On a single later two-row slice, any fixed number of arbitrarily scattered columns eventually fails as well. This statement concerns the infinite field. Place the initial u columns within exponents −(u−1) to u−1. Reflect coordinates if needed so that the largest absolute exponent of the transported mask W occurs on the right, at R. Write its occupied columns as R = z₁ > z₂ > … > zₘ. The upper degree of Q(W) = Q(V) is at most 2u−1.

Take the first j columns as a mask B. If zⱼ > u, Q(B) is nonzero and all its exponents are at least 2zⱼ−1. Some remaining column must cancel these high terms. Terms involving a remaining column have degree at most R+zⱼ₊₁+1. Thus R−zⱼ₊₁ ≤ 2(R−zⱼ)+2 until a column at or below u occurs. It follows that R ≤ u+2ᵐ−2. The determinant bound forces the width of W to be at least 2|t|−u, so m must grow without bound. Several readings at different times can evade this single-slice conclusion.

## 5. Whole interactions repeat the law

For two elementary crosses, the three horizontal bits and the northern bit determine the fifth. They fit inside a width-three window. If either separation coordinate exceeds three in absolute value, Section 4 gives full compatibility by taking that axis as time. For the few other displacements, reflection and rotation reduce the check to the following ranks. Entries count independent bits in the union, with maximum eight.

| Row offset / column offset | 0 | 1 | 2 | 3 |
|---:|---:|---:|---:|---:|
| 0 | 4 | 6 | 7 | 8 |
| 1 | 6 | 6 | 8 | 8 |
| 2 | 7 | 8 | 8 | 8 |
| 3 | 8 | 8 | 8 | 8 |

Thus **any two disjoint elementary interactions are freely compatible**. The [calculation](whole.py) expands the cells on two free rows. For five copies at dyadic spacing r, summing the five words bit by bit gives zero, by applying Section 2 at each of the five translated offsets. Each word determines exactly the same relation among words as a single bit does among bits.

For r ≥ 4 a power of two, even the choice of four complete words is free. Here are details to exclude an additional hidden constraint. Take the center, west, east and north words of the large cross. The first three give nine independent row-zero cells at offsets within one of 0, ±r, and three independent row-one cells at 0, ±r. For the north word, write a putative dependence as a combination of its middle three cells with coefficients h = a z⁻¹ + b + c z and its top cell with coefficient d. All coefficients are binary.

The projection of this combination onto free row one is h Fᵣ + d Fᵣ₊₁. For the chosen r, Fᵣ = Pʳ⁻¹ by repeated squaring of F₂ₛ = P Fₛ². Its three highest coefficients are 1, 1, 0, read off from P Fᵣ = 1 + zʳ + z⁻ʳ. The coefficient of degree r−1 in Fᵣ₊₁ is zero, and that of r−2 is one. Since row one only offers positions 0 and ±r for cancellation, comparing exponents ±(r−1) forces a = b = c. Comparing r−2 then forces d = 0. If h = P, its projection onto row zero is P Fᵣ₋₁ = Fᵣ + Fᵣ₋₂. The coefficient at r−2 is one, outside all nine available positions. Thus h = 0. All 16 independent bits are free. The five-word parity lets any other four replace these four. [Direct rank checks](whole.json) include dyadic spacings through 1,024.

## 6. Closed finite histories

For circumference n a power of two at least 4, take zⁿ = 1. The period of the full two-row map is 3n/2. Individual states can have shorter periods. Indeed,

    T³ = (P² + 1)T + PI
    T^(3n/4) = (1 + z^(n/4) + z^(−n/4))I.

The second equality follows by raising the first to n/4 in characteristic two. Its square is I and the half-period map is nonidentity. At z = 1 the order is three. These two facts force the stated period. For the center-free control the corresponding period is n, using T² = I + PT with P = z + z⁻¹.

The same window exclusion holds at cyclic separation t with |t| ≤ 3n/4 when n ≥ 4(u+v). To see this, reduce t to the nearer of zero and the half-period, leaving a signed displacement s with |s| ≤ 3n/8. Propagating the source by s gives an interval of length at most u+2|s| ≤ n−v. There is a gap of at least v columns in which to open the ring. In the zero case the target is a single window and the determinant argument applies without wrap. In the half-period case the target becomes three translated identical copies, at offsets 0 and ±n/4. The gap permits a cut leaving each copy intact. In the unwrapped polynomial representation this multiplies the target mask by a sum of three distinct monomials with exponent span at least n/2. Its norm Q is multiplied by the square of that sum and has exponent span at least n. Yet the source norm has span at most 2u. This contradicts invariance on the lift. The half-period alternative is impossible.

[All lags and spatial offsets](closed.json) were checked at widths up to eight and circumferences 8 to 256. At n = 256 and width four, only offsets −4 through 4 modulo 384 can retain anything. The best overlaps for absolute offsets 0 through 5 are 8, 6, 4, 2, 1, 0 bits. The [independent finite check](lift.py) enumerates all 65,536 states at n = 8, compares literal point updates to reversal and verifies joint window counts over both full periods.

## 7. Does the construction hide a beginning?

Two free rows specify a history. They can be taken anywhere. The compatibility statements quantify over all histories. For information in bits we use uniform weight on the finite two-row states, which the reversible map preserves. Under time reversal the pair of rows swaps. No register is initialized to a distinguished value in this ensemble.

Even a smallest spacing is optional as a mathematical idealization. A coarse history can be refined to a fine history obeying the same law. Prescribe coarse rows A,B as the even positions on fine rows zero and two. Pick odd positions on fine rows zero and one freely. The desired B fixes the even positions on fine row one uniquely by the local equation. Every other row now follows in both directions. The even subgrid agrees with the prescribed field everywhere because it satisfies the coarse equation and agrees on two rows. With coarse width n this gives exactly 2^(2n) fine extensions per coarse history. [Exhaustive refinement](lift.json) covers n = 2, 3 and 4.

Iterating gives a compatible field at every dyadic resolution. This uses infinitely many degrees of freedom and supplies no canonical refinement. On the full dyadic plane a change of scale by a factor of two is even an invertible relabeling. The strict comparison in Section 2 concerns logical entailment between equation families, not an irreversible scale transformation of that complete field.

A further caution applies to any proposed arrow of time. A nondecreasing scalar reading on a finite periodic trajectory is constant. In a stationary ensemble an instantaneous ordered reading with identical time marginals cannot increase strictly with positive probability while never decreasing. If the two-time readings are also exchangeable, increase and decrease have equal probability. [Milfoil checks](drift-checks.json) test the exchangeable case for two through eight ordered outcomes. This model permits a direction of deduction and loss of local access in both time directions. It does not derive a preferred future, heat production or a self-driven sequence of computational acts.

## 8. Reproduction and scope

The results are mathematical properties of this model. They contain no measurements of physical devices. The [Milfoil evidence index](replay.json) records 824 direct constraint checks, with 634 supported statements and 190 counterexamples, plus 32 information comparisons. The [binding](lib.py) evaluates every returned counterexample against the original constraints using rational arithmetic. The counts include deliberate attempts to break the claims. They are not independent statistical observations.

A direct large diamond query at radius four was inconclusive. The [final checks](access.py) instead compose the proved half-spacing equations at four and eight. For five, six and seven they express each observed site on the two unconstrained rows. At every radius one through eight all 16 outer words were tested. The [information experiment](information.py) gives each cross reading unit cost. With equal center priors all four arms give one bit at dyadic spacings and zero elsewhere. With prior 7/8 the corresponding figures are about 0.544 and zero bits. Omitting any arm gives zero under both priors. No conflicts were reported. The separate Milfoil chat worker timed out on the original request and on retry. All evidence here is from the direct solver runs, enumeration and derivations.

Use a copy of this directory with Python 3.13.2, Milfoil 0.1.0.dev50 and Z3 5.5.0. The input direct.json is unchanged from the checkpoint. To reproduce the results and viewer, run

```sh
shasum -a 256 -c SHA256SUMS
for step in relations closed scale discover whole lift certify access implication information panel replay
do
    python3 "$step.py" || exit 1
done
shasum -a 256 -c SHA256SUMS
```

[Replay](replay.py) reissues the exact stored requests. Other solver versions may select different valid witnesses. An independent regeneration with the listed runtime reproduced the data byte for byte. Milfoil checks finite instances and algebraic subclaims. The unbounded results rely on the proofs here.
