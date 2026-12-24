# Nietslov guide

Worked questions, each with the command that answers it and the experiment behind it.

[README](../README.md) · [Documentation](README.md) · [Guide](guide.md) · [Reference](reference.md)

Every command here runs from any directory once the [installation](../README.md#install) is done. Those that start with `nietslov run` repeat a published experiment, write to a new directory and may need Lean 4.37.1. `nietslov list` shows what each one requires.

Commands that take `{"problem": "…"}` use a [small expression language](reference.md#asking-for-a-mathematical-result), not prose. For a question about sets, functions or finite structures, write a [declaration](reference.md#problem-manifests) as the [README](../README.md#demonstration) does. A request that cannot be read or settled returns `unknown`.

## Install without the research corpus

```sh
cargo install --locked --path . --no-default-features
```

This leaves out the published experiments and the worked examples of the interface. The compiler, the schema, the search and the verifier are the same. Use it for blind evaluations.

## Find a task

| To | See |
| --- | --- |
| Find a fixed value among unknown inputs | [Can the answer be known when the inputs are not?](#can-the-answer-be-known-when-the-inputs-are-not) |
| Recover a polynomial from an identity | [What if even the degree is unknown?](#what-if-even-the-degree-is-unknown) |
| Prove that a list of roots is complete | [How can a finite search find every solution?](#how-can-a-finite-search-find-every-solution) |
| Combine rates, distances and other relations | [Which value follows from the relationships?](#which-value-follows-from-the-relationships) |
| Compute an exact probability | [Which outcomes count?](#which-outcomes-count) |
| Use a definition forwards and backwards | [Can one definition work in every direction?](#can-one-definition-work-in-every-direction) |
| Keep units and dimensions | [Which quantity did the question ask for?](#which-quantity-did-the-question-ask-for) |
| Fix a statistic of unknown data | [Can the spread be known when every entry is unknown?](#can-the-spread-be-known-when-every-entry-is-unknown) |
| List every possible value | [Which answers are possible when the hidden state varies?](#which-answers-are-possible-when-the-hidden-state-varies) |
| Find a witness inside strict bounds | [Does a solution satisfy every condition?](#does-a-solution-satisfy-every-condition) |
| Take an expectation over a finite draw | [What survives when outcomes are grouped?](#what-survives-when-outcomes-are-grouped) |
| Use irrational witnesses | [Can an exact integer answer require irrational inputs?](#can-an-exact-integer-answer-require-irrational-inputs) |
| Minimize a value reached in two ways | [Can the same value occur twice?](#can-the-same-value-occur-twice) |
| Count integer solutions without a given bound | [Can the equation itself limit the search?](#can-the-equation-itself-limit-the-search) |
| Solve congruences over long ranges | [How much of a billion integers must we examine?](#how-much-of-a-billion-integers-must-we-examine) |
| Certify an attained minimum or maximum | [How far can the observation go?](#how-far-can-the-observation-go) |
| Minimize a function of one unknown | [Where does a function turn?](#where-does-a-function-turn) |
| Prove that an equation has no whole solution | [Which remainder rules out every solution?](#which-remainder-rules-out-every-solution) |
| Settle an answer despite several cases | [Can several possible values force one answer?](#can-several-possible-values-force-one-answer) |
| Describe a null space or a determinant | [What can a matrix tell us about all solutions?](#what-can-a-matrix-tell-us-about-all-solutions) |
| Differentiate and integrate polynomials | [How can the same representation give a slope and an integral?](#how-can-the-same-representation-give-a-slope-and-an-integral) |
| Start from a computed quantity | [What if the given quantity is itself a calculation?](#what-if-the-given-quantity-is-itself-a-calculation) |
| Know which statistics ignore a shift | [What survives a shift of every reading?](#what-survives-a-shift-of-every-reading) |
| Find a closed form for a sum | [Can one formula answer every endpoint?](#can-one-formula-answer-every-endpoint) |
| Reconstruct readings from fewer sites | [Which readings must you keep?](#which-readings-must-you-keep) |
| Discover the questions a system can answer | [Where do the questions come from?](#where-do-the-questions-come-from) |
| Skip questions that others settle | [Which questions answer other questions?](#which-questions-answer-other-questions) |
| Reduce whole progressions to small starts | [Can a small example settle a larger one?](#can-a-small-example-settle-a-larger-one) |
| Construct an infinite family | [Can a question alone yield infinitely many solutions?](#can-a-question-alone-yield-infinitely-many-solutions) |
| Prove that a value is approached and never reached | [Can a finite sequence reach 1/4?](#can-a-finite-sequence-reach-14) |
| Call the library | [Use the engine from Rust](#use-the-engine-from-rust) |
| Keep a session open for many requests | [Serve a program or an agent](#serve-a-program-or-an-agent) |
| Repeat a study | [Reproduce an experiment](#reproduce-an-experiment) |

## What the engine can be given

Give Nietslov a stream of readings. It finds which sites you need to keep
observing to reconstruct the others. Supply laws that relate the sites and
it can explain why a new reading is impossible. For binary sites that settle
under a closure operator, it can [choose probes and learn consequences](reference.md#learning-from-probes)
without the laws. Given candidate explanations it can
[count possible answers](reference.md#counting-possible-answers) and choose
a question that separates them. For an arbitrary finite machine it can [discover which
actions form a closure](reference.md#learning-from-histories) and show why
the remaining actions need their order or repetition. For nonnegative
integer affine updates and threshold observations it can also
[derive the finite machine](reference.md#discovering-the-state-space).
For rational affine updates it can [prove a value can never occur](reference.md#proving-exclusion)
even when the orbit comes arbitrarily close. Omit the target to discover
whole families of impossible values. With just an ordered record of readings,
Nietslov can [infer states and interactions together](reference.md#inferring-states-and-interactions)
and point out distinctions every explanation must make. From one continuous
history it can [find reusable trials and test their limits](reference.md#recovering-trials-from-one-history).
With repeatable
trials it can [choose a follow-up and learn an executable machine](reference.md#learning-from-repeatable-trials).
Given local action tables, it can [discover shared measurements](reference.md#discovering-transfers)
and show which consequences carry across systems. It can also
[test what its own measurements hide](reference.md#auditing-blind-spots)
and construct experiments that recover the missing differences.
It can [discover which differences any changing record must retain](reference.md#which-distinctions-are-necessary)
and which ones a later action can erase.
Given a bounded polynomial inequality it can count the solutions and read one by address.

## Can the answer be known when the inputs are not?

```sh
nietslov construct '{"problem":"Determine (r+s)^2 given r+s=13"}'
nietslov construct '{"problem":"Solve p*q=63; p^2*q=441"}'
```

In the first question neither variable has a unique value. Nietslov
discovers that the requested expression must be 169. In the second it
finds both unknowns, p = 7 and q = 9. It builds new equations from the
ones supplied, represents repeated products once and checks the result
against the original request. A [small expression language](reference.md#asking-for-a-mathematical-result)
specifies the task. Unrecognized requests return `unknown`.
[Search resources](reference.md#search-resources) let callers set total work,
table storage and parallel draw workers independently.

Run `nietslov run goal-discovery --output goals` with Lean 4.37.1 to
replay [the experiment](../experiments/README.md#which-quantity-is-determined)
and verify the original claims.

The same principle applies to polynomial functions. Give the definition
and the known relation, leaving the choice of coordinates to Nietslov.

```sh
nietslov construct '{"problem":"Let f(t)=t^4-2t. Find f(b+c) given b+c=5"}'
nietslov run observables --output observations
nietslov verify --verifier lean - < observations/certificate6.json
```

Nietslov finds that one parameter is free. Substituting b = 5 − c
makes the requested value 615 for every c. Changing the argument
to b − c leaves a nonconstant polynomial, so it withholds an answer.
The [experiment](../experiments/README.md#which-observations-survive-a-change-of-coordinates)
compares both cases on independently generated inputs.

The domain can change the answer. If r + s = 1, the product r·s can
vary. For nonnegative integers, Nietslov derives a finite range for
each variable and proves that every solution has product zero.

```sh
nietslov construct '{"problem":"Determine r*s given r+s=1 over nonnegative integers"}'
nietslov run finite-goals --output integer-goals
```

The [experiment](../experiments/README.md#when-does-the-domain-determine-the-answer)
compares automatic bound discovery with the same search given explicit
bounds and a hand-written test.

## What if even the degree is unknown?

Suppose f is a polynomial, f(0) = 1 and
f(x + 2) − f(x) + f′(x) = 9x² + 2. What is f(4)?

```sh
nietslov construct '{"problem":{"operator":[{"weight":"1","shift":"2"},{"weight":"-1"},{"weight":"1","derivative":1}],"rhs":["2","0","9"],"given":[{"terms":[{"weight":"1"}],"value":"1"}],"find":[{"shift":"4","weight":"1"}]}}'
nietslov run polynomial-operators --output operators
nietslov verify --verifier lean - < operators/certificate0.json
```

Nietslov infers that f has degree three and finds **107/3**. The
[certificate](reference.md#unknown-polynomial-functions) gives one solution
and proves that every solution gives the same answer. The
[experiment](../experiments/README.md#can-an-identity-reveal-the-solution-space)
also covers equations with infinitely many solutions.

## How can a finite search find every solution?

```sh
nietslov construct '{"problem":"Solve 6j^2+j=2"}'
nietslov construct '{"problem":"Factor -6j^2-j+2 over the integers"}'
nietslov run complete-roots --output roots
nietslov verify --verifier lean - < roots/certificate0.json
```

Nietslov discovers that a rational root must have an integer value of
6j. It searches a finite interval for that integer, then checks the
identity 6j² + j − 2 = (3j + 2)(2j − 1). The identity proves that
−2/3 and 1/2 exhaust the solutions, even over the complex numbers.
The [experiment](../experiments/README.md#when-is-a-list-of-roots-complete)
also includes a case where one root is found and the solver withholds
the answer because a quadratic remains.

A polynomial can also become simpler in a different coordinate. For
`Let g(z)=(z+2)^2-9. Solve g(g(w))=0 for w`, Nietslov recovers the
coordinate (w+2)² and finds 4 and 10. The four solutions are −2 ± 2
and −2 ± √10. The [inverse images experiment](../experiments/README.md#which-changes-of-coordinates-preserve-every-solution)
checks both signs and the identity in the original variable.

For a system of real quadratics, the engine can discover linear
combinations whose squares are fixed. It checks every possible sign
and reports a value only when all feasible branches agree.
The [certified reductions experiment](../experiments/README.md#which-reductions-preserve-the-observation-and-its-domain)
includes examples and their Lean proofs.

```sh
nietslov construct '{"problem":"Model real x,y,z; x^2+y^2+z^2=14; x*y+y*z=8; x*z=3; find x^4+y^4+z^4"}'
nietslov run certified-reductions --output reductions
```

## Which value follows from the relationships?

```sh
nietslov construct '{"problem":"Model positive r,t; rate(18,4,r); rate(27,t,r); find t"}'
nietslov construct '{"problem":"Model real d; point P=2,0; point R=5,4; distance(P,R,d); find d"}'
nietslov run relational-models --output models
nietslov verify --verifier lean - < models/certificate24.json
```

The two observations share a rate. Nietslov recovers a duration of 6.
The second question gives points and asks for their distance. Eliminating
the coordinates leaves two candidates, 5 and −5. The meaning of distance
excludes −5. The certificate accounts for both factors and shows that
the remaining value is attainable.

A [model](reference.md#relational-models) can combine named relations,
domains, unknown polynomials and finite recurrences. The caller supplies
the mathematical statement. The solver searches for a representation
that determines the requested value. The [experiment](../experiments/README.md#which-relationships-determine-an-observation)
varies which quantities are given and which one is requested.

## Which outcomes count?

```sh
nietslov construct '{"problem":"Space draw x,y from [1,1,1,2,2]; probability x=y"}'
nietslov construct '{"problem":"Space x,y in [1,1,1,2,2]; probability x=y"}'
nietslov run conditioned-spaces --output spaces
```

The first question draws two different positions. Eight of the 20 ordered
pairs have equal values, giving **2/5**. Independent draws allow the same
position twice, giving **13/25**. Nietslov can merge partial assignments
when the remaining choices and expressions agree. It keeps the number
of ways to reach each state.

For the sum of eight six-sided dice, the [experiment](../experiments/README.md#which-assignments-have-identical-continuations)
compares 189 states with a separate enumeration of 1,679,616 ordered
outcomes. The [same API](reference.md#finite-spaces) measures a constrained
space by count, probability, expectation, sum, minimum or maximum.

## Can one definition work in every direction?

```sh
nietslov construct '{"problem":"Theory R:Rectangle; R.width=7; R.height=3; find R.area"}'
nietslov construct '{"problem":"Theory R:Rectangle; R.area=21; R.height=3; find R.width"}'
nietslov run definition-closure --output definitions
```

The same rectangle definition gives **21** and **7**. Supply only area
21 and perimeter 20 and the width is ambiguous. Ask for `R.width^2+R.height^2` instead and
Nietslov proves **58**. The [object language](reference.md#mathematical-objects)
lets you declare your own definitions and connect objects through shared
observations. The [experiment](../experiments/README.md#which-attributes-do-the-observations-determine)
checks both directions against explicit simultaneous equations.

## Which quantity did the question ask for?

```sh
nietslov construct '{"problem":"Measure S:Square; S.area=900 cm^2; find S.side in m"}'
nietslov construct '{"problem":"Measure A:Motion; A=3 km; A=20 min; find A in m/s"}'
nietslov run measured-objects --output measurements
```

The square's side is **3/10 m**. The second question gives a distance
and a duration. Their dimensions identify the fields and the requested
unit identifies speed. Nietslov recovers **5/2 m/s** from the motion
definition. The [measurement interface](reference.md#measured-objects)
returns a replayable `Measure` request with the original units. The
[experiment](../experiments/README.md#which-measurements-determine-the-requested-quantity)
includes ambiguous fields, incompatible units and inconsistent data.

## Can the spread be known when every entry is unknown?

```sh
nietslov construct '{"problem":"Model real u; seq real s 3=u,u+2,u+4; find pvar(s)"}'
nietslov run expression-closure --output expressions
```

Nietslov proves that the population variance is **8/3** for every starting
value. The [same operations](reference.md#relational-models) work inside
models, mathematical objects and finite spaces. The
[experiment](../experiments/README.md#does-an-expression-keep-its-meaning-in-a-larger-question)
checks 26 expressions in four contexts and 12 questions that combine them.

## Which answers are possible when the hidden state varies?

```sh
nietslov construct '{"problem":"Image x+y given x^2+y^2=25; x*y=12"}'
nietslov construct '{"problem":"Determine x^8+y^8 given x^2+y^2=5; x*y=2"}'
nietslov run observable-images --output images
nietslov verify --verifier lean - < images/certificate16.json
```

In the first question Nietslov introduces a coordinate for the sum. It
discovers that the square of this coordinate must be 49, then finds a
pair that attains each sign. The answer is exactly {−7, 7}. In the second
question all admissible pairs give the same answer, 257. One witness
and a proof that every pair gives that value suffice.

The [experiment](../experiments/README.md#can-the-possible-answers-be-finite-when-the-state-is-not)
also asks for a finite set of values over infinitely many pairs. The
[certificate](reference.md#possible-values) can be checked without repeating
the elimination search.

## Does a solution satisfy every condition?

```sh
nietslov construct '{"problem":"Model real x,y,z; x+y=5; y+z=8; x>2; z<6; find z-x"}'
nietslov run affine-witnesses --output witnesses
```

The equations force **z − x = 3**. Setting z to zero or one violates
the conditions. Nietslov derives the open interval 5 < z < 6, chooses
11/2 and verifies the full assignment. The [experiment](../experiments/README.md#can-a-forced-observation-be-attained-inside-the-allowed-region)
also tests when the only possible point lies on an excluded boundary.

## What survives when outcomes are grouped?

```sh
nietslov construct '{"problem":"Space draw a,b from [1,1,3,7]; expectation abs(a-b)"}'
nietslov run finite-expressions --output expressions
nietslov verify --verifier lean - < expressions/certificate0.json
```

Draw two different positions in order. The expected distance between
their values is **10/3**. The two ones occupy distinct positions.
Nietslov groups outcomes that yield the same difference and keeps the
weight of each group. The [experiment](../experiments/README.md#can-a-finite-distribution-retain-the-operands-of-an-exact-expression)
also combines remainder tests with order statistics.

## Can an exact integer answer require irrational inputs?

```sh
nietslov construct '{"problem":"Model real a,b; a+b=7; a*b=11; find a^4+b^4"}'
nietslov run quadratic-witnesses --output witnesses-real
nietslov verify --verifier lean - < witnesses-real/certificate1.json
```

The answer is **487**. No rational pair meets both conditions.
Nietslov finds (7 − √5)/2 and (7 + √5)/2 as a witness, then proves
that every admissible pair gives the same fourth-power sum. The
[experiment](../experiments/README.md#can-irrational-inputs-attain-a-rational-observation)
checks what changes when the domain is restricted to integers or
left unspecified.

## Can the same value occur twice?

```sh
nietslov construct '{"problem":"Model natural a,b,c,d; a>0; b>0; c>0; d>0; a<c; 2*a^2+b^3=2*c^2+d^3; minimum 2*a^2+b^3"}'
nietslov run ordered-representations --output ordered
```

Nietslov finds 99 at (6, 3) and (7, 1). It discovers that both sides
compute the same function and [orders its values](reference.md#factored-search)
to exclude every smaller possibility. The [experiment](../experiments/ordered_representations.rs)
also tests how ordering real coordinates can certify a sharp bound.

## Can the equation itself limit the search?

```sh
nietslov construct '{"problem":"Count x*y+2*x=3*y+9 over nonnegative integers"}'
nietslov run product-bounds --output products
nietslov verify --verifier lean - < products/certificate1.json
```

The question supplies no upper bound. Nietslov rewrites the equation as
(x − 3)(y + 2) = 3. Each integer factor has magnitude at most three,
so x ≤ 6 and y ≤ 1. The only solution is **(4, 1)**. The
[experiment](../experiments/README.md#can-a-product-determine-a-finite-integer-domain)
also checks negative products and systems with shared variables.

## How much of a billion integers must we examine?

```sh
nietslov construct '{"problem":"Model natural t; t>30; mod(t,8)=2; mod(t,6)=4; minimum t"}'
nietslov run periodic-observations --output periods
nietslov verify --verifier lean - < periods/certificate0.json
```

The first answer is **34**. The two remainders repeat together every
24 steps. Starting at 31, Nietslov needs four checks to find the first
match. The [experiment](../experiments/README.md#how-much-of-a-periodic-domain-must-be-examined)
also counts matches over a billion integers using 195 positions. Lean
proves that the same block repeats throughout the requested interval.

## How far can the observation go?

```sh
nietslov construct '{"problem":"Model real a,b; a+b=10; a*b<=16; minimum 3*a^2+3*b^2+1"}'
nietslov run observation-bounds --output bounds
nietslov verify --verifier lean - < bounds/certificate5.json
```

Nietslov finds **205**, attained at (8, 2). It derives an identity
expressing the objective minus 205 as a multiple of the given equality
plus six times the unused margin 16 − ab. Every feasible point therefore
scores at least 205. Change `<=` to `<` and the value can be approached
but never reached. The solver withholds an answer.
The [experiment](../experiments/README.md#which-bounds-on-the-observation-can-be-attained)
also uses inequalities to select among possible roots.

## Where does a function turn?

```sh
nietslov construct '{"problem":"Model real x,h; x^2*h=32; x>0; minimum x^2+4*x*h"}'
nietslov construct '{"problem":"Model positive x; minimum 2*x+3/x"}'
nietslov run elementary-questions --output questions
```

An open box with a square base holds 32 units. It needs at least **48**
units of material, with side 4 and height 2. The volume gives h = 32/x²,
so one unknown is left. Nietslov finds every point where the material
stops falling or rising and [compares the values there](reference.md#one-free-coordinate)
with those at the ends of the domain.

The second minimum is **2√6**. An irrational value comes with its
polynomial and two rational numbers around it. The
[experiment](../experiments/README.md#can-ordinary-questions-be-settled-without-a-special-method)
compares 1,129 questions of this and the next kind with independent answers.

## Which remainder rules out every solution?

```sh
nietslov construct '{"problem":"Model integer x,y,z; x^3+y^3+z^3=4; impossible"}'
nietslov construct '{"problem":"Model integer x,y; x^2-7*y^2=2; y>0; impossible"}'
```

No three cubes add up to 4. Nietslov finds the reason, the modulus **9**.
A cube leaves the remainder 0, 1 or 8, and three of these never add up to
4. The second equation has solutions, and the answer is one of them, x = −3
and y = 1. The [search](reference.md#integer-points) alternates between
points and moduli, since it cannot know which of the two exists.

## Can several possible values force one answer?

```sh
nietslov construct '{"problem":"Determine abs(x+y) given x^2+y^2=65; x*y=28"}'
nietslov run composed-observations --output composed
nietslov verify --verifier lean - < composed/certificate4.json
```

The sum can be −11 or 11. Its absolute value is always 11. The
[experiment](../experiments/README.md#can-several-possible-values-force-one-answer)
also links three systems, ruling out incompatible choices of signs.
One [certificate](reference.md#composed-observations) proves the final
answer and gives an assignment that attains it.

## What can a matrix tell us about all solutions?

```sh
nietslov construct '{"problem":"Evaluate nullspace([[1,2,3],[0,1,1]])"}'
nietslov construct '{"problem":"Solve det([[x,3],[3,x]])=0"}'
nietslov run matrix-observations --output matrices
nietslov verify --verifier lean - < matrices/certificate8.json
```

In the first question Nietslov finds that the last coordinate is free.
Every solution is a multiple of (−1, −1, 1). Lean checks both directions
for an arbitrary vector. In the second question the entries themselves
contain an unknown. Expanding the determinant gives the polynomial
x² − 9, so the existing root search can find and verify both solutions.

## How can the same representation give a slope and an integral?

```sh
nietslov construct '{"problem":"Differentiate (x+2)^2 at x=3"}'
nietslov construct '{"problem":"Integrate (x+2)^2 from -1 to 3"}'
nietslov run polynomial-calculus --output calculus
nietslov verify --verifier lean - < calculus/certificate14.json
```

Nietslov puts the polynomial in the same coordinates it uses for
finite sums. One direction gives the slope 10 at x = 3. Inverting the
map gives a family of antiderivatives. The constant cancels between
the endpoints, leaving 124/3. Lean checks the difference quotient
limit for the derivative and convergence of tagged sums for the
integral.

## What if the given quantity is itself a calculation?

```sh
nietslov construct '{"problem":"Determine (x+y)^2 given x+y=choose(8,3)"}'
nietslov run exact-scalars --output scalars
nietslov verify --verifier lean - < scalars/certificate0.json
```

Nietslov computes the binomial coefficient, discovers that the sum is
fixed even though each variable is free, and returns 3,136. Lean checks
the coefficient from factorials, the existence of a solution and the
requested value for every solution.

## What survives a shift of every reading?

```sh
nietslov construct '{"problem":"Determine pvar(r,s,t) given r-s=2; s-t=2"}'
nietslov construct '{"problem":"Determine mean(r,s,t) given r-s=2; s-t=2"}'
nietslov run finite-observations --output readings
nietslov verify --verifier lean - < readings/certificate3.json
```

Changing the three readings by the same amount preserves both
differences. Nietslov discovers that the population variance must
be 8/3. It leaves the mean open. The [experiment](../experiments/README.md#which-statistics-survive-an-unknown-translation)
checks this distinction on 81 independently generated sets of differences.

## Can one formula answer every endpoint?

```sh
nietslov construct '{"problem":"Sum 3j^2-5j+7 for j=4..n"}'
nietslov run polynomial-sums --output sums
nietslov verify --verifier lean - < sums/certificate0.json
```

Nietslov discovers n³ − n² + 5n − 33 for n ≥ 4, with zero for an
empty range. It finds a polynomial whose change from one endpoint to
the next is exactly the summand. Lean checks the starting value and
proves the formula by induction. The [experiment](../experiments/README.md#which-sums-have-a-uniform-formula)
compares the same calculation at several scales.

## Which readings must you keep?

```sh
nietslov decode '[[2,1,0],[0,1,1]]' --live '[3,5]'
```

The first two sites are independent. The third is the second minus half the
first, so the new reading reconstructs as `[3, 5, 7/2]`. The returned
`ports` and `weights` let any caller resume without the original readings.

## Where do the questions come from?

```sh
nietslov spectrum '{"system":[[0,0,0],[1,0,0],[0,2,0],[1,2,0]]}'
```

All we supply is what each of three actions does to four states.
Nietslov finds two [points](reference.md#discovering-a-common-domain).
At each point it asks which actions make a return impossible. The first
two actions have opposite answers. The third always prevents return.

Run `nietslov run spectrum --output spectrum` to repeat the
[experiment with 14 anonymous actions](../experiments/README.md#where-does-zero-come-from).
The hidden arithmetic is used only to make the experiment and check it.

## Which questions answer other questions?

```sh
nietslov questions '{"polynomials":[[-6,-1,1],[-2,1,1],[6,-5,-2,1]]}'
```

Each list gives a polynomial, constant term first. All three ask whether
their value is zero at the same unknown x. Nietslov finds that the third
answer is yes exactly when either of the first two is yes. It chooses the
[questions to keep and the rule](reference.md#discovering-relations-between-questions)
from the coefficients alone.

With Lean 4.37.1 installed, run `nietslov run questions --output questions`
to [recover 14 answers from eight](../experiments/README.md#which-questions-can-we-skip)
and check the rules in Lean.

## Can a small example settle a larger one?

```sh
nietslov reduce '{"branches":[[1,0],[3,2]],"through":100,"depth":24,"extra":24}'
```

The two branches halve even numbers and send odd numbers to (3x+1)/2.
Nietslov finds four [reduction rules](reference.md#reducing-whole-progressions).
For instance, 63 reaches 182 in eight steps and 47 reaches it in six.
The same meeting holds for 256t+63 and 192t+47 at every nonnegative
integer t. Their shared future lets us reduce a question about eventual
convergence to a smaller start.

With Lean 4.37.1 installed, `nietslov run reductions --output reductions`
checks the rules and [measures coverage through one million](../experiments/README.md#how-far-do-small-examples-generalize).
The Collatz conjecture remains open.

## Can a question alone yield infinitely many solutions?

Ask for infinitely many positive starts where six consecutive integers
need exactly 2, 3, 4, 4, 3 and 2 cubes of integers, respectively.

```sh
nietslov construct '{"problem":{"run":{"power":3,"counts":[2,3,4,4,3,2]}}}'
```

Nietslov chooses which positions to solve together, finds examples and
infers a recurrence. Its first starts are 2, 56 and 1946. The
[certificate](reference.md#discovering-infinite-families) proves that the
starts grow forever and each count is minimal. Prepending 1 to the counts
asks a harder question. The same search finds seven examples and returns
`unknown` for infinitude.

With Lean 4.37.1 installed, run `nietslov run constructions --output families`
to repeat [both searches and a fixed-sum control](../experiments/constructions.rs)
and verify every discovered family independently.

What if the only counts you give it are **4, 4**?

```sh
nietslov construct '{"problem":{"run":{"power":3,"counts":[4,4]}}}'
nietslov run auxiliary-questions --output evidence
```

Neither position fits the direct search. Nietslov derives a question it
can solve, moves a cube across the equality and proves the original
two counts. The first pairs start at 4, 67 and 6862. Across 32 distinct
[cube questions](../experiments/README.md#which-questions-can-the-solver-invent),
this search raises the number of families verified by Lean from 13 to 29.

## Can a finite sequence reach 1/4?

Start at zero. At each step choose x/3 or (x+2)/3. Nietslov discovers
that no finite sequence reaches 1/4, yet some finite sequence gets within
any positive rational tolerance. [The experiment](../experiments/quarter.rs)
asks Lean to prove both statements from the certificate.

With [Elan](https://lean-lang.org/install/) on PATH, install the pinned
toolchain once and reproduce the result from any directory.

```sh
elan toolchain install leanprover/lean4:v4.37.1
nietslov run quarter --output quarter
(cd quarter && lean Proof.lean)
```

The second command discovers the witness and runs both checkers. The last
rechecks the proof with Lean alone. The [JSON certificate](reference.md#portable-certificates)
can be issued and checked natively without Lean.

## Use the engine from Rust

The library and binary run without Python, a service or a research checkout.
Add the library to a Rust application with access to this repository.

```sh
cargo add nietslov --git https://github.com/Porismo/Nietslov
```

```rust
use nietslov::{relation::Decoder, Rational};

fn main() -> nietslov::Result<()> {
    let q = |x: i32| Rational::from_integer(x.into());
    let mut model = Decoder::new(3, vec![])?;
    model.observe(&[2, 1, 0].map(q))?;
    model.observe(&[0, 1, 1].map(q))?;
    assert_eq!(model.ports(), &[0, 1]);
    assert_eq!(model.read(&[3, 5].map(q))?[2], q(7) / q(2));
    Ok(())
}
```

## Serve a program or an agent

Use the [public API](reference.md) through `nietslov::execute` or keep a
`nietslov::Session` for repeated work. The CLI and JSON agent expose the
same operations. Ask the installed binary for the inputs and a working
example of each operation.

```sh
nietslov describe decode
echo '{"operation":"describe"}' | nietslov agent
```

For repeated queries, keep one process open. The first request counts the
12 points satisfying y ≥ 2x in the box. The next reads point 7 and checks
membership without sending the graph back.

```sh
nietslov agent --jsonl <<'EOF'
{"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]}
{"operation":"access","graph":"current","queries":[{"address":7},{"point":[3,0]}]}
EOF
```

The second result is `[[0,5],null]`. The point at address 7 is (0, 5).
The point (3, 0) is outside the relation.

## Reproduce an experiment

```sh
nietslov list
nietslov run observations --output readings
nietslov run implications
nietslov run exploration
nietslov run histories
nietslov run arithmetic
nietslov run absence
nietslov run induction
nietslov run interactions
nietslov run renewal
nietslov run transfer
nietslov run blindspots
nietslov run necessity
nietslov run sweep-scale
nietslov run depth
nietslov run reuse
```

Run `nietslov list` for the installed studies and their requirements.
The self-contained experiments cover [observations](../experiments/README.md),
[probe selection](../experiments/sweeps.md), decision graphs up to 4,096 bits
and repeated queries. With Lean installed, run
`nietslov run equivalence --output equivalents` to check the same questions
across expressions, domains and interfaces. Each new output directory includes
the result, evidence and producing revision. The [port record](../experiments/port.md)
explains how we checked the previous engine and measured the new one.

For studies marked `research`, install `python -m pip install '.[research]'`
in a Python 3.13 virtual environment with a C++ compiler. This also installs
the native CLI. Run the environment's `nietslov` from any directory.
The wheel bundles the research scripts, inputs and reference evidence.
It pins Milfoil, SciPy and Z3. The `law` and `interaction` simulations also
need `c++` with C++17. Each run regenerates its outputs in a fresh directory
and checks them against the evidence. Frozen conversations need no network
or model calls.

## What lives where

| Location | Purpose |
| --- | --- |
| [Rust library](../src/lib.rs) | Exact projection, joins, finite search and counted decision graphs |
| [Request API](../src/api.rs) | One session and [operation catalog](../src/operations.json) for all callers |
| [API reference](reference.md) | Operations, inputs, outputs and limits |
| [Experiments](../experiments/) | Native studies, measurements and protocols for earlier work |
| [Bindings](../bindings/) | Access to the same Rust engine from existing Python research |
| [Tests](../tests/) | Independent checks, interface tests and evidence comparisons |
